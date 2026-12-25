//! The textures on the GPU. Most share the layers of one texture array, so quads of different
//! textures go into one draw call; switching textures costs the GPU more than the pixels do.
use crate::gpu::FORMAT;
use crate::gpu_list::{TextureOp, Upload};

/// Side of a page, in pixels.
const PAGE: u32 = 2048;
/// Most pages held (128 MB). Textures past that, or larger than a page, are bound by themselves.
const PAGES: u32 = 8;

/// Space reserved on a page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Slot {
    page: u32,
    at: [u32; 2],
    size: [u32; 2],
}

struct Shelf {
    page: u32,
    y: u32,
    height: u32,
    used: u32,
}

/// Places textures on shelves across the pages, and reuses the space of freed ones.
#[derive(Default)]
struct Packer {
    shelves: Vec<Shelf>,
    free: Vec<Slot>,
    /// Height used on each page.
    pages: Vec<u32>,
}

impl Packer {
    fn place(&mut self, size: [u32; 2]) -> Option<Slot> {
        let [width, height] = size;
        if width.max(height) > PAGE {
            return None;
        }
        let waste = |s: &Slot| s.size[0] * s.size[1] - width * height;
        let fits = |s: &Slot| s.size[0] >= width && s.size[1] >= height && waste(s) <= width * height;
        let reused = self.free.iter().enumerate().filter(|(_, s)| fits(s)).min_by_key(|(_, s)| waste(s));
        if let Some((i, _)) = reused {
            return Some(self.free.swap_remove(i));
        }
        let fits = |s: &&mut Shelf| height <= s.height && s.height <= height * 3 / 2 && s.used + width <= PAGE;
        if let Some(shelf) = self.shelves.iter_mut().filter(fits).min_by_key(|s| s.height) {
            let at = [shelf.used, shelf.y];
            shelf.used += width;
            return Some(Slot { page: shelf.page, at, size: [width, shelf.height] });
        }
        let page = match self.pages.iter().position(|used| used + height <= PAGE) {
            Some(page) => page,
            None if self.pages.len() < PAGES as usize => {
                self.pages.push(0);
                self.pages.len() - 1
            }
            None => return None,
        };
        let y = self.pages[page];
        self.pages[page] += height;
        self.shelves.push(Shelf { page: page as u32, y, height, used: width });
        Some(Slot { page: page as u32, at: [0, y], size })
    }
}

/// What must be bound to draw a texture.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Source {
    Pages,
    Own(usize),
}

/// Where the shader finds a texture.
#[derive(Clone, Copy)]
pub struct Place {
    pub source: Source,
    pub page: u32,
    /// Left, top, width and height on the page.
    pub area: [u16; 4],
}

struct Held {
    place: Place,
    /// Its space on a page, or the binding of a texture that has none.
    stored: Result<Slot, wgpu::BindGroup>,
}

pub struct Sheets {
    layout: wgpu::BindGroupLayout,
    held: Vec<Option<Held>>,
    packer: Packer,
    pages: Option<(wgpu::Texture, wgpu::BindGroup)>,
}

impl Sheets {
    pub fn new(layout: wgpu::BindGroupLayout) -> Self {
        Self { layout, held: Vec::new(), packer: Packer::default(), pages: None }
    }

    pub fn place(&self, id: usize) -> Option<Place> {
        self.held.get(id)?.as_ref().map(|held| held.place)
    }

    pub fn binding(&self, source: Source) -> Option<&wgpu::BindGroup> {
        match source {
            Source::Pages => self.pages.as_ref().map(|(_, bind)| bind),
            Source::Own(id) => self.held.get(id)?.as_ref()?.stored.as_ref().err(),
        }
    }

    /// Adds and frees textures, in order.
    pub fn apply(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, ops: Vec<TextureOp>) {
        for TextureOp { id, upload } in ops {
            if id >= self.held.len() {
                self.held.resize_with(id + 1, || None);
            }
            if let Some(Held { stored: Ok(slot), .. }) = self.held[id].take() {
                self.packer.free.push(slot);
            }
            self.held[id] = upload.map(|upload| self.hold(device, queue, id, &upload));
        }
    }

    fn hold(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, id: usize, upload: &Upload) -> Held {
        let size = [upload.width, upload.height];
        let slot = self.packer.place(size);
        let ([x, y], page) = slot.map_or(([0; 2], 0), |slot| (slot.at, slot.page));
        let area = [x, y, size[0], size[1]].map(|v| v as u16);
        let Some(slot) = slot else {
            let texture = array(device, size, 1);
            fill(queue, &texture, upload, [0; 2], 0);
            let place = Place { source: Source::Own(id), page, area };
            return Held { place, stored: Err(self.bind(device, &texture)) };
        };
        let pages = self.packer.pages.len() as u32;
        if self.pages.as_ref().is_none_or(|(texture, _)| texture.depth_or_array_layers() < pages) {
            self.grow(device, queue, pages);
        }
        let (texture, _) = self.pages.as_ref().expect("made above");
        fill(queue, texture, upload, slot.at, page);
        Held { place: Place { source: Source::Pages, page, area }, stored: Ok(slot) }
    }

    /// Moves the pages into an array with room for `count`.
    fn grow(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, count: u32) {
        let larger = array(device, [PAGE; 2], count);
        if let Some((held, _)) = &self.pages {
            let mut encoder = device.create_command_encoder(&Default::default());
            encoder.copy_texture_to_texture(held.as_image_copy(), larger.as_image_copy(), held.size());
            queue.submit([encoder.finish()]);
        }
        let bind = self.bind(device, &larger);
        self.pages = Some((larger, bind));
    }

    /// Binds every layer of `texture`.
    pub fn bind(&self, device: &wgpu::Device, texture: &wgpu::Texture) -> wgpu::BindGroup {
        let dimension = Some(wgpu::TextureViewDimension::D2Array);
        let view = texture.create_view(&wgpu::TextureViewDescriptor { dimension, ..Default::default() });
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &self.layout,
            entries: &[wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&view) }],
        })
    }
}

fn array(device: &wgpu::Device, [width, height]: [u32; 2], layers: u32) -> wgpu::Texture {
    use wgpu::TextureUsages as Usage;
    device.create_texture(&wgpu::TextureDescriptor {
        label: Some("canvas sheets"),
        size: wgpu::Extent3d { width, height, depth_or_array_layers: layers },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: FORMAT,
        usage: Usage::TEXTURE_BINDING | Usage::COPY_DST | Usage::COPY_SRC,
        view_formats: &[],
    })
}

fn fill(queue: &wgpu::Queue, texture: &wgpu::Texture, upload: &Upload, [x, y]: [u32; 2], page: u32) {
    let origin = wgpu::Origin3d { x, y, z: page };
    queue.write_texture(
        wgpu::TexelCopyTextureInfo { origin, ..texture.as_image_copy() },
        &upload.rgba,
        wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(upload.width * 4), rows_per_image: None },
        wgpu::Extent3d { width: upload.width, height: upload.height, depth_or_array_layers: 1 },
    );
}

#[cfg(test)]
#[path = "gpu_sheets_tests.rs"]
mod tests;
