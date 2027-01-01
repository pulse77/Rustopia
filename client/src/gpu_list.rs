//! What a recording `Canvas` hands to the GPU: one quad per primitive, in draw order.
use crate::assets::TextureData;
use std::{
    collections::HashMap,
    sync::{Arc, Weak},
};

/// Rows of red, green and blue, each the weights of the old red, green and blue and a
/// constant, all from 0 to 1.
pub type Colours = [[f32; 4]; 3];
pub const UNCHANGED: Colours = [[1., 0., 0., 0.], [0., 1., 0., 0.], [0., 0., 1., 0.]];
/// Every pixel in one colour, keeping its opacity.
pub fn flat([r, g, b]: [f32; 3]) -> Colours {
    [[0., 0., 0., r], [0., 0., 0., g], [0., 0., 0., b]]
}

/// How a quad finds its colour; the shader's `mode`.
pub const SOLID: u32 = 0;
pub const NEAREST: u32 = 1;
pub const LINEAR: u32 = 2;
pub const PREMULTIPLIED: u32 = 3;
pub const ROTATED: u32 = 4;
/// Lays a layer onto the frame through a colour matrix.
pub const PASTE: u32 = 5;
pub const FLIPPED: u32 = 8;
/// The texels' colours are multiplied by their alpha before anything else.
pub const TWICE: u32 = 16;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Blend {
    Alpha,
    Additive,
    Premultiplied,
}

#[derive(Clone, Copy)]
pub struct Quad {
    /// Screen pixels covered: x0, y0, x1, y1.
    pub bounds: [u32; 4],
    pub dst: [f32; 4],
    pub src: [f32; 4],
    /// Sine, cosine and pivot of a rotated quad.
    pub turn: [f32; 4],
    /// The tint, or the colour of a solid quad.
    pub tint: [u8; 4],
    pub mode: u32,
    /// Id of the texture; solid and paste quads do not read it.
    pub texture: usize,
    pub blend: Blend,
}

pub struct Upload {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

/// A change to the textures the GPU holds, in the order it happened.
pub struct TextureOp {
    pub id: usize,
    /// `None` frees the texture.
    pub upload: Option<Upload>,
}

/// One frame's drawing.
#[derive(Default)]
pub struct Frame {
    pub quads: Vec<Quad>,
    /// `[first, paste]`: quads `first..paste` are drawn into a layer of their own, which
    /// the quad at `paste` then lays onto the frame.
    pub layers: Vec<[usize; 2]>,
    pub textures: Vec<TextureOp>,
}

#[derive(Default)]
pub struct DisplayList {
    pub frame: Frame,
    /// Set while a layer's own quads are being listed.
    pub in_layer: bool,
    /// Keyed by the address of `TextureData::key`; holding the `Weak` keeps it from reuse.
    ids: HashMap<usize, (Weak<()>, usize)>,
    free: Vec<usize>,
    next: usize,
}

impl DisplayList {
    pub fn texture(&mut self, t: &TextureData) -> usize {
        let key = Arc::as_ptr(&t.key) as usize;
        if let Some((_, id)) = self.ids.get(&key) {
            return *id;
        }
        let id = self.free.pop().unwrap_or_else(|| {
            self.next += 1;
            self.next - 1
        });
        self.ids.insert(key, (Arc::downgrade(&t.key), id));
        let upload = Upload { width: t.width, height: t.height, rgba: t.rgba.clone() };
        self.frame.textures.push(TextureOp { id, upload: Some(upload) });
        id
    }

    /// Starts a new frame, freeing the textures that no longer exist.
    pub fn clear(&mut self) {
        self.frame.quads.clear();
        self.frame.layers.clear();
        self.ids.retain(|_, (alive, id)| {
            let keep = alive.strong_count() > 0;
            if !keep {
                self.free.push(*id);
                self.frame.textures.push(TextureOp { id: *id, upload: None });
            }
            keep
        });
    }
}
