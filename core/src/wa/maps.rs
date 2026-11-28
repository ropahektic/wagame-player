//! A replay's map as the `data\land.dat` file WA's world constructor loads:
//! - type 2, generated: WA's landscape generator (landgen.rs) from the seeds and the theme;
//! - type 3, image: the PNG (mapimg.rs) in a MapView, then WA's own MapView::CopyInfo;
//! - type 1, drawn: the mask as LEADTOOLS stored it, decoded by WA's LMB filter (lflmb10N.dll,
//!   transliterated like WA.exe), in a MapView, then CopyInfo.

use std::sync::Arc;

use super::call::Regs;
use super::landgen::{generate, Grid, Palette, Params, Theme};
use super::load::{Loader, GI};
use super::mem::Mem;
use super::{Gap, Wa};
use crate::wagame::WaGame;

/// The replay's map as the headful start takes it: generated (landgen.rs, its land.dat
/// written by `land_dat_bytes`) or an image (mapimg.rs, its land.dat made by WA's own
/// MapView::CopyInfo)
pub enum MapIn<'a> {
    Generated(&'a LandDat),
    Image(&'a super::mapimg::ImageMap),
    /// a drawn map (type 1): its settings (0x28 bytes) and its mask as LEADTOOLS stored it
    Drawn(&'a [u8]),
}

/// The theme names (0x649BA0) by the map header's theme index
const THEMES: [&str; 29] = ["-Beach", "-Desert", "-Farm", "-Forest", "-Hell", "Art", "Cheese", "Construction", "Desert", "Dungeon", "Easter", "Forest", "Fruit", "Gulf", "Hell", "Hospital", "Jungle", "Manhattan", "Medieval", "Music", "Pirate", "Snow", "Space", "Sports", "Tentacle", "Time", "Tools", "Tribal", "Urban"];

/// What `data\land.dat` holds for the world (GenerateAndSave 0x579580 writes it, LoadLandDat
/// 0x575BC0 reads it back): three header ints (the cavern flag, the water level %, the spawn
/// minimum), the spawn points, the 8bpp terrain, the collision mask, the background mask, the
/// theme's level directory and its second name
pub struct LandDat {
    pub cave: i32,
    pub water: i32,
    pub third: i32,
    pub points: Vec<(i32, i32)>,
    pub terrain: Grid,
    pub collision: Grid,
    pub background: Grid,
    pub level_dir: String,
    pub name2: String,
    /// the landscape palette's colours by slot (the terrain's indices)
    pub palette: [u32; 256],
}

/// The WA install's data directory, relative to the WA folder (files.rs)
pub fn data_dir() -> String {
    "Data".to_string()
}

/// The map of a replay of type 2 as MapView::Load 0x44A9A0 / CopyInfo 0x449B60 make it (after
/// the loader built GameInfo): the header (+0x520 seed, +0x534 object seed, +0x524 cavern,
/// +0x530 variant, +0x538 objects %, +0x53C bridges %, +0x540 water %, the theme word split
/// by 0x491530), the grass mode (ValidateForGenerate 0x44B540), the spawn capacity, the theme's
/// Level.dir; GenerateAndSave's land.dat
pub fn land_for(l: &mut Loader, g: &WaGame) -> Option<LandDat> {
    if g.map_type() != 2 || g.map_payload.len() < 44 {
        return None;
    }
    let w = |k: usize| i32::from_le_bytes(g.map_payload[4 * k..4 * k + 4].try_into().unwrap());
    let w9 = w(9);
    let (mut idx, hi) = (w9 & 0xFFFF, w9 >> 16);
    if (hi == -1 && idx == 0x1A) || (hi == 0 && idx >= 0x1A) {
        idx += 1;
    }
    let theme = THEMES.get(idx as usize)?;
    let grass_mode = if hi > 0 { 0x2B } else if hi == -1 { -2 } else if hi == -2 { -4 } else { -1 };
    let ver = l.m.i32(GI + 0xD778);
    // CPlayers::GetTotalWorms (0x46A660)
    let worms: i32 = g.teams.iter().map(|t| t.worm_count as i32).sum();
    let f1 = l.m.r8(0x0088_DAF1);
    let d935 = l.m.r8(GI + 0xD935);
    let capacity = if ver >= 0x3B && worms >= 0x13 { 300 } else if ver >= 0x3A && (f1 >= 8 || (d935 != 0 && d935 != 8)) { 300 } else { 0x20 };
    // WA keeps the paths relative to its folder
    let level_dir = format!(r"Data\level\{theme}");
    let dir = super::assets::Dir::open(&format!(r"{}\Level\{theme}\Level.dir", data_dir()))?;
    let mut pal = Palette::new(1, 0xFF);
    let th = Theme::load(&dir, &mut pal)?;
    let water = w(8);
    let prm = Params {
        seed: w(1) as u32,
        obj_seed: w(2) as u32,
        cave: w(3).clamp(0, 1) != 0,
        variant: w(4).clamp(0, 3),
        objects: w(6),
        bridges: w(7),
        b4: water,
        grass_mode,
        capacity,
    };
    let (c, lay) = generate(&mut l.m, &th, &prm);
    Some(LandDat {
        cave: w(3).clamp(0, 1),
        water,
        third: 0x12,
        points: lay.points,
        terrain: c.terrain,
        collision: lay.a,
        background: lay.c,
        level_dir,
        name2: r"Data\water\blue".to_string(),
        palette: pal.colors,
    })
}

impl Wa {
    /// The map's land.dat bytes (it names its theme's folder, which WA's loader 0x575BC0 needs)
    pub(super) fn land_dat(&mut self, map: MapIn) -> Result<Vec<u8>, Gap> {
        let land = match map {
            MapIn::Generated(ld) => land_dat_bytes(&mut self.m, ld),
            MapIn::Image(im) => self.image_land_dat(im)?,
            MapIn::Drawn(p) => self.drawn_land_dat(p)?,
        };
        land_dat_level_dir(&land).ok_or(Gap::Fn(0x0057_5BC0))?;
        Ok(land)
    }

    /// An image map's land.dat as WA makes it: a MapView filled as MapView::Load 0x44A9A0 fills
    /// it for type 3 (the settings at +0x520.., the theme split by 0x491530, the image's size,
    /// palette (B, G, R, 0 words at +0x291F0) and pixels), then MapView::CopyInfo 0x449B60 (ESI =
    /// the MapView): WA checks it, builds the landscape (0x5791F0) and writes data\land.dat
    fn image_land_dat(&mut self, im: &super::mapimg::ImageMap) -> Result<Vec<u8>, Gap> {
        // MFC's string manager (0x6B1B4C) as its static constructor 0x5C747B makes it at start-up
        // (which never runs here): the frontend builds its paths with CStrings
        if self.m.r32(0x006B_1B4C) == 0 {
            self.gen_call(0x005C_747B, Regs { ecx: 0x006B_1B4C, ..Default::default() }, &[])?;
        }
        let mv = self.malloc(0x2_9620)?;
        self.memset(mv, 0, 0x2_9620);
        let s = &im.settings;
        let rd = |o: usize| u32::from_le_bytes([s[o], s[o + 1], s[o + 2], s[o + 3]]);
        self.m.w32(mv + 0x554, 3);
        for (f, o) in [(0x520, 0), (0x534, 4), (0x524, 8), (0x530, 0xC), (0x2_9618, 0x10), (0x538, 0x14), (0x53C, 0x18), (0x540, 0x1C), (0x52C, 0x24)] {
            let v = rd(o);
            self.m.w32(mv + f, v);
        }
        self.m.w32(mv + 0x548, u16::from_le_bytes([s[0x28], s[0x29]]) as u32);
        self.gen_call(0x0049_1530, Regs { eax: rd(0x20), ecx: mv + 0x528, ..Default::default() }, &[mv + 0x544])?;
        let n = im.palette.len() as u32;
        for (f, v) in [(0x2_9610, im.h), (0x2_9608, n), (0x2_960C, im.w), (0x2_95F0, im.w), (0x2_95F4, im.h), (0x2_95F8, n)] {
            self.m.w32(mv + f, v);
        }
        for (k, c) in im.palette.iter().enumerate() {
            let e = mv + 0x2_91F0 + k as u32 * 4;
            self.m.w8(e, c[2]);
            self.m.w8(e + 1, c[1]);
            self.m.w8(e + 2, c[0]);
        }
        self.m.w32(mv + 0x2_95FC, mv + 0x2_91F0);
        let px = self.malloc(im.w * im.h)?;
        for (k, &p) in im.pixels.iter().enumerate() {
            self.m.w8(px + k as u32, p);
        }
        self.m.w32(mv + 0x2_9600, px);
        self.gen_call(0x0044_9B60, Regs { esi: mv, ..Default::default() }, &[])?;
        self.vfs.get(&super::crt::vfs_key(r"data\land.dat")).map(|d| d.to_vec()).ok_or(Gap::Fn(0x0044_9B60))
    }

    /// A module (an image filter DLL of the WA folder) mapped at its preferred base, its imports
    /// bound to host addresses (host.rs); its code is transliterated with WA's (spec "modules")
    fn map_dll(&mut self, name: &str) -> Result<(), Gap> {
        // the DLL from the engine itself (wagen/modfiles.rs): a browser won't read a .dll
        let key = name.to_ascii_lowercase();
        let pe = match super::wagen::MODULE_FILES.iter().find(|(n, _)| *n == key) {
            Some((_, b)) => std::sync::Arc::new(b.to_vec()),
            None => crate::files::read(name).ok_or(Gap::Fn(0x1FD9_24C0))?,
        };
        let u16_at = |o: usize| pe.get(o..o + 2).map(|b| u16::from_le_bytes([b[0], b[1]]) as usize);
        let u32_at = |o: usize| pe.get(o..o + 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize);
        let bad = || Gap::Fn(0x1FD9_24C0);
        let nt = u32_at(0x3C).ok_or_else(bad)?;
        let (nsec, opt) = (u16_at(nt + 6).ok_or_else(bad)?, u16_at(nt + 20).ok_or_else(bad)?);
        let base = u32_at(nt + 24 + 28).ok_or_else(bad)? as u32;
        if self.m.block(base).is_some() {
            return Ok(());
        }
        let size = (u32_at(nt + 24 + 56).ok_or_else(bad)? + 3) & !3;
        let mut img = vec![0u8; size];
        for k in 0..nsec {
            let sh = nt + 24 + opt + k * 40;
            let (va, rs, raw) = (u32_at(sh + 12).ok_or_else(bad)?, u32_at(sh + 16).ok_or_else(bad)?, u32_at(sh + 20).ok_or_else(bad)?);
            for i in 0..rs {
                if let (Some(d), Some(&b)) = (img.get_mut(va + i), pe.get(raw + i)) {
                    *d = b;
                }
            }
        }
        // the headers too (the module reads none, but the import directory sits in .idata)
        for (i, &b) in pe.iter().take(0x1000.min(size)).enumerate() {
            img[i] = b;
        }
        let words: Vec<u32> = img.chunks(4).map(|c| u32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
        self.m.map_words(base, &words);
        super::host::bind_module_imports(&mut self.m, &pe, base);
        Ok(())
    }

    /// A drawn map's mask (1920 x 696, 1 bit a pixel, rows top first, 240 bytes each) from its
    /// LEADTOOLS file (`ltri`: the LTRI header and data) as WA gets it (L_LoadFileOffset through
    /// the LMB filter lflmb10N.dll): the filter's fltLoad 0x1FD924C0, transliterated, on a load
    /// request (+0 the file name, +4 the bitmap's info: +8 its width, +0xC its rows; +8 the row
    /// callback; +0x448 the read buffer's size; +0x46C the file's info), its rows collected
    fn drawn_mask(&mut self, ltri: &[u8]) -> Result<Vec<u8>, Gap> {
        self.map_dll("lflmb10N.dll")?;
        Arc::make_mut(&mut self.vfs).insert(super::crt::vfs_key("<ltri>"), Arc::new(ltri.to_vec()));
        let name = self.malloc(8)?;
        for (k, &c) in b"<ltri>\0".iter().enumerate() {
            self.m.w8(name + k as u32, c);
        }
        let (w, h) = (0x780u32, 0x2B8u32);
        let info = self.malloc(0x100)?;
        self.memset(info, 0, 0x100);
        self.m.w32(info + 8, w);
        self.m.w32(info + 0xC, h);
        let finfo = self.malloc(0x100)?;
        self.memset(finfo, 0, 0x100);
        let req = self.malloc(0x500)?;
        self.memset(req, 0, 0x500);
        self.m.w32(req, name);
        self.m.w32(req + 4, info);
        self.m.w32(req + 8, super::host::LT_ROWS);
        self.m.w32(req + 0x448, 0x8000);
        self.m.w32(req + 0x46C, finfo);
        self.lt_rows.clear();
        let rc = self.gen_call(0x1FD9_24C0, Regs::default(), &[req])?;
        if rc != 1 || self.lt_rows.len() != h as usize {
            return Err(Gap::Fn(0x1FD9_24C0));
        }
        let mut mask = vec![0u8; (w / 8 * h) as usize];
        for (row, bits) in std::mem::take(&mut self.lt_rows) {
            let o = (row * w / 8) as usize;
            if let Some(d) = mask.get_mut(o..o + bits.len()) {
                d.copy_from_slice(&bits);
            }
        }
        Ok(mask)
    }

    /// A drawn map's land.dat as WA makes it: the MapView filled as MapView::Load fills it for
    /// type 1 (the settings at +0x520.., the theme split, +0x548 0x12, the mask at +0x56C), then
    /// MapView::CopyInfo (the mask to mono.tmp, the landscape generated round it: 0x579CC0)
    fn drawn_land_dat(&mut self, payload: &[u8]) -> Result<Vec<u8>, Gap> {
        let s = payload.get(..0x28).ok_or(Gap::Fn(0x0044_A9A0))?;
        let mask = self.drawn_mask(payload.get(0x28..).ok_or(Gap::Fn(0x0044_A9A0))?)?;
        if self.m.r32(0x006B_1B4C) == 0 {
            self.gen_call(0x005C_747B, Regs { ecx: 0x006B_1B4C, ..Default::default() }, &[])?;
        }
        let mv = self.malloc(0x2_9620)?;
        self.memset(mv, 0, 0x2_9620);
        let rd = |o: usize| u32::from_le_bytes([s[o], s[o + 1], s[o + 2], s[o + 3]]);
        self.m.w32(mv + 0x554, 1);
        for (f, o) in [(0x520, 0), (0x534, 4), (0x524, 8), (0x530, 0xC), (0x2_9618, 0x10), (0x538, 0x14), (0x53C, 0x18), (0x540, 0x1C), (0x52C, 0x24)] {
            let v = rd(o);
            self.m.w32(mv + f, v);
        }
        self.gen_call(0x0049_1530, Regs { eax: rd(0x20), ecx: mv + 0x528, ..Default::default() }, &[mv + 0x544])?;
        self.m.w32(mv + 0x548, 0x12);
        for (k, &b) in mask.iter().enumerate() {
            self.m.w8(mv + 0x56C + k as u32, b);
        }
        self.gen_call(0x0044_9B60, Regs { esi: mv, ..Default::default() }, &[])?;
        self.vfs.get(&super::crt::vfs_key(r"data\land.dat")).map(|d| d.to_vec()).ok_or(Gap::Fn(0x0044_9B60))
    }
}

/// The land.dat GenerateAndSave 0x579580 writes (LandscapeGenerator::save_land_dat 0x575E60):
/// the file magic (0x66AF88; +4 the file size), the level's width and height, the cavern flag,
/// the water level, the spawn minimum, the spawn points (x, y), three images (0x57A520: the
/// terrain with its palette, the collision and background masks), the level directory and the
/// second name (a length byte each)
pub fn land_dat_bytes(m: &mut Mem, ld: &LandDat) -> Vec<u8> {
    let mut b: Vec<u8> = (0..8).map(|k| m.r8(0x0066_AF88 + k)).collect();
    for v in [ld.terrain.w, ld.terrain.h, ld.cave, ld.water, ld.third, ld.points.len() as i32] {
        b.extend(v.to_le_bytes());
    }
    for &(x, y) in &ld.points {
        b.extend(x.to_le_bytes());
        b.extend(y.to_le_bytes());
    }
    let magic: Vec<u8> = (0..8).map(|k| m.r8(0x0066_B1AC + k)).collect();
    img_chunk(&mut b, &magic, &ld.terrain, Some(&ld.palette));
    img_chunk(&mut b, &magic, &ld.collision, None);
    img_chunk(&mut b, &magic, &ld.background, None);
    for s in [&ld.level_dir, &ld.name2] {
        b.push(s.len() as u8);
        b.extend(s.bytes());
    }
    let n = b.len() as u32;
    b[4..8].copy_from_slice(&n.to_le_bytes());
    b
}

/// The level directory a land.dat names (after its three images: a length byte, the path)
pub fn land_dat_level_dir(b: &[u8]) -> Option<String> {
    let u = |o: usize| b.get(o..o + 4).map(|x| u32::from_le_bytes([x[0], x[1], x[2], x[3]]) as usize);
    let mut o = 0x20 + u(0x1C)? * 8;
    for _ in 0..3 {
        o += u(o + 4)?;
    }
    let n = *b.get(o)? as usize;
    b.get(o + 1..o + 1 + n).map(|s| String::from_utf8_lossy(s).to_string())
}

/// One image of land.dat (0x57A520): the magic (+4 the chunk's size), the bits a pixel (with a
/// palette | 0x8000), [the colour count and the colours (R, G, B) of the indices the image
/// uses, in index order; the pixels renumbered 1.. in that order], the width and height (u16),
/// the rows (8 bpp: width bytes; 1 bpp: (width + 7) / 8 bytes)
fn img_chunk(b: &mut Vec<u8>, magic: &[u8], g: &Grid, pal: Option<&[u32; 256]>) {
    let start = b.len();
    b.extend(magic);
    let bpp = g.bpp as u16;
    b.extend((if pal.is_some() { bpp | 0x8000 } else { bpp }).to_le_bytes());
    let row = |y: i32| &g.data[(y * g.stride) as usize..];
    match pal {
        Some(pal) => {
            let mut used = [false; 256];
            for y in 0..g.h {
                for &p in &row(y)[..g.w as usize] {
                    used[p as usize] = true;
                }
            }
            let mut map = [0u8; 256];
            let mut n = 1u16;
            for i in 1..256 {
                if used[i] {
                    map[i] = n as u8;
                    n += 1;
                }
            }
            b.extend((n - 1).to_le_bytes());
            for i in 1..256 {
                if used[i] {
                    let c = pal[i];
                    b.extend([c as u8, (c >> 8) as u8, (c >> 16) as u8]);
                }
            }
            b.extend((g.w as u16).to_le_bytes());
            b.extend((g.h as u16).to_le_bytes());
            for y in 0..g.h {
                b.extend(row(y)[..g.w as usize].iter().map(|&p| map[p as usize]));
            }
        }
        None => {
            b.extend((g.w as u16).to_le_bytes());
            b.extend((g.h as u16).to_le_bytes());
            let rb = ((g.w * g.bpp as i32 + 7) / 8) as usize;
            for y in 0..g.h {
                b.extend(&row(y)[..rb]);
            }
        }
    }
    let n = (b.len() - start) as u32;
    b[start + 4..start + 8].copy_from_slice(&n.to_le_bytes());
}
