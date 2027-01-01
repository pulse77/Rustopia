//! A device of its own for the benchmark: draws a frame offscreen, waits and reads it back.
use crate::{
    gpu::{FORMAT, Painter},
    gpu_list::Frame,
};
use bevy::tasks::block_on;

pub struct Headless {
    pub adapter: String,
    device: wgpu::Device,
    queue: wgpu::Queue,
    painter: Painter,
    target: wgpu::Texture,
}

impl Headless {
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
        let target = device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        Ok(Self {
            adapter: format!("{} ({:?}, {:?})", info.name, info.device_type, info.backend),
            painter: Painter::new(&device),
            device,
            queue,
            target,
        })
    }

    /// Draws the frame, taking its texture changes, and returns once the GPU has finished.
    pub fn render(&mut self, frame: &mut Frame) -> Result<usize, String> {
        let ops = std::mem::take(&mut frame.textures);
        self.painter.textures(&self.device, &self.queue, ops);
        let size = [self.target.width(), self.target.height()];
        let view = self.target.create_view(&Default::default());
        let draws = self.painter.paint(&self.device, &self.queue, frame, &view, size);
        self.wait()?;
        Ok(draws)
    }

    fn wait(&self) -> Result<(), String> {
        self.device.poll(wgpu::PollType::wait_indefinitely()).map(|_| ()).map_err(|e| e.to_string())
    }

    /// The last frame's RGBA bytes.
    pub fn read(&self) -> Result<Vec<u8>, String> {
        let [width, height] = [self.target.width(), self.target.height()];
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
        self.wait()?;
        let data = buffer.slice(..).get_mapped_range();
        Ok(data.chunks(row as usize).flat_map(|line| &line[..width as usize * 4]).copied().collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        assets::TextureData,
        render::{Canvas, Rect},
    };

    /// Draws with both renderers and returns the share of pixels more than 3 levels apart.
    fn apart(gpu: &mut Headless, size: [u32; 2], draw: impl Fn(&mut Canvas)) -> f64 {
        let mut cpu = Canvas::new(size[0], size[1]);
        draw(&mut cpu);
        let mut recording = Canvas::new(size[0], size[1]);
        recording.list = Some(Default::default());
        draw(&mut recording);
        let list = recording.list.as_mut().expect("recording");
        gpu.render(&mut list.frame).expect("GPU frame");
        // A new canvas numbers its textures from zero again, replacing the earlier uploads.
        let pixels = gpu.read().expect("read back");
        let off = pixels
            .chunks_exact(4)
            .zip(cpu.pixels.chunks_exact(4))
            .filter(|(a, b)| (0..3).any(|k| a[k].abs_diff(b[k]) > 3))
            .count();
        off as f64 / f64::from(size[0] * size[1])
    }

    fn sprite() -> TextureData {
        let rgba = (0..32 * 32)
            .flat_map(|i| [(i / 32 * 8) as u8, (i % 32 * 8) as u8, 90, if i % 32 < 4 { 0 } else { 255 }])
            .collect();
        TextureData { key: Default::default(), width: 32, height: 32, original_width: 32, original_height: 32, rgba }
    }

    /// Run with `cargo test -- --ignored gpu_effects`: needs a graphics adapter.
    #[test]
    #[ignore]
    fn gpu_effects_match_the_cpu() {
        let size = [320, 200];
        let mut gpu = Headless::new(size[0], size[1]).expect("a graphics adapter");
        let t = sprite();
        let whole = Rect { x: 0., y: 0., w: 32., h: 32. };
        let scene = |c: &mut Canvas| {
            c.fill([40, 120, 200, 255]);
            c.blit(&t, whole, Rect { x: 40., y: 30., w: 96., h: 96. }, [255; 4], false);
        };
        let fade = apart(&mut gpu, size, |c| {
            scene(c);
            let area = Rect { x: 60., y: 20., w: 180., h: 140. };
            crate::store_motion::faded(c, area, 0.4, |c| {
                c.rect(Rect { x: 80., y: 40., w: 90., h: 80. }, [250, 250, 20, 255]);
                c.blit(&t, whole, Rect { x: 120., y: 70., w: 64., h: 64. }, [255; 4], false);
            });
        });
        assert!(fade < 0.001, "shop fade {fade}");

        let mut player = crate::avatar::Player::spawn(
            b"spawn|avatar\nnetID|1\ntype|local\ninvis|0\nmstate|0\nsmstate|0\ncolrect|0|0|20|30\nposXY|100|80\n",
        )
        .expect("player");
        player.clothing[4] = 9250;
        let mut shades = crate::thrown_items::Shades::default();
        shades.update(&player, 1, 1. / 60.);
        assert!(shades.tone().is_some());
        let camera = crate::avatar::Camera { origin: [0.; 2], zoom: 1. };
        let flash = apart(&mut gpu, size, |c| {
            scene(c);
            crate::thrown_items::draw_flashing(c, &camera, &player, shades.tone(), |c| {
                c.blit(&t, whole, Rect { x: 90., y: 70., w: 40., h: 50. }, [255; 4], false);
            });
        });
        assert!(flash < 0.001, "flash recolour {flash}");

        let light = apart(&mut gpu, size, |c| {
            scene(c);
            for (n, angle) in [0., 0., 33., 33.].into_iter().enumerate() {
                (c.additive, c.darkens) = (n % 2 == 0, n % 2 == 1);
                let at = Rect { x: 20. + 70. * n as f32, y: 60., w: 64., h: 64. };
                c.blit_rotated(&t, whole, at, [255, 200, 255, 180], false, angle, [at.x + 32., 92.]);
            }
            (c.additive, c.darkens) = (false, false);
        });
        assert!(light < 0.001, "blend modes {light}");

        // A changed copy, as the mirrored cloud is, must not reuse the original's upload.
        let mut copy = t.clone();
        copy.rgba.reverse();
        let copied = apart(&mut gpu, size, |c| {
            scene(c);
            c.blit(&copy, whole, Rect { x: 160., y: 30., w: 96., h: 96. }, [255; 4], false);
        });
        assert!(copied < 0.001, "changed copy {copied}");

        let mut cove = Headless::new(1024, 768).expect("a graphics adapter");
        let sky = apart(&mut cove, [1024, 768], |c| crate::render::cove_sky(c));
        assert!(sky < 0.001, "title sky {sky}");
    }
}
