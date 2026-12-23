//! What a recording `Canvas` hands to the GPU: one quad per primitive, in draw order.
use crate::assets::TextureData;
use std::collections::HashMap;

/// How a quad finds its colour; the shader's `mode`.
pub const SOLID: u32 = 0;
pub const NEAREST: u32 = 1;
pub const LINEAR: u32 = 2;
pub const PREMULTIPLIED: u32 = 3;
pub const ROTATED: u32 = 4;
pub const FLIPPED: u32 = 8;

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
    /// Index into `DisplayList::textures`; solid quads use any.
    pub texture: usize,
    pub blend: Blend,
}

pub struct Upload {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

#[derive(Default)]
pub struct DisplayList {
    pub quads: Vec<Quad>,
    /// Every texture seen so far. Kept between frames, so each is uploaded once.
    pub textures: Vec<Upload>,
    /// Keyed by where a texture's bytes live, which holds while the prototype never frees one.
    ids: HashMap<(usize, usize), usize>,
}

impl DisplayList {
    pub fn texture(&mut self, t: &TextureData) -> usize {
        let next = self.textures.len();
        *self.ids.entry((t.rgba.as_ptr() as usize, t.rgba.len())).or_insert_with(|| {
            self.textures.push(Upload { width: t.width, height: t.height, rgba: t.rgba.clone() });
            next
        })
    }
}
