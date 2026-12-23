//! Original Proton RTPACK / RTTXTR / RTFONT readers. See docs/research/title-assets.md.
use std::{collections::HashMap, fs, io::Read, path::Path};

const MAX_ASSET: usize = 256 * 1024 * 1024;

#[derive(Debug)]
pub struct TextureData {
    /// Identifies these bytes to the GPU, which drops its copy once every holder is gone.
    pub key: std::sync::Arc<()>,
    pub width: u32,
    pub height: u32,
    pub original_width: u32,
    pub original_height: u32,
    pub rgba: Vec<u8>,
}

/// A copy gets a key of its own: it may be changed, as the mirrored cloud is.
impl Clone for TextureData {
    fn clone(&self) -> Self {
        Self {
            key: Default::default(),
            width: self.width.clone(),
            height: self.height.clone(),
            original_width: self.original_width.clone(),
            original_height: self.original_height.clone(),
            rgba: self.rgba.clone(),
        }
    }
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

/// One step of the native RTFont text walk (`RTFont::DrawScaled` / `MeasureText`).
#[derive(Clone, Copy, Debug)]
pub enum TextStep<'a> {
    /// A drawn glyph. `kerning` is the unscaled kerning added before it.
    Glyph {
        c: char,
        glyph: &'a Glyph,
        kerning: i8,
    },
    Newline,
    /// "`x" with a known trigger: push that colour state.
    Push(char),
    /// "``": pop one colour state when more than one remains.
    Pop,
}

