//! Original Proton RTPACK / RTTXTR / RTFONT readers. See docs/research/title-assets.md.
use std::{collections::HashMap, fs, io::Read, path::Path};

const MAX_ASSET: usize = 256 * 1024 * 1024;

#[derive(Clone, Debug)]
pub struct TextureData {
    pub width: u32,
    pub height: u32,
    pub original_width: u32,
    pub original_height: u32,
    pub rgba: Vec<u8>,
}

#[derive(Clone, Debug)]
pub struct Glyph {
    pub x: u16,
    pub y: u16,
    pub width: u16,
    pub height: u16,
    pub offset_x: i16,
    pub offset_y: i16,
    pub advance: i16,
}

#[derive(Clone, Debug)]
pub struct BitmapFont {
    pub line_height: u16,
    pub first_char: u16,
    pub glyphs: Vec<Glyph>,
    pub texture: TextureData,
    pub kerning: HashMap<(u16, u16), i8>,
    pub colors: HashMap<char, [u8; 4]>,
}

impl BitmapFont {
    pub fn glyph(&self, c: char) -> Option<&Glyph> {
        let index = (c as u32).checked_sub(self.first_char as u32)?;
        self.glyphs.get(index as usize)
    }
    pub fn text_width(&self, text: &str, scale: f32) -> f32 {
        let mut width = 0.0f32;
        let mut maximum = 0.0f32;
        let mut previous = None;
        let mut chars = text.chars();
        while let Some(c) = chars.next() {
            // Native RTFONT measures visible glyphs; inline color records consume no width.
            if c == '`' {
                chars.next();
                continue;
            }
            if c == '\n' {
                maximum = maximum.max(width);
                width = 0.0;
                previous = None;
                continue;
            }
            if let Some(g) = self.glyph(c) {
                if let Some(p) = previous {
                    width += *self.kerning.get(&(p, c as u16)).unwrap_or(&0) as f32;
                }
                width += if g.advance == 0 {
                    g.width as f32
                } else {
                    g.advance as f32
                };
                previous = Some(c as u16);
            }
        }
        maximum.max(width) * scale
    }
    /// Windows RTFont::MeasureText14005d668 uses the deepest visible glyph,
    /// including its vertical bearing, rather than the nominal line height.
    pub fn text_height(&self, text: &str, scale: f32) -> f32 {
        let mut chars = text.chars();
        let mut line = 0.;
        let mut bottom: f32 = 0.;
        while let Some(c) = chars.next() {
            if c == '`' {
                chars.next();
                continue;
            }
            if c == '\n' {
                line += self.line_height as f32;
                continue;
            }
            if c == ' ' {
                continue;
            }
            if let Some(g) = self.glyph(c) {
                bottom = bottom.max(line + g.height as f32 + g.offset_y as f32);
            }
        }
        bottom * scale
    }
}

fn slice(data: &[u8], at: usize, count: usize) -> Result<&[u8], String> {
    let end = at.checked_add(count).ok_or("asset offset overflow")?;
    data.get(at..end)
        .ok_or_else(|| format!("truncated asset at {at}, need {count} bytes"))
}
fn u16_at(data: &[u8], at: usize) -> Result<u16, String> {
    Ok(u16::from_le_bytes(slice(data, at, 2)?.try_into().unwrap()))
}
fn i16_at(data: &[u8], at: usize) -> Result<i16, String> {
    Ok(u16_at(data, at)? as i16)
}
fn u32_at(data: &[u8], at: usize) -> Result<u32, String> {
    Ok(u32::from_le_bytes(slice(data, at, 4)?.try_into().unwrap()))
}

