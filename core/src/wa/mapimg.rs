//! An image map (map type 3) as WA's map loader reads it (CMapEditor 0x48E5C0, strict: no
//! dialogs): a PNG, 8 bits a pixel with a palette, not interlaced; at least 640 x 32, width and
//! height multiples of 8, under 0x7F00 x 0x7F60; palette entry 0 black and at most 0x71
//! colours; its first `waLV` (or `w2lv`, exactly 0x28 bytes) chunk is the map's settings (up to
//! 0x2A bytes; +0x28, the spawn capacity, defaults to 0x12 and over 300 is refused). Big maps
//! (over 0x6EFF x 0x775F) need the settings' +8 set. The pixels are kept as they are (palette
//! indices), the palette as 0x00RRGGBB words read B, G, R from memory.

/// The decoded map: size, palette (index 0 first), pixels (`w` x `h` indices), the 0x2A-byte
/// settings
pub struct ImageMap {
    pub w: u32,
    pub h: u32,
    pub palette: Vec<[u8; 3]>,
    pub pixels: Vec<u8>,
    pub settings: [u8; 0x2A],
}

fn be32(b: &[u8], o: usize) -> Option<u32> {
    b.get(o..o + 4).map(|x| u32::from_be_bytes([x[0], x[1], x[2], x[3]]))
}

/// The map from a replay's map payload after its type word (the PNG file); the reason WA
/// would refuse it
pub fn decode(png: &[u8]) -> Result<ImageMap, String> {
    if png.get(..8) != Some(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]) {
        return Err("not a PNG".into());
    }
    let mut o = 8;
    let (mut w, mut h, mut depth, mut ctype, mut interlace) = (0, 0, 0, 0, 0);
    let mut palette: Vec<[u8; 3]> = Vec::new();
    let mut idat = Vec::new();
    let mut settings: Option<[u8; 0x2A]> = None;
    let mut refused = false;
    loop {
        let len = be32(png, o).ok_or("truncated PNG")? as usize;
        let kind = png.get(o + 4..o + 8).ok_or("truncated PNG")?;
        let data = png.get(o + 8..o + 8 + len).ok_or("truncated PNG")?;
        match kind {
            b"IHDR" => {
                w = be32(data, 0).ok_or("IHDR")?;
                h = be32(data, 4).ok_or("IHDR")?;
                depth = *data.get(8).ok_or("IHDR")?;
                ctype = *data.get(9).ok_or("IHDR")?;
                interlace = *data.get(12).ok_or("IHDR")?;
            }
            b"PLTE" => palette = data.chunks(3).filter(|c| c.len() == 3).map(|c| [c[0], c[1], c[2]]).collect(),
            b"IDAT" => idat.extend_from_slice(data),
            // the first settings chunk only (0x48E530)
            b"waLV" | b"w2lv" if settings.is_none() => {
                let ok = if kind == b"w2lv" { len == 0x28 } else { len >= 0x28 };
                if ok {
                    let mut s = [0u8; 0x2A];
                    s[0x28] = 0x12;
                    let n = len.min(0x2A);
                    s[..n].copy_from_slice(&data[..n]);
                    refused = len > 0x2A || u16::from_le_bytes([s[0x28], s[0x29]]) > 300;
                    settings = Some(s);
                }
            }
            b"IEND" => break,
            _ => {}
        }
        o += 12 + len;
    }
    let settings = settings.ok_or("no waLV settings chunk")?;
    if refused {
        return Err("map settings refused".into());
    }
    if depth != 8 || ctype != 3 || interlace != 0 {
        return Err("not an 8-bit palette PNG".into());
    }
    if w < 0x280 || h < 0x20 {
        return Err("map too small".into());
    }
    if w > 0x7EFF || h > 0x7F5F {
        return Err("map too big".into());
    }
    if (w > 0x6EFF || h > 0x775F) && u32::from_le_bytes([settings[8], settings[9], settings[10], settings[11]]) == 0 {
        return Err("big map without its flag".into());
    }
    if w & 7 != 0 || h & 7 != 0 {
        return Err("map size not a multiple of 8".into());
    }
    if palette.first().is_some_and(|c| *c != [0, 0, 0]) || palette.len() > 0x71 {
        return Err("palette entry 0 not black, or over 0x71 colours".into());
    }
    let raw = miniz_oxide::inflate::decompress_to_vec_zlib(&idat).map_err(|e| format!("PNG data: {e:?}"))?;
    let (wu, hu) = (w as usize, h as usize);
    if raw.len() < (wu + 1) * hu {
        return Err("PNG data short".into());
    }
    // the rows: a filter byte, then the indices (1 byte a pixel)
    let mut pixels = vec![0u8; wu * hu];
    for y in 0..hu {
        let f = raw[y * (wu + 1)];
        let src = &raw[y * (wu + 1) + 1..(y + 1) * (wu + 1)];
        for x in 0..wu {
            let a = if x > 0 { pixels[y * wu + x - 1] } else { 0 };
            let b = if y > 0 { pixels[(y - 1) * wu + x] } else { 0 };
            let c = if x > 0 && y > 0 { pixels[(y - 1) * wu + x - 1] } else { 0 };
            let v = src[x];
            pixels[y * wu + x] = match f {
                0 => v,
                1 => v.wrapping_add(a),
                2 => v.wrapping_add(b),
                3 => v.wrapping_add(((a as u16 + b as u16) / 2) as u8),
                4 => {
                    let p = a as i16 + b as i16 - c as i16;
                    let (pa, pb, pc) = ((p - a as i16).abs(), (p - b as i16).abs(), (p - c as i16).abs());
                    v.wrapping_add(if pa <= pb && pa <= pc { a } else if pb <= pc { b } else { c })
                }
                _ => return Err("PNG filter".into()),
            };
        }
    }
    Ok(ImageMap { w, h, palette, pixels, settings })
}