impl BitmapFont {
    pub fn glyph(&self, c: char) -> Option<&Glyph> {
        let index = (c as u32).checked_sub(self.first_char as u32)?;
        self.glyphs.get(index as usize)
    }
    /// The native colour-code and kerning walk shared by drawing and measuring.
    ///
    /// 5.63 `MeasureText` 1407a2170 and the byte variant 14079d7c0 (5.43
    /// `RTFont::DrawScaled` 140dee2e0, `MeasureText` 140df2060):
    /// - "`" + a known trigger pushes a state and consumes both characters;
    ///   "``" pops (both consumed); a trailing "`" is skipped.
    /// - An unknown trigger is not consumed: the "`" itself is drawn and the
    ///   next character follows normally (1407a22d4 falls into the glyph path).
    /// - Kerning uses the raw previous character, so a colour trigger counts.
    ///   Its gate lags one glyph (`mov rbx, r13` at 1407a23f3): the pointer
    ///   checked is the glyph drawn *before* the previous one, so the first
    ///   glyph pair of the text is never kerned. A newline, or a character
    ///   without a glyph, clears the gate but not the remembered glyph.
    pub fn walk<'a>(&'a self, text: &str, mut visit: impl FnMut(TextStep<'a>)) {
        let chars: Vec<char> = text.chars().collect();
        let mut i = 0;
        let mut drawn_before = false;
        let mut gate = false;
        while i < chars.len() {
            let c = chars[i];
            if c == '`' {
                match chars.get(i + 1) {
                    None => break,
                    Some('`') => {
                        visit(TextStep::Pop);
                        i += 2;
                        continue;
                    }
                    Some(&t) if self.colors.contains_key(&t) => {
                        visit(TextStep::Push(t));
                        i += 2;
                        continue;
                    }
                    Some(_) => {}
                }
            }
            if c == '\n' {
                visit(TextStep::Newline);
                gate = false;
                i += 1;
                continue;
            }
            match self.glyph(c) {
                Some(glyph) => {
                    let kerning = if gate {
                        let previous = chars[i - 1] as u32 as u16;
                        *self.kerning.get(&(previous, c as u32 as u16)).unwrap_or(&0)
                    } else {
                        0
                    };
                    visit(TextStep::Glyph { c, glyph, kerning });
                    gate = drawn_before;
                    drawn_before = true;
                }
                None => gate = false,
            }
            i += 1;
        }
    }
    pub fn text_width(&self, text: &str, scale: f32) -> f32 {
        let mut width = 0.0f32;
        let mut maximum = 0.0f32;
        self.walk(text, |step| match step {
            TextStep::Glyph { glyph, kerning, .. } => {
                width += kerning as f32;
                width += if glyph.advance == 0 {
                    glyph.width as f32
                } else {
                    glyph.advance as f32
                };
            }
            TextStep::Newline => {
                maximum = maximum.max(width);
                width = 0.0;
            }
            _ => {}
        });
        maximum.max(width) * scale
    }
    /// 5.63 `RTFont::MeasureText` 1407a2170 uses the deepest measured glyph,
    /// including its vertical bearing, rather than the nominal line height.
    /// The space glyph counts too (the fonts have one, so 1407a22db takes the
    /// glyph path for ' ').
    pub fn text_height(&self, text: &str, scale: f32) -> f32 {
        let mut line = 0.;
        let mut bottom: f32 = 0.;
        self.walk(text, |step| match step {
            TextStep::Newline => line += self.line_height as f32,
            TextStep::Glyph { glyph, .. } => {
                bottom = bottom.max(line + glyph.height as f32 + glyph.offset_y as f32);
            }
            _ => {}
        });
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
        key: Default::default(),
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
        // The native trigger search is linear, so the first duplicate wins.
        colors.entry(c[4] as char).or_insert([c[1], c[2], c[3], c[0]]);
        at += 8;
    }
    // RTFont::Load (5.43 140df1770) adds a white state for '0' when a font has none.
    if colors.is_empty() {
        colors.insert('0', [255, 255, 255, 255]);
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
    /// Characters 32..=0x150, each 10 wide, with "AV" kerned by -3 and colours '4'/'2'.
    fn synthetic_font() -> BitmapFont {
        let glyphs = (32..=0x150)
            .map(|_| Glyph { x: 0, y: 0, width: 10, height: 12, offset_x: 0, offset_y: 2, advance: 10 })
            .collect();
        BitmapFont {
            line_height: 20,
            first_char: 32,
            glyphs,
            texture: TextureData { key: Default::default(), width: 1, height: 1, original_width: 1, original_height: 1, rgba: vec![0; 4] },
            kerning: HashMap::from([(('A' as u16, 'V' as u16), -3), (('`' as u16, 'V' as u16), -2)]),
            colors: HashMap::from([('4', [255, 0, 0, 255]), ('2', [0, 255, 0, 255])]),
        }
    }
    fn steps(font: &BitmapFont, text: &str) -> Vec<String> {
        let mut out = Vec::new();
        font.walk(text, |step| {
            out.push(match step {
                TextStep::Glyph { c, kerning, .. } => format!("{c}{kerning}"),
                TextStep::Newline => "nl".into(),
                TextStep::Push(t) => format!("push{t}"),
                TextStep::Pop => "pop".into(),
            })
        });
        out
    }
    #[test]
    fn colour_codes_follow_native_walk() {
        let font = synthetic_font();
        // Known trigger pushes, "``" pops, unknown trigger draws the backtick.
        assert_eq!(steps(&font, "`4a``b"), ["push4", "a0", "pop", "b0"]);
        assert_eq!(steps(&font, "`zq"), ["`0", "z0", "q0"]);
        // A trailing backtick is consumed.
        assert_eq!(steps(&font, "a`"), ["a0"]);
        assert_eq!(font.text_width("`4ab``", 1.), 20.);
        assert_eq!(font.text_width("`zq", 1.), 30.);
    }
    #[test]
    fn kerning_gate_lags_one_glyph_and_uses_the_raw_previous_char() {
        let font = synthetic_font();
        // The first pair of the text is not kerned.
        assert_eq!(steps(&font, "AV"), ["A0", "V0"]);
        assert_eq!(steps(&font, "xAV"), ["x0", "A0", "V-3"]);
        // After a newline the gate is clear for one glyph, then pairs kern again.
        assert_eq!(steps(&font, "xy
AV"), ["x0", "y0", "nl", "A0", "V-3"]);
        // A colour code makes the raw previous character '4', not 'A'.
        assert_eq!(steps(&font, "xA`4V"), ["x0", "A0", "push4", "V0"]);
        assert_eq!(font.text_width("xAV", 1.), 27.);
    }
    #[test]
    fn text_height_counts_spaces() {
        let font = synthetic_font();
        assert_eq!(font.text_height(" ", 1.), 14.);
        assert_eq!(font.text_height("a\n ", 1.), 34.);
    }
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