pub fn unpack(data: &[u8]) -> Result<Vec<u8>, String> {
    if data.len() > MAX_ASSET {
        return Err("asset exceeds size limit".into());
    }
    if !data.starts_with(b"RTPACK") {
        return Ok(data.to_vec());
    }
    let packed = u32_at(data, 8)? as usize;
    let unpacked = u32_at(data, 12)? as usize;
    if unpacked > MAX_ASSET {
        return Err("unpacked asset exceeds size limit".into());
    }
    if *slice(data, 16, 1)?.first().unwrap() != 1 {
        return Err("unsupported RTPACK compression".into());
    }
    let mut decoder = flate2::read::ZlibDecoder::new(slice(data, 32, packed)?);
    let mut result = Vec::with_capacity(unpacked);
    (&mut decoder)
        .take((unpacked + 1) as u64)
        .read_to_end(&mut result)
        .map_err(|e| e.to_string())?;
    if result.len() != unpacked {
        return Err("RTPACK unpacked size mismatch".into());
    }
    Ok(result)
}

pub fn load_texture(path: impl AsRef<Path>) -> Result<TextureData, String> {
    decode_texture(&fs::read(path).map_err(|e| e.to_string())?)
}
pub fn decode_texture(data: &[u8]) -> Result<TextureData, String> {
    let data = unpack(data)?;
    if !data.starts_with(b"RTTXTR") {
        return Err("expected RTTXTR signature".into());
    }
    slice(&data, 0, 124)?;
    let height = u32_at(&data, 8)?;
    let width = u32_at(&data, 12)?;
    let format = u32_at(&data, 16)?;
    let original_height = u32_at(&data, 20)?;
    let original_width = u32_at(&data, 24)?;
    let alpha = data[28] != 0;
    let mips = u32_at(&data, 32)?;
    if width == 0 || height == 0 || mips == 0 {
        return Err("empty RTTXTR texture".into());
    }
    let pixels = (width as usize)
        .checked_mul(height as usize)
        .ok_or("texture size overflow")?;
    if pixels > MAX_ASSET / 4 {
        return Err("texture exceeds size limit".into());
    }
    if u32_at(&data, 100)? != height || u32_at(&data, 104)? != width {
        return Err("RTTXTR mip dimensions disagree".into());
    }
    let payload = slice(&data, 124, u32_at(&data, 108)? as usize)?;
    let rgba = if format == 20_000_000 && payload.starts_with(&[0xff, 0xd8]) {
        let image = image::load_from_memory(payload)
            .map_err(|e| e.to_string())?
            .to_rgba8();
        if image.width() != width || image.height() != height {
            return Err("embedded image dimensions disagree".into());
        }
        image.into_raw()
    } else if format == 5121 || format == 20_000_000 {
        let channels = if alpha && format == 5121 { 4 } else { 3 };
        if payload.len() != pixels * channels {
            return Err("RTTXTR pixel byte count mismatch".into());
        }
        if channels == 4 {
            payload.to_vec()
        } else {
            payload
                .chunks_exact(3)
                .flat_map(|p| [p[0], p[1], p[2], 255])
                .collect()
        }
    } else {
        return Err(format!("unsupported RTTXTR pixel format {format}"));
    };
    Ok(TextureData {
        width,
        height,
        original_width,
        original_height,
        rgba,
    })
}

