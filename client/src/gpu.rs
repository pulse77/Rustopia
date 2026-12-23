//! Draws a recorded `Frame` with wgpu into an RGBA8 image. Colours stay raw bytes (no sRGB
//! conversion), as the CPU canvas blends them.
use crate::gpu_list::{Blend, Frame, PASTE, Quad, TextureOp};
use wgpu::util::DeviceExt;

/// The format drawn into; an sRGB image is drawn through a view of this format.
pub const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
const STRIDE: u64 = 72;

fn blend(src_factor: wgpu::BlendFactor, dst_factor: wgpu::BlendFactor, additive: bool) -> wgpu::BlendState {
    use wgpu::BlendFactor::{One, OneMinusSrcAlpha, Zero};
    let component = |src_factor, dst_factor| wgpu::BlendComponent {
        src_factor,
        dst_factor,
        operation: wgpu::BlendOperation::Add,
    };
    wgpu::BlendState {
        color: component(src_factor, dst_factor),
        // Keeps the frame opaque and counts a layer's coverage.
        alpha: if additive { component(Zero, One) } else { component(One, OneMinusSrcAlpha) },
    }
}

/// The pipelines and textures; the device belongs to the caller.
pub struct Painter {
    pipelines: [wgpu::RenderPipeline; 3],
    sheets: wgpu::BindGroupLayout,
    screen: wgpu::BindGroup,
    uniform: wgpu::Buffer,
    textures: Vec<Option<wgpu::BindGroup>>,
    layer: Option<([u32; 2], wgpu::TextureView, wgpu::BindGroup)>,
    quads: wgpu::Buffer,
    bytes: Vec<u8>,
}

