//! WA's .dir archives and their .img images, read as WA reads them (from WA's asm): the map
//! generator (landgen.rs) takes a theme's images from its Level.dir.

use std::collections::HashMap;

/// A .dir archive ("DIR\x1A", size, directory offset; the directory: a word, 1024 hash
/// buckets (offsets from the directory), entries {next, data offset, size, name})
pub struct Dir {
    data: Vec<u8>,
    entries: HashMap<String, (usize, usize)>,
}

fn u16_at(b: &[u8], o: usize) -> Option<u32> {
    Some(u16::from_le_bytes(b.get(o..o + 2)?.try_into().ok()?) as u32)
}

fn u32_at(b: &[u8], o: usize) -> Option<u32> {
    Some(u32::from_le_bytes(b.get(o..o + 4)?.try_into().ok()?))
}

impl Dir {
    pub fn parse(data: Vec<u8>) -> Option<Dir> {
        if data.get(0..4)? != b"DIR\x1A" {
            return None;
        }
        let doff = u32_at(&data, 8)? as usize;
        let mut entries = HashMap::new();
        for h in 0..1024 {
            let mut o = u32_at(&data, doff + 4 + h * 4)? as usize;
            while o != 0 {
                let e = doff + o;
                let (next, off, size) = (u32_at(&data, e)?, u32_at(&data, e + 4)?, u32_at(&data, e + 8)?);
                let name = data.get(e + 12..)?;
                let end = name.iter().position(|&c| c == 0)?;
                let name = String::from_utf8_lossy(&name[..end]).to_ascii_lowercase();
                entries.entry(name).or_insert((off as usize, size as usize));
                o = next as usize;
            }
        }
        Some(Dir { data, entries })
    }

    /// An archive by path relative to the WA folder (files.rs)
    pub fn open(path: &str) -> Option<Dir> {
        Dir::parse(crate::files::read(path)?.to_vec())
    }

    /// 0x566520: the entry by name (lower case)
    pub fn get(&self, name: &str) -> Option<&[u8]> {
        let &(o, n) = self.entries.get(&name.to_ascii_lowercase())?;
        self.data.get(o..o + n)
    }
}

/// A decoded image: 1 or 8 bits per pixel, WA's row stride (4-aligned). 8-bit pixels hold
/// the file's colour index where WA holds its display palette slot for it: 0 stays 0, a
/// palette colour 1..=n is nonzero either way (0x5412B0 never hands out slot 0)
pub struct Img {
    pub bpp: u32,
    pub w: i32,
    pub h: i32,
    pub stride: i32,
    pub px: Vec<u8>,
}

/// The decompressor 0x5B29E0: a byte < 0x80 is a literal (through the colour map); else a
/// back reference: n = bits 3..6; n > 0 copies n + 2 bytes from (11-bit offset + 1) back;
/// n = 0 copies the third byte + 18 from (offset) back, offset 0 ends
fn decompress(src: &[u8], dst: &mut [u8], map: &[u8; 256]) -> Option<()> {
    let (mut s, mut d) = (0usize, 0usize);
    loop {
        let a = *src.get(s)? as usize;
        if a < 0x80 {
            *dst.get_mut(d)? = map[a];
            s += 1;
            d += 1;
            continue;
        }
        let off = ((a << 8) | *src.get(s + 1)? as usize) & 0x7FF;
        let n = (a >> 3) & 0xF;
        let (back, count, step) = if n != 0 {
            (off + 1, n + 2, 2)
        } else if off == 0 {
            return Some(());
        } else {
            (off, *src.get(s + 2)? as usize + 0x12, 3)
        };
        for _ in 0..count {
            let v = *dst.get(d.checked_sub(back)?)?;
            *dst.get_mut(d)? = v;
            d += 1;
        }
        s += step;
    }
}

/// An .img file as the stream loader 0x4F5F80 reads it (aligned: arg 1): "IMG\x1A", size,
/// flags word (bpp, 0x8000 palette, 0x4000 compressed; other bits: a name string first, then
/// the flags again), the palette (count, RGB), width, height, padding to 4, the pixels
/// (compressed 0x5B29E0, or rows remapped 0x5B2BEB)
pub fn decode_img(b: &[u8]) -> Option<Img> {
    if b.get(0..4)? != b"IMG\x1A" {
        return None;
    }
    let mut p = 8;
    let mut flags = u16_at(b, p)?;
    p += 2;
    if flags & 0xFFFF_3FF6 != 0 {
        p -= 2;
        while *b.get(p)? != 0 {
            p += 1;
        }
        p += 1;
        flags = u16_at(b, p)?;
        p += 2;
    }
    let mut map = [0u8; 256];
    if flags & 0x8000 != 0 {
        let n = u16_at(b, p)? as usize;
        p += 2 + n * 3;
        for (i, m) in map.iter_mut().enumerate().take(n.min(0xFF) + 1).skip(1) {
            *m = i as u8;
        }
    }
    let w = u16_at(b, p)? as i32;
    let h = u16_at(b, p + 2)? as i32;
    p += 4;
    let bpp = match flags & 0xFF {
        1 => 1,
        8 => 8,
        _ => return None,
    };
    let stride = ((w * bpp as i32 + 7) / 8 + 3) & !3;
    while p & 3 != 0 {
        p += 1;
    }
    let mut px = vec![0u8; (stride * h) as usize];
    if flags & 0x4000 != 0 {
        decompress(b.get(p..)?, &mut px, &map)?;
    } else {
        let row = ((w * bpp as i32 + 7) / 8) as usize;
        for y in 0..h as usize {
            let r = b.get(p + y * row..p + (y + 1) * row)?;
            px[y * stride as usize..y * stride as usize + row].copy_from_slice(r);
        }
        if flags & 0x8000 != 0 && bpp == 8 {
            for v in px.iter_mut() {
                *v = map[*v as usize];
            }
        }
    }
    Some(Img { bpp, w, h, stride, px })
}

/// An .img file palette (RGB as 0x00BBGGRR, entries 1..=n), empty without one
pub fn img_palette(b: &[u8]) -> Option<Vec<u32>> {
    if b.get(0..4)? != b"IMG\x1A" {
        return None;
    }
    let mut p = 8;
    let mut flags = u16_at(b, p)?;
    p += 2;
    if flags & 0xFFFF_3FF6 != 0 {
        p -= 2;
        while *b.get(p)? != 0 {
            p += 1;
        }
        p += 1;
        flags = u16_at(b, p)?;
        p += 2;
    }
    if flags & 0x8000 == 0 {
        return Some(Vec::new());
    }
    let n = u16_at(b, p)? as usize;
    p += 2;
    (0..n).map(|k| Some(u32::from_le_bytes([*b.get(p + 3 * k)?, *b.get(p + 3 * k + 1)?, *b.get(p + 3 * k + 2)?, 0]))).collect()
}