pub fn load_font(path: impl AsRef<Path>) -> Result<BitmapFont, String> {
    decode_font(&fs::read(path).map_err(|e| e.to_string())?)
}
pub fn decode_font(data: &[u8]) -> Result<BitmapFont, String> {
    let data = unpack(data)?;
    if !data.starts_with(b"RTFONT") {
        return Err("expected RTFONT signature".into());
    }
    slice(&data, 0, 152)?;
    let line_height = u16_at(&data, 10)?;
    let first_char = u16_at(&data, 18)?;
    let end_char = u16_at(&data, 20)?;
    let count = end_char
        .checked_sub(first_char)
        .ok_or("invalid RTFONT character range")? as usize;
    let kern_count = u16_at(&data, 26)? as usize;
    let color_count = u16_at(&data, 24)? as usize;
    let mut glyphs = Vec::with_capacity(count);
    let mut at = 152;
    for _ in 0..count {
        slice(&data, at, 32)?;
        glyphs.push(Glyph {
            x: u16_at(&data, at)?,
            y: u16_at(&data, at + 2)?,
            width: u16_at(&data, at + 4)?,
            height: u16_at(&data, at + 6)?,
            offset_x: i16_at(&data, at + 8)?,
            offset_y: i16_at(&data, at + 10)?,
            advance: i16_at(&data, at + 28)?,
        });
        at += 32;
    }
    let mut kerning = HashMap::new();
    for _ in 0..kern_count {
        kerning.insert(
            (u16_at(&data, at)?, u16_at(&data, at + 2)?),
            i16_at(&data, at + 4)? as i8,
        );
        at += 6;
    }
    let mut colors = HashMap::new();
    for _ in 0..color_count {
        let c = slice(&data, at, 8)?;
        // Proton stores A,R,G,B bytes; font alpha is replaced at draw time.
        colors.insert(c[4] as char, [c[1], c[2], c[3], c[0]]);
        at += 8;
    }
    let texture = decode_texture(data.get(at..).ok_or("missing RTFONT texture")?)?;
    for g in &glyphs {
        if g.x as u32 + g.width as u32 > texture.width
            || g.y as u32 + g.height as u32 > texture.height
        {
            return Err("RTFONT glyph outside atlas".into());
        }
    }
    Ok(BitmapFont {
        line_height,
        first_char,
        glyphs,
        texture,
        kerning,
        colors,
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn original_font_measures_color_records_without_visible_advance() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../gameFiles/Growtopia v2-994");
        if !root
            .join("interface/font_century_gothicx2.rtfont")
            .is_file()
        {
            return;
        }
        let font = super::load_font(root.join("interface/font_century_gothicx2.rtfont")).unwrap();
        assert_eq!(
            font.text_width("Bedrock (Rarity: `$1``)", 1.),
            font.text_width("Bedrock (Rarity: 1)", 1.)
        );
        assert_eq!(
            font.text_width("`4Dirt``\n`$Seed", 0.5),
            font.text_width("Dirt\nSeed", 0.5)
        );
    }
    use super::*;
    #[test]
    fn original_asset_inventory() {
        // Operator fixtures remain outside the published source tree.
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../gameFiles/Growtopia v2-994");
        if !root.exists() {
            return;
        }
        fn visit(root: &Path, count: &mut usize) {
            for item in fs::read_dir(root).unwrap() {
                let path = item.unwrap().path();
                if path.is_dir() {
                    visit(&path, count);
                } else if path.extension().is_some_and(|e| e == "rttex") {
                    let tex =
                        load_texture(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
                    assert_eq!(tex.rgba.len(), tex.width as usize * tex.height as usize * 4);
                    *count += 1;
                }
            }
        }
        let mut count = 0;
        visit(&root, &mut count);
        assert_eq!(count, 911);
        for name in [
            "font_century_gothic",
            "font_century_gothicx2",
            "font_century_gothic_big",
            "font_century_gothic_bigx2",
            "font_icon_font",
        ] {
            let font = load_font(root.join(format!("interface/{name}.rtfont"))).unwrap();
            assert_eq!(font.glyphs.len(), 479);
            assert_eq!(font.first_char, 32);
        }
        let font = load_font(root.join("interface/font_century_gothic_bigx2.rtfont")).unwrap();
        assert_eq!(font.line_height, 80);
        assert_eq!(font.glyph('A').unwrap().advance, 50);
    }
    #[test]
    fn rejects_truncated_assets_and_bombs() {
        assert!(decode_texture(b"RTTXTR").is_err());
        assert!(decode_font(b"RTFONT").is_err());
        let mut data = vec![0; 32];
        data[..6].copy_from_slice(b"RTPACK");
        data[12..16].copy_from_slice(&u32::MAX.to_le_bytes());
        assert!(unpack(&data).is_err());
    }
}