impl Painter {
    pub fn new(device: &wgpu::Device) -> Self {
        let shader = device.create_shader_module(wgpu::include_wgsl!("gpu.wgsl"));
        let entry = |ty| wgpu::BindGroupLayoutEntry {
            binding: 0,
            visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
            ty,
            count: None,
        };
        let screens = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: None,
            entries: &[entry(wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Uniform,
                has_dynamic_offset: false,
                min_binding_size: None,
            })],
        });
        let sheets = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: None,
            entries: &[entry(wgpu::BindingType::Texture {
                sample_type: wgpu::TextureSampleType::Float { filterable: false },
                view_dimension: wgpu::TextureViewDimension::D2,
                multisampled: false,
            })],
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[&screens, &sheets],
            push_constant_ranges: &[],
        });
        let attributes = wgpu::vertex_attr_array![
            0 => Uint32x4, 1 => Float32x4, 2 => Float32x4, 3 => Float32x4, 4 => Uint8x4, 5 => Uint32
        ];
        use wgpu::BlendFactor::{One, OneMinusSrcAlpha, SrcAlpha};
        let pipelines = [
            blend(SrcAlpha, OneMinusSrcAlpha, false),
            blend(SrcAlpha, One, true),
            blend(One, OneMinusSrcAlpha, false),
        ]
        .map(|state| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("canvas"),
                layout: Some(&layout),
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some("vertex"),
                    compilation_options: Default::default(),
                    buffers: &[wgpu::VertexBufferLayout {
                        array_stride: STRIDE,
                        step_mode: wgpu::VertexStepMode::Instance,
                        attributes: &attributes,
                    }],
                },
                primitive: Default::default(),
                depth_stencil: None,
                multisample: Default::default(),
                fragment: Some(wgpu::FragmentState {
                    module: &shader,
                    entry_point: Some("fragment"),
                    compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState {
                        format: FORMAT,
                        blend: Some(state),
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                }),
                multiview: None,
                cache: None,
            })
        });
        let uniform = device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: 16,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let screen = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &screens,
            entries: &[wgpu::BindGroupEntry { binding: 0, resource: uniform.as_entire_binding() }],
        });
        Self {
            pipelines,
            sheets,
            screen,
            uniform,
            textures: Vec::new(),
            layer: None,
            quads: Self::buffer(device, 1024 * STRIDE),
            bytes: Vec::new(),
        }
    }

    fn buffer(device: &wgpu::Device, size: u64) -> wgpu::Buffer {
        device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        })
    }

    fn bind(&self, device: &wgpu::Device, view: &wgpu::TextureView) -> wgpu::BindGroup {
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &self.sheets,
            entries: &[wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(view) }],
        })
    }

    /// Adds and frees textures, in order.
    pub fn textures(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, ops: Vec<TextureOp>) {
        for TextureOp { id, upload } in ops {
            if id >= self.textures.len() {
                self.textures.resize_with(id + 1, || None);
            }
            self.textures[id] = upload.map(|upload| {
                let texture = device.create_texture_with_data(
                    queue,
                    &wgpu::TextureDescriptor {
                        label: None,
                        size: wgpu::Extent3d { width: upload.width, height: upload.height, depth_or_array_layers: 1 },
                        mip_level_count: 1,
                        sample_count: 1,
                        dimension: wgpu::TextureDimension::D2,
                        format: FORMAT,
                        usage: wgpu::TextureUsages::TEXTURE_BINDING,
                        view_formats: &[],
                    },
                    Default::default(),
                    &upload.rgba,
                );
                self.bind(device, &texture.create_view(&Default::default()))
            });
        }
    }

    /// Submits the frame's drawing into `target`, a `FORMAT` view of `size` pixels. The
    /// frame's texture changes must already be applied. Returns the draw calls made.
    pub fn paint(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        frame: &Frame,
        target: &wgpu::TextureView,
        size: [u32; 2],
    ) -> usize {
        let uniform: Vec<u8> = [size[0] as f32, size[1] as f32, 0., 0.].iter().flat_map(|v| v.to_le_bytes()).collect();
        queue.write_buffer(&self.uniform, 0, &uniform);
        self.bytes.clear();
        for q in &frame.quads {
            write(&mut self.bytes, q);
        }
        if self.bytes.len() as u64 > self.quads.size() {
            self.quads = Self::buffer(device, (self.bytes.len() as u64).next_power_of_two());
        }
        queue.write_buffer(&self.quads, 0, &self.bytes);
        if !frame.layers.is_empty() && self.layer.as_ref().is_none_or(|(held, ..)| *held != size) {
            let texture = device.create_texture(&wgpu::TextureDescriptor {
                label: Some("canvas layer"),
                size: wgpu::Extent3d { width: size[0], height: size[1], depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: FORMAT,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            });
            let view = texture.create_view(&Default::default());
            let bind = self.bind(device, &view);
            self.layer = Some((size, view, bind));
        }
        let mut encoder = device.create_command_encoder(&Default::default());
        let mut draws = 0;
        let mut done = 0;
        let mut load = wgpu::LoadOp::Clear(wgpu::Color::BLACK);
        for &[first, paste] in &frame.layers {
            draws += self.pass(&mut encoder, target, load, frame, done..first);
            let (_, layer, _) = self.layer.as_ref().expect("made above");
            draws += self.pass(&mut encoder, layer, wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT), frame, first..paste);
            load = wgpu::LoadOp::Load;
            done = paste;
        }
        draws += self.pass(&mut encoder, target, load, frame, done..frame.quads.len());
        queue.submit([encoder.finish()]);
        draws
    }

    fn pass(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        view: &wgpu::TextureView,
        load: wgpu::LoadOp<wgpu::Color>,
        frame: &Frame,
        range: std::ops::Range<usize>,
    ) -> usize {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations { load, store: wgpu::StoreOp::Store },
            })],
            ..Default::default()
        });
        pass.set_bind_group(0, &self.screen, &[]);
        pass.set_vertex_buffer(0, self.quads.slice(..));
        let mut draws = 0;
        let mut start = range.start as u32;
        let same = |a: &Quad, b: &Quad| {
            a.blend == b.blend && a.texture == b.texture && (a.mode == PASTE) == (b.mode == PASTE)
        };
        for run in frame.quads[range].chunk_by(same) {
            let end = start + run.len() as u32;
            // A paste reads the layer; everything else reads its texture.
            let sheet = if run[0].mode == PASTE {
                self.layer.as_ref().map(|(_, _, bind)| bind)
            } else {
                self.textures.get(run[0].texture).and_then(Option::as_ref)
            };
            if let Some(sheet) = sheet {
                let pipeline = match run[0].blend {
                    Blend::Alpha => 0,
                    Blend::Additive => 1,
                    Blend::Premultiplied => 2,
                };
                pass.set_pipeline(&self.pipelines[pipeline]);
                pass.set_bind_group(1, sheet, &[]);
                pass.draw(0..6, start..end);
                draws += 1;
            }
            start = end;
        }
        draws
    }
}

fn write(bytes: &mut Vec<u8>, q: &Quad) {
    bytes.extend(q.bounds.iter().flat_map(|v| v.to_le_bytes()));
    for group in [q.dst, q.src, q.turn] {
        bytes.extend(group.iter().flat_map(|v| v.to_le_bytes()));
    }
    bytes.extend(q.tint);
    bytes.extend(q.mode.to_le_bytes());
}
