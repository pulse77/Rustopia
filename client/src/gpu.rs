//! Prototype: draws a `DisplayList` with wgpu into an offscreen RGBA8 image. Colours stay
//! raw bytes (no sRGB conversion), as the CPU canvas blends them.
use crate::gpu_list::{Blend, DisplayList, Quad};
use bevy::tasks::block_on;
use wgpu::util::DeviceExt;

const STRIDE: u64 = 72;

pub struct Gpu {
    pub adapter: String,
    device: wgpu::Device,
    queue: wgpu::Queue,
    pipelines: [wgpu::RenderPipeline; 3],
    sheets: wgpu::BindGroupLayout,
    screen: wgpu::BindGroup,
    textures: Vec<wgpu::BindGroup>,
    target: wgpu::Texture,
    quads: wgpu::Buffer,
    bytes: Vec<u8>,
    size: [u32; 2],
}

fn blend(color: (wgpu::BlendFactor, wgpu::BlendFactor)) -> wgpu::BlendState {
    let component = |src_factor, dst_factor| wgpu::BlendComponent {
        src_factor,
        dst_factor,
        operation: wgpu::BlendOperation::Add,
    };
    wgpu::BlendState {
        color: component(color.0, color.1),
        // The canvas stays opaque.
        alpha: component(wgpu::BlendFactor::Zero, wgpu::BlendFactor::One),
    }
}

impl Gpu {
    pub fn new(width: u32, height: u32) -> Result<Self, String> {
        let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor::default());
        let adapter = block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            ..Default::default()
        }))
        .map_err(|e| e.to_string())?;
        let info = adapter.get_info();
        let (device, queue) = block_on(adapter.request_device(&wgpu::DeviceDescriptor::default()))
            .map_err(|e| e.to_string())?;
        let shader = device.create_shader_module(wgpu::include_wgsl!("gpu.wgsl"));
        let entry = |binding, ty| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
            ty,
            count: None,
        };
        let screens = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: None,
            entries: &[entry(0, wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Uniform,
                has_dynamic_offset: false,
                min_binding_size: None,
            })],
        });
        let sheets = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: None,
            entries: &[entry(0, wgpu::BindingType::Texture {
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
        let pipelines = [(SrcAlpha, OneMinusSrcAlpha), (SrcAlpha, One), (One, OneMinusSrcAlpha)].map(|factors| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: None,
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
                        format: wgpu::TextureFormat::Rgba8Unorm,
                        blend: Some(blend(factors)),
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                }),
                multiview: None,
                cache: None,
            })
        });
        let uniform: Vec<u8> = [width as f32, height as f32, 0., 0.].iter().flat_map(|v| v.to_le_bytes()).collect();
        let uniform = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: None,
            contents: &uniform,
            usage: wgpu::BufferUsages::UNIFORM,
        });
        let screen = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &screens,
            entries: &[wgpu::BindGroupEntry { binding: 0, resource: uniform.as_entire_binding() }],
        });
        let target = device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let quads = Self::buffer(&device, 1024 * STRIDE);
        Ok(Self {
            adapter: format!("{} ({:?}, {:?})", info.name, info.device_type, info.backend),
            device,
            queue,
            pipelines,
            sheets,
            screen,
            textures: Vec::new(),
            target,
            quads,
            bytes: Vec::new(),
            size: [width, height],
        })
    }

    fn buffer(device: &wgpu::Device, size: u64) -> wgpu::Buffer {
        device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        })
    }

    fn upload(&mut self, list: &DisplayList) {
        for upload in &list.textures[self.textures.len()..] {
            let texture = self.device.create_texture_with_data(
                &self.queue,
                &wgpu::TextureDescriptor {
                    label: None,
                    size: wgpu::Extent3d { width: upload.width, height: upload.height, depth_or_array_layers: 1 },
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: wgpu::TextureDimension::D2,
                    format: wgpu::TextureFormat::Rgba8Unorm,
                    usage: wgpu::TextureUsages::TEXTURE_BINDING,
                    view_formats: &[],
                },
                Default::default(),
                &upload.rgba,
            );
            let view = texture.create_view(&Default::default());
            self.textures.push(self.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: None,
                layout: &self.sheets,
                entries: &[wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&view) }],
            }));
        }
    }

    /// Draws the frame and returns once the GPU has finished it. Returns the draw calls made.
    pub fn render(&mut self, list: &DisplayList) -> Result<usize, String> {
        self.upload(list);
        self.bytes.clear();
        for q in &list.quads {
            write(&mut self.bytes, q);
        }
        if self.bytes.len() as u64 > self.quads.size() {
            self.quads = Self::buffer(&self.device, (self.bytes.len() as u64).next_power_of_two());
        }
        self.queue.write_buffer(&self.quads, 0, &self.bytes);
        let view = self.target.create_view(&Default::default());
        let mut encoder = self.device.create_command_encoder(&Default::default());
        let mut draws = 0;
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            pass.set_bind_group(0, &self.screen, &[]);
            pass.set_vertex_buffer(0, self.quads.slice(..));
            let mut start = 0;
            for run in list.quads.chunk_by(|a, b| a.texture == b.texture && a.blend == b.blend) {
                let end = start + run.len() as u32;
                let pipeline = match run[0].blend {
                    Blend::Alpha => 0,
                    Blend::Additive => 1,
                    Blend::Premultiplied => 2,
                };
                pass.set_pipeline(&self.pipelines[pipeline]);
                pass.set_bind_group(1, &self.textures[run[0].texture], &[]);
                pass.draw(0..6, start..end);
                start = end;
                draws += 1;
            }
        }
        self.queue.submit([encoder.finish()]);
        self.device.poll(wgpu::PollType::wait_indefinitely()).map_err(|e| e.to_string())?;
        Ok(draws)
    }

    /// The last frame's RGBA bytes, for comparing with the CPU canvas.
    pub fn read(&self) -> Result<Vec<u8>, String> {
        let [width, height] = self.size;
        let row = (width * 4).next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
        let buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: u64::from(row) * u64::from(height),
            usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let mut encoder = self.device.create_command_encoder(&Default::default());
        encoder.copy_texture_to_buffer(
            self.target.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &buffer,
                layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: None },
            },
            self.target.size(),
        );
        self.queue.submit([encoder.finish()]);
        buffer.slice(..).map_async(wgpu::MapMode::Read, |_| {});
        self.device.poll(wgpu::PollType::wait_indefinitely()).map_err(|e| e.to_string())?;
        let data = buffer.slice(..).get_mapped_range();
        Ok(data.chunks(row as usize).flat_map(|line| &line[..width as usize * 4]).copied().collect())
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
