//! WA's landscape generator (LandscapeGenerator 0x575BC0..0x57A980, OpenWA names): a generated
//! map's terrain from its seeds, theme and settings, as `MapView::CopyInfo` 0x449B60 runs it for a
//! map of type 2 (GenerateAndSave 0x579580 -> GenerateLandscape 0x578CE0 -> Generate 0x5775B0).
//!
//! WA keeps the generator's state in a global arena at 0x7749B0 (`Ctx` below, field offsets in
//! the comments) and its own LCG at 0x7749BC (x * 0x19660D + 0x3C6EF35F). Bitmaps are BitGrids
//! (vtable 0x664144: 8 bits a pixel, get / set a byte; 0x664118: 1 bit a pixel, LSB first), all
//! clipped to their bounds.

use super::fixed::{fixed_div_pub, wa_length16};

/// A BitGrid (0x4F6370: [vtable, 0, data, bpp, stride, w, h, clip l, t, r, b])
#[derive(Clone)]
pub struct Grid {
    pub bpp: u32,
    pub w: i32,
    pub h: i32,
    pub stride: i32,
    pub clip: [i32; 4],
    pub data: Vec<u8>,
}

impl Grid {
    /// BitGrid::Init 0x4F6370 (ECX = bpp, w; EDI = h): stride = (w * bpp + 7) / 8 rounded to 4
    pub fn new(bpp: u32, w: i32, h: i32) -> Grid {
        let bits = w * bpp as i32 + 7;
        let stride = ((bits + (if bits < 0 { 7 } else { 0 })) >> 3) + 3 & !3;
        Grid { bpp, w, h, stride, clip: [0, 0, w, h], data: vec![0; (stride * h) as usize + 0x20] }
    }

    fn inside(&self, x: i32, y: i32) -> bool {
        x >= self.clip[0] && x < self.clip[2] && y >= self.clip[1] && y < self.clip[3]
    }

    /// vtable +0x10 (0x4F9140 / 0x4F9020): the pixel, 0 outside the clip
    pub fn get(&self, x: i32, y: i32) -> u32 {
        if !self.inside(x, y) {
            return 0;
        }
        let row = (self.stride * y) as usize;
        if self.bpp == 8 {
            self.data[row + x as usize] as u32
        } else {
            (self.data[row + (x >> 3) as usize] >> (x & 7)) as u32 & 1
        }
    }

    /// vtable +0x14 (0x4F9180 / 0x4F9050): set the pixel inside the clip
    pub fn set(&mut self, x: i32, y: i32, v: u32) {
        if !self.inside(x, y) {
            return;
        }
        let row = (self.stride * y) as usize;
        if self.bpp == 8 {
            self.data[row + x as usize] = v as u8;
        } else {
            let b = &mut self.data[row + (x >> 3) as usize];
            let m = 1u8 << (x & 7);
            *b = (*b & !m) | (((v != 0) as u8) << (x & 7));
        }
    }

    /// every row's stride bytes zero (ASM dword fill per row)
    pub fn clear(&mut self) {
        let n = (self.stride * self.h) as usize;
        self.data[..n].fill(0);
    }
}

/// WA's LCG step
pub fn lcg(s: u32) -> u32 {
    s.wrapping_mul(0x19660D).wrapping_add(0x3C6E_F35F)
}

/// (a * b) >> 16 in 64 bits, low 32 bits (imul; shrd 16)
fn fm(a: i32, b: i32) -> i32 {
    ((a as i64 * b as i64) >> 16) as i32
}

/// The generator arena (0x7749B0)
pub struct Ctx {
    /// +0x00 cavern (0x7749B0)
    pub cave: i32,
    /// +0x04 (0x7749B4)
    pub b4: i32,
    /// +0x0C the LCG (0x7749BC)
    pub seed: u32,
    /// +0x10 / +0x14 the terrain's size
    pub w: i32,
    pub h: i32,
    /// +0x18 the 8bpp terrain (0x7749C8)
    pub terrain: Grid,
    /// +0x40 the mode (0x7749F0)
    pub mode: i32,
    /// +0x24C the outline points (0x774BFC), count +0x08 (0x7749B8)
    pub pts: Vec<(i32, i32)>,
    /// +0x424C..+0x4258 the roughness factors (0x778BFC..0x778C08)
    pub c: [i32; 4],
}

impl Ctx {
    /// RasterizeLine 0x5763E0 (ECX = x0, EAX = x1; ctx, y0, y1, plot, value): 16.16 points to
    /// 8.8, x-major (0x576160) or y-major (0x5762A0) by the larger extent. Plot: set the pixels to
    /// `value`; test: the sum of the pixels crossed (each new row / column read again)
    pub fn line(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, plot: bool, value: u32) -> u32 {
        let (x0, y0, x1, y1) = (x0 >> 8, y0 >> 8, x1 >> 8, y1 >> 8);
        if (x1 - x0).wrapping_abs() >= (y1 - y0).wrapping_abs() {
            self.line_major(x0, y0, x1, y1, plot, value, false)
        } else {
            self.line_major(y0, x0, y1, x1, plot, value, true)
        }
    }

    /// 0x576160 / 0x5762A0 (8.8 points; `swap`: the major axis is y): walk the major axis's
    /// pixel centres from (a0 + 0x7F) >> 8 to (a1 + 0x7F) >> 8 (exclusive), the minor coordinate
    /// in 16.16 from the line through the centres, rounded
    #[allow(clippy::too_many_arguments)]
    fn line_major(&mut self, a0: i32, b0: i32, a1: i32, b1: i32, plot: bool, value: u32, swap: bool) -> u32 {
        let pa0 = a0.wrapping_add(0x7F) >> 8;
        let pa1 = a1.wrapping_add(0x7F) >> 8;
        if pa0 == pa1 {
            return 0;
        }
        let m = (b1 << 8).wrapping_sub(b0 << 8).wrapping_div(a1.wrapping_sub(a0));
        let e0 = (pa0 << 8).wrapping_sub(a0).wrapping_add(0x80).wrapping_mul(m);
        let e1 = (pa1 << 8).wrapping_sub(a1).wrapping_add(0x80).wrapping_mul(m);
        let mut acc = (b0 << 8).wrapping_add(e0);
        let span = e1.wrapping_sub(acc).wrapping_add(b1 << 8);
        let d = pa1 - pa0;
        let n = d.wrapping_abs();
        let dir = if d >= 0 { 1 } else { -1 };
        acc = acc.wrapping_add(0x8000);
        let step = span.wrapping_div(n);
        let mut a = pa0;
        let px = |a: i32, b: i32| if swap { (b, a) } else { (a, b) };
        if plot {
            for _ in 0..n {
                let (x, y) = px(a, acc >> 16);
                self.terrain.set(x, y, value);
                acc = acc.wrapping_add(step);
                a += dir;
            }
            return 0;
        }
        let mut sum = 0u32;
        for _ in 0..n {
            let b = acc >> 16;
            let (x, y) = px(a, b);
            sum = sum.wrapping_add(self.terrain.get(x, y));
            acc = acc.wrapping_add(step);
            let b2 = acc >> 16;
            if b2 != b {
                let (x, y) = px(a, b2);
                sum = sum.wrapping_add(self.terrain.get(x, y));
            }
            a += dir;
        }
        sum
    }

    /// SubdivideEdge 0x576E90 (ECX = ctx; x0, y0, x1, y1, min length, seed): below `min` pixels
    /// long the start point joins the outline; else the edge is erased and its midpoint moved
    /// across it by the seed's low word times the roughness (c0..c1 by length / width, then c2 /
    /// c3), kept if 16 px inside the terrain and both new edges cross nothing; both halves drawn,
    /// the first subdivided again (seed * 0x19660D + 0x3C6EF35F), the second in turn (seed *
    /// 0x11C4ED + 0xB3A4875F)
    pub fn subdivide(&mut self, mut x0: i32, mut y0: i32, x1: i32, y1: i32, min: i32, mut seed: u32) {
        loop {
            let (dx, dy) = (x1.wrapping_sub(x0), y1.wrapping_sub(y0));
            let len = wa_length16(dx, dy) as i32;
            let (mut ux, mut uy) = (dx, dy);
            if len != 0 {
                ux = fixed_div_pub(dx, len);
                uy = fixed_div_pub(dy, len);
            }
            if len >> 16 < min {
                self.pts.push((x0, y0));
                return;
            }
            self.line(x0, y0, x1, y1, true, 0);
            let mx = x0.wrapping_add(x1) / 2;
            let my = y1.wrapping_add(y0) / 2;
            let (mut px, mut py) = (mx, my);
            let (wl, hl) = (self.w - 0x10, self.h - 0x10);
            let ok = |x: i32, y: i32| x >> 16 >= 0x10 && y >> 16 >= 0x10 && x >> 16 < wl && y >> 16 < hl;
            if ok(mx, my) {
                let q = len / self.w;
                let t = if q < 0 { 0 } else if q > 0x10000 { 0x10000 } else { q };
                let a = fm(self.c[1].wrapping_sub(self.c[0]), t).wrapping_add(self.c[0]);
                let b = fm(a, len);
                let r = fm((seed & 0xFFFF) as i32 - 0x8000, b);
                let nx = mx.wrapping_sub(fm(fm(uy, r), self.c[2]));
                let ny = fm(fm(ux, r), self.c[3]).wrapping_add(my);
                if ok(nx, ny) && self.line(x0, y0, nx, ny, false, 0) == 0 && self.line(nx, ny, x1, y1, false, 0) == 0 {
                    px = nx;
                    py = ny;
                }
            }
            self.line(x0, y0, px, py, true, 1);
            self.line(px, py, x1, y1, true, 1);
            self.subdivide(x0, y0, px, py, min, lcg(seed));
            seed = seed.wrapping_mul(0x11C4ED).wrapping_add(0xB3A4_875F);
            x0 = px;
            y0 = py;
        }
    }

    /// TraceControlPolygon 0x5770F0 (EAX = points; n, cavern): draw the polygon's edges (a
    /// cavern's closed), subdivide each with the next LCG value (min 64 px), pad the outline for
    /// the spline (a cavern repeats its first four points, an island starts with its first three
    /// times and ends with its last four), clear the terrain, then the spline (0x5765B0)
    pub fn trace(&mut self, poly: &[(i32, i32)], cave: bool) {
        let n = poly.len();
        self.pts.clear();
        if cave {
            for i in 0..n {
                let p = poly[(i + n - 1) % n];
                let c = poly[i];
                self.line(p.0, p.1, c.0, c.1, true, 1);
            }
            for i in 0..n {
                self.seed = lcg(self.seed);
                let p = poly[(i + n - 1) % n];
                let c = poly[i];
                self.subdivide(p.0, p.1, c.0, c.1, 0x40, self.seed);
            }
            for k in 0..4 {
                let v = self.pts[k];
                self.pts.push(v);
            }
        } else {
            self.pts.extend([poly[0]; 3]);
            for i in 1..n {
                let (p, c) = (poly[i - 1], poly[i]);
                self.line(p.0, p.1, c.0, c.1, true, 1);
            }
            for i in 1..n {
                self.seed = lcg(self.seed);
                let (p, c) = (poly[i - 1], poly[i]);
                self.subdivide(p.0, p.1, c.0, c.1, 0x40, self.seed);
            }
            self.pts.extend([poly[n - 1]; 4]);
        }
        self.terrain.clear();
        self.spline(cave);
    }

    /// RasterizeSplineOutline 0x5765B0 (cavern): for each window of four outline points, the
    /// cubic B-spline at t = 0, 0x3333 .. 0xFFFF; each segment XOR-stamped (PlotFillEdge 0x576460),
    /// a cavern's closed back to the first point; then the fill (0x576550). (The SVG dump of
    /// data\landgen.svg is debug output.)
    fn spline(&mut self, cave: bool) {
        let cnt = self.pts.len() as i32;
        let mut first = (0, 0);
        let mut last = (0, 0);
        let mut started = false;
        let mut k = 3;
        while k - 3 < cnt - 4 {
            let p = |j: i32| self.pts[(j % cnt) as usize];
            let q = [p(k - 3), p(k - 2), p(k - 1), p(k)];
            let mut t = 0;
            while t < 0x10000 {
                let s = bspline(t, &q);
                if !started {
                    started = true;
                    first = s;
                    last = s;
                } else {
                    self.fill_edge(last.0, last.1, s.0, s.1);
                    last = s;
                }
                t += 0x3333;
            }
            k += 1;
        }
        if cave {
            self.fill_edge(last.0, last.1, first.0, first.1);
        }
        self.flood();
    }

    /// PlotFillEdge 0x576460 (x0, x1; EAX = y0, ECX = y1; 16.16): left to right, one pixel a
    /// column at the edge's height (below 0: row 0) toggled
    fn fill_edge(&mut self, x0: i32, y0: i32, x1: i32, y1: i32) {
        let (mut xa, mut ya, mut xb, mut yb) = (x0 >> 8, y0 >> 8, x1 >> 8, y1 >> 8);
        if xa > xb {
            std::mem::swap(&mut xa, &mut xb);
            std::mem::swap(&mut ya, &mut yb);
        }
        let pa = xa.wrapping_add(0x7F) >> 8;
        let pb = xb.wrapping_add(0x7F) >> 8;
        if pa == pb {
            return;
        }
        let m = (yb << 8).wrapping_sub(ya << 8).wrapping_div(xb.wrapping_sub(xa));
        let mut acc = (ya << 8).wrapping_add((pa << 8).wrapping_sub(xa).wrapping_add(0x80).wrapping_mul(m));
        let e1 = (pb << 8).wrapping_sub(xb).wrapping_add(0x80).wrapping_mul(m);
        acc = acc.wrapping_add(0x8000);
        let n = pb - pa;
        let step = e1.wrapping_sub(acc).wrapping_add(yb << 8).wrapping_div(n);
        let mut x = pa;
        for _ in 0..n {
            let y = (acc >> 16).max(0);
            let v = self.terrain.get(x, y) ^ 1;
            self.terrain.set(x, y, v);
            acc = acc.wrapping_add(step);
            x += 1;
        }
    }

    /// FloodFillOutline 0x576550: each byte column (every 16th in mode 3) XOR-accumulated down
    /// the rows (0x5B3670, 8 rows a step, h / 8 steps) from the cavern flag
    fn flood(&mut self) {
        let step = if self.mode == 3 { 16 } else { 1 };
        let stride = self.terrain.stride as usize;
        let rows = (if self.h < 0 { self.h + 7 } else { self.h } >> 3) as usize * 8;
        let mut col = 0usize;
        while (col as i32) < self.w {
            let mut acc = self.cave as u8;
            for r in 0..rows {
                let i = col + r * stride;
                acc ^= self.terrain.data[i];
                self.terrain.data[i] = acc;
            }
            col += step;
        }
    }
}

/// SampleCubicBSpline 0x576090 (EAX = t; four points): the uniform cubic B-spline, 16.16, each
/// term (p * basis) >> 16, the sum / 6
pub fn bspline(t: i32, q: &[(i32, i32); 4]) -> (i32, i32) {
    let t2 = fm(t, t);
    let t3 = fm(t2, t);
    let b1 = 3i32.wrapping_mul(t3.wrapping_sub(2 * t2)).wrapping_add(0x40000);
    let b2 = 3i32.wrapping_mul(t2.wrapping_sub(t3).wrapping_add(t)).wrapping_add(0x10000);
    let b0 = 3i32.wrapping_mul(t2.wrapping_sub(t)).wrapping_sub(t3).wrapping_add(0x10000);
    let f = |a: i32, b: i32, c: i32, d: i32| {
        let v = fm(b, b1).wrapping_add(fm(a, b0)).wrapping_add(fm(d, t3)).wrapping_add(fm(c, b2));
        v / 6
    };
    (f(q[0].0, q[1].0, q[2].0, q[3].0), f(q[0].1, q[1].1, q[2].1, q[3].1))
}

/// BuildOutline 0x5774E0 (EAX = variant): the control polygon (WA.exe .data, 16.16) by cavern
/// and variant 0..3 (none for other variants)
pub fn polygon(m: &mut super::mem::Mem, cave: bool, variant: i32) -> Vec<(i32, i32)> {
    let t: [(u32, usize); 4] = if cave {
        [(0x006A_6998, 4), (0x006A_69B8, 8), (0x006A_69F8, 4), (0x006A_6A18, 4)]
    } else {
        [(0x006A_68EC, 4), (0x006A_6910, 8), (0x006A_6950, 4), (0x006A_6970, 5)]
    };
    let Some(&(a, n)) = t.get(variant as usize) else { return Vec::new() };
    (0..n as u32).map(|k| (m.i32(a + k * 8), m.i32(a + k * 8 + 4))).collect()
}

impl Ctx {
    /// Generate 0x5775B0's start for a generated map (mode 0): the roughness from the seed
    /// (c0 = (seed % 101 << 16) / 50 + 0.5, c1 = ((seed / 101) % 101 << 16) / 50 + 0.5, then two
    /// LCG steps: c2 = 1 + low word, c3 = 1 + (bits 1..15 of the second)), the terrain cleared,
    /// the outline
    pub fn new_generated(w: i32, h: i32, seed: u32, cave: bool, mode: i32) -> Ctx {
        let s = seed as i32;
        let (q, r) = (s / 0x65, s % 0x65);
        let c0 = (r << 16) / 50 + 0x8000;
        let c1 = ((q % 0x65) << 16) / 50 + 0x8000;
        let a = lcg(seed);
        let b = lcg(a);
        Ctx {
            cave: cave as i32,
            b4: 0,
            seed: b,
            w,
            h,
            terrain: Grid::new(8, w, h),
            mode,
            pts: Vec::new(),
            c: [c0, c1, (a & 0xFFFF) as i32 + 0x10000, ((b >> 1) & 0x7FFF) as i32 + 0x10000],
        }
    }
}

/// PaletteContext (0x5411A0 / MapColor 0x5412B0): image colours to the landscape's palette
/// slots, first..=last handed out lowest first, one slot a colour (0 never)
pub struct Palette {
    pub colors: [u32; 256],
    used: Vec<u8>,
    free: Vec<u8>,
}

impl Palette {
    pub fn new(first: u8, last: u8) -> Palette {
        let n = last as usize - first as usize + 1;
        let free = (0..n).map(|i| last.wrapping_sub(i as u8)).collect();
        Palette { colors: [0; 256], used: Vec::new(), free }
    }

    /// MapColor: the slot holding this RGB, else the next free slot (none left: 0xFF)
    pub fn map(&mut self, rgb: u32) -> u8 {
        for &s in &self.used {
            if s != 0 && (self.colors[s as usize] ^ rgb) & 0xFF_FFFF == 0 {
                return s;
            }
        }
        match self.free.pop() {
            Some(s) => {
                self.used.push(s);
                self.colors[s as usize] = rgb;
                s
            }
            None => 0xFF,
        }
    }
}

/// IMG__LoadFromDir 0x4F6300: an .img from the theme archive, its colours through the
/// landscape palette (pixel 0 stays 0), as an 8bpp (or 1bpp) grid
pub fn load_img(dir: &super::assets::Dir, name: &str, pal: &mut Palette) -> Option<Grid> {
    let b = dir.get(name)?;
    let img = super::assets::decode_img(b)?;
    let rgb = super::assets::img_palette(b)?;
    let mut map = [0u8; 256];
    for (i, &c) in rgb.iter().enumerate() {
        map[i + 1] = pal.map(c);
    }
    let mut g = Grid { bpp: img.bpp, w: img.w, h: img.h, stride: img.stride, clip: [0, 0, img.w, img.h], data: img.px };
    if g.bpp == 8 {
        for v in g.data.iter_mut() {
            *v = map[*v as usize];
        }
    }
    g.data.resize(g.data.len() + 0x20, 0);
    Some(g)
}

impl Ctx {
    /// ApplyTexture 0x576DF0: every solid terrain byte takes the texture (text.img, 256 wide,
    /// row y & 255; 0x5B36B8 per 256-pixel strip, whole 8-byte groups)
    pub fn apply_texture(&mut self, text: &Grid) {
        let stride = self.terrain.stride as usize;
        for y in 0..self.h {
            let src = ((y & 0xFF) << 8) as usize;
            let row = y as usize * stride;
            let mut x = 0;
            while x < self.w {
                let end = (x + 0x100).min(self.w);
                let n = (end - x) / 8 * 8;
                for k in 0..n as usize {
                    let d = row + x as usize + k;
                    if self.terrain.data[d] != 0 {
                        self.terrain.data[d] = text.data.get(src + k).copied().unwrap_or(0);
                    }
                }
                x = end;
            }
        }
    }

    /// ApplyGrassFringe 0x576A30 (mode): grass.img columns 0..63 (the top fringe) and 64..127
    /// (roots) measured (first and last solid row); with mode >= -1 the tops relative to their
    /// highest start, the roots to their lowest end. Each terrain column from the bottom, each
    /// solid run: down from its top, for up to half the run, rows before a grass column start
    /// cleared, then the grass pixels; up from its bottom (unless it is the last row) the roots
    pub fn apply_grass(&mut self, grass: &Grid, mode: i32) {
        let gh = grass.h;
        let mut tb = [(0i32, 0i32); 128];
        let (mut min_top, mut max_bot) = (gh, -1);
        for i in 0..128 {
            let mut top = 0;
            while top < gh && grass.get(i, top) == 0 {
                top += 1;
            }
            let mut bot = gh - 1;
            while bot >= 0 && grass.get(i, bot) == 0 {
                bot -= 1;
            }
            tb[i as usize] = (top, bot);
            if i < 64 {
                if top < min_top {
                    min_top = top;
                }
            } else if bot > max_bot {
                max_bot = bot;
            }
        }
        if mode >= -1 {
            for i in 0..64 {
                tb[i].0 -= min_top;
                tb[i].1 -= min_top;
                tb[i + 64].0 += gh - max_bot - 1;
                tb[i + 64].1 += gh - max_bot - 1;
            }
        } else {
            min_top = 0;
            max_bot = gh - 1;
            for e in tb.iter_mut().skip(64) {
                e.0 -= 1;
                e.1 -= 1;
            }
        }
        for x in 0..self.w {
            let mut y = self.h - 1;
            while y > 0 {
                if self.terrain.get(x, y) == 0 {
                    while y > 0 {
                        y -= 1;
                        if self.terrain.get(x, y) != 0 {
                            break;
                        }
                    }
                }
                let bottom = y;
                let mut top_done = false;
                if self.terrain.get(x, y) != 0 {
                    loop {
                        if y <= 0 {
                            top_done = true;
                            break;
                        }
                        y -= 1;
                        if self.terrain.get(x, y) == 0 {
                            break;
                        }
                    }
                }
                if !top_done && y > 0 && gh > 0 {
                    let half = (bottom - y + 1) / 2;
                    let mut i = 0;
                    while i < half {
                        let c = (x & 0x3F) as usize;
                        if i < tb[c].0 {
                            self.terrain.set(x, i + y + 1, 0);
                        } else if i < tb[c].1 {
                            let v = grass.get(c as i32, min_top + i);
                            self.terrain.set(x, i + y + 1, v);
                        }
                        i += 1;
                        if i >= gh {
                            break;
                        }
                    }
                }
                if bottom < self.h - 1 && gh > 0 {
                    let half = (bottom - y) / 2;
                    let (mut i, mut j, mut e) = (0, gh - 1, bottom);
                    while i < half {
                        let c = (x & 0x3F) as usize;
                        if j > tb[c + 64].1 {
                            self.terrain.set(x, e, 0);
                        } else if j > tb[c + 64].0 {
                            let v = grass.get(c as i32 + 64, max_bot - i);
                            self.terrain.set(x, e, v);
                        }
                        i += 1;
                        j -= 1;
                        e -= 1;
                        if i >= gh {
                            break;
                        }
                    }
                }
            }
        }
    }
}

/// PackCollisionMask 0x577480 (EAX = 1bpp grid): the terrain nonzero bytes as bits (0x5B36DA,
/// LSB first, w / 8 bytes a row); nothing in mode 3
pub fn pack_mask(c: &Ctx, dst: &mut Grid) {
    if c.mode == 3 {
        return;
    }
    let n = (if c.w < 0 { c.w + 7 } else { c.w }) >> 3;
    for y in 0..c.h as usize {
        let s = y * c.terrain.stride as usize;
        let d = y * dst.stride as usize;
        for k in 0..n as usize {
            let mut b = 0u8;
            for j in 0..8 {
                b >>= 1;
                if c.terrain.data[s + k * 8 + j] != 0 {
                    b |= 0x80;
                }
            }
            dst.data[d + k] = b;
        }
    }
}

/// A landscape object (LandscapeObject 0x57A000): `<name>.inf` (weight, terrain mode, grid C,
/// grid A, mark, side) and `<name>.img`, mirrored for the second copy (side 0 / 1 swapped); its
/// cell map (+0x20, init_map 0x57A1D0: '0' empty, '1' partly, '2' full 8x8 cells) and footprint
/// (+0x24, init_block 0x57A300: '0' must be empty, '2' must be solid, else free)
pub struct Object {
    pub inf: [i32; 6],
    pub sprite: Grid,
    pub cw: i32,
    pub ch: i32,
    pub map: Vec<u8>,
    pub fp: Vec<u8>,
}

/// File__read_int 0x592730 (after 0x5926D0 skips blanks): decimal digits
fn read_int(b: &[u8], p: &mut usize) -> i32 {
    while *p < b.len() && matches!(b[*p], b' ' | b'\t' | b'\r' | b'\n') {
        *p += 1;
    }
    let mut v = 0i32;
    while *p < b.len() && b[*p].is_ascii_digit() {
        v = v.wrapping_mul(10).wrapping_add((b[*p] - b'0') as i32);
        *p += 1;
    }
    v
}

/// 0x5927A0: a word (to a blank, at most 31 characters)
pub fn read_word(b: &[u8], p: &mut usize) -> Option<String> {
    while *p < b.len() && matches!(b[*p], b' ' | b'\t' | b'\r' | b'\n') {
        *p += 1;
    }
    let s = *p;
    while *p < b.len() && !matches!(b[*p], b' ' | b'\t' | b'\r' | b'\n') && *p - s < 0x1F {
        *p += 1;
    }
    (*p > s).then(|| String::from_utf8_lossy(&b[s..*p]).into_owned())
}

impl Object {
    pub fn load(dir: &super::assets::Dir, name: &str, pal: &mut Palette, mirror: bool) -> Option<Object> {
        let mut inf = [0i32; 6];
        if let Some(b) = dir.get(&format!("{name}.inf")) {
            let mut p = 0;
            for v in inf.iter_mut() {
                *v = read_int(b, &mut p);
            }
        }
        let mut sprite = load_img(dir, &format!("{name}.img"), pal)?;
        if mirror {
            let src = sprite.clone();
            for y in 0..src.h {
                for x in 0..src.w {
                    sprite.set(x, y, src.get(src.w - 1 - x, y));
                }
            }
            if inf[5] < 2 {
                inf[5] ^= 1;
            }
        }
        let cw = (sprite.w + 7) >> 3;
        let ch = (sprite.h + 7) >> 3;
        let mut map = vec![0u8; (cw * ch) as usize];
        for cy in 0..ch {
            for cx in 0..cw {
                let mut n = 0;
                for y in 0..8 {
                    for x in 0..8 {
                        if sprite.get(cx * 8 + x, cy * 8 + y) != 0 {
                            n += 1;
                        }
                    }
                }
                map[(cy * cw + cx) as usize] = if n == 64 { b'2' } else if n == 0 { b'0' } else { b'1' };
            }
        }
        let mut fp: Vec<u8> = map.iter().map(|&c| if c == b'0' { b'1' } else { b'0' }).collect();
        let side = inf[5];
        let (span, depth) = if side == 2 || side == 3 { (cw, ch) } else { (ch, cw) };
        let at = |side: i32, d: i32, i: i32| -> Option<(i32, i32)> {
            match side {
                0 => Some((cw - d - 1, i)),
                1 => Some((d, i)),
                2 => Some((i, ch - d - 1)),
                3 => Some((i, d)),
                _ => None,
            }
        };
        let s = span + depth;
        let mut n1 = if s < 0 { s + 15 } else { s } >> 4;
        if n1 == 0 {
            n1 = 1;
        }
        let mut d = depth - 1;
        for _ in 0..n1 {
            if d < 1 {
                break;
            }
            for i in 0..span {
                if let Some((x, y)) = at(side, d, i) {
                    let k = (y * cw + x) as usize;
                    if map[k] == b'0' {
                        fp[k] = b'1';
                    } else if map[k].wrapping_sub(b'1') < 2 {
                        fp[k] = b'2';
                    }
                }
            }
            d -= 1;
        }
        let mut n2 = if s < 0 { s + 7 } else { s } >> 3;
        if n2 == 0 {
            n2 = 1;
        }
        for _ in 0..n2 {
            if d < 1 {
                break;
            }
            for i in 0..span {
                if let Some((x, y)) = at(side, d, i) {
                    fp[(y * cw + x) as usize] = b'1';
                }
            }
            d -= 1;
        }
        Some(Object { inf, sprite, cw, ch, map, fp })
    }
}

/// BitGrid::BlitSpriteRect 0x4F6910 (no orientation): `src` at (x, y) clipped to `dst`, by mode:
/// 0 copy, 1 the source's nonzero pixels, 2 those where the destination is solid, 3 those where
/// it is empty (1bpp destinations take nonzero as 1)
pub fn blit(dst: &mut Grid, x: i32, y: i32, src: &Grid, mode: u32) {
    let (w, h) = (src.w, src.h);
    let x0 = x.max(dst.clip[0]);
    let x1 = (x + w).min(dst.clip[2]);
    let y0 = y.max(dst.clip[1]);
    let y1 = (y + h).min(dst.clip[3]);
    if x >= dst.clip[2] || x + w <= dst.clip[0] || y >= dst.clip[3] || y + h <= dst.clip[1] || x0 == x1 || y0 == y1 {
        return;
    }
    for py in y0..y1 {
        for px in x0..x1 {
            let s = src.get(px - x, py - y);
            let put = match mode {
                0 => true,
                1 => s != 0,
                2 => s != 0 && dst.get(px, py) != 0,
                3 => s != 0 && dst.get(px, py) == 0,
                _ => false,
            };
            if put {
                dst.set(px, py, s);
            }
        }
    }
}

/// BitmapImage::circle 0x4F65F0 (ESI = grid, EDI = value; cx, cy, r): rows cy -+ i (i < r),
/// isqrt(r^2 + r - i^2 - i) pixels each side from cx (x87 doubles: exact on integers)
pub fn circle(g: &mut Grid, cx: i32, cy: i32, r: i32, value: u32) {
    for i in 0..r {
        let a = (r as i64) * (r as i64) + r as i64 - (i as i64) * (i as i64) - i as i64;
        let v = (a as f64).sqrt() as i64;
        for k in 0..v as i32 {
            g.set(cx - k, cy - i, value);
            g.set(cx + k, cy - i, value);
            g.set(cx - k, cy + i, value);
            g.set(cx + k, cy + i, value);
        }
    }
}

/// The theme assets GenerateLandscape 0x578CE0 loads from `<theme>\Level.dir`
pub struct Theme {
    pub text: Grid,
    pub soil: Option<Grid>,
    pub grass: Grid,
    pub bridges: Option<[Grid; 3]>,
    pub objects: Vec<Object>,
}

impl Theme {
    /// text, soil, grass, the bridge pieces (bridge-l, bridge, bridge-r), then each name of
    /// index.txt (to "!", at most 32) as an object and its mirror, in this order (the palette)
    pub fn load(dir: &super::assets::Dir, pal: &mut Palette) -> Option<Theme> {
        let text = load_img(dir, "text.img", pal)?;
        let soil = load_img(dir, "soil.img", pal);
        let grass = load_img(dir, "grass.img", pal)?;
        let bridges = match (load_img(dir, "bridge-l.img", pal), load_img(dir, "bridge.img", pal), load_img(dir, "bridge-r.img", pal)) {
            (Some(l), Some(m), Some(r)) => Some([l, m, r]),
            _ => None,
        };
        let mut names = Vec::new();
        if let Some(b) = dir.get("index.txt") {
            let mut p = 0;
            while names.len() < 0x20 {
                match read_word(b, &mut p) {
                    Some(w) if w != "!" => names.push(w),
                    _ => break,
                }
            }
        }
        let mut objects = Vec::new();
        for n in &names {
            for mirror in [false, true] {
                if let Some(o) = Object::load(dir, n, pal, mirror) {
                    objects.push(o);
                }
            }
        }
        Some(Theme { text, soil, grass, bridges, objects })
    }
}

/// The generated layers: the 8bpp terrain, masks A (+0x1C, the collision) and C (+0x20), the
/// LandMap (+0x24, 8x8 cells: 0 empty, 1 partly, 2 full, 3 taken), the spawn points
pub struct Layers {
    pub a: Grid,
    pub c: Grid,
    pub lm: Grid,
    pub points: Vec<(i32, i32)>,
}

impl Ctx {
    /// BuildLandMapRegion 0x577A00 (EAX = y0; x0, x1, y1): cells by their solid terrain pixels
    pub fn update_landmap(&mut self, l: &mut Layers, x0: i32, x1: i32, y0: i32, y1: i32) {
        let stride = self.terrain.stride as usize;
        for cy in y0..y1 {
            for cx in x0..x1 {
                let mut n = 0;
                for r in 0..8 {
                    let o = (cy as usize * 8 + r) * stride + cx as usize * 8;
                    for k in 0..8 {
                        if self.terrain.data.get(o + k).copied().unwrap_or(0) != 0 {
                            n += 1;
                        }
                    }
                }
                l.lm.set(cx, cy, if n == 0 { 0 } else if n == 0x40 { 2 } else { 1 });
            }
        }
    }

    fn w8(&self) -> i32 {
        (if self.w < 0 { self.w + 7 } else { self.w }) >> 3
    }

    fn h8(&self) -> i32 {
        (if self.h < 0 { self.h + 7 } else { self.h }) >> 3
    }

    /// PlaceBridges 0x578C00 (count): the LandMap rebuilt; each bridge: up to 16 random cells
    /// (x below (w - 192) / 8, y below (h - 64) / 8), PlaceBridge leftwards then rightwards
    pub fn place_bridges(&mut self, l: &mut Layers, t: &Theme, count: i32) {
        let (w8, h8) = (self.w8(), self.h8());
        self.update_landmap(l, 0, w8, 0, h8);
        let wx = {
            let v = self.w - 0xC0;
            (if v < 0 { v + 7 } else { v }) >> 3
        } as u32;
        let hy = {
            let v = self.h - 0x40;
            (if v < 0 { v + 7 } else { v }) >> 3
        } as u32;
        for _ in 0..count.max(0) {
            for _ in 0..0x10 {
                let s1 = lcg(self.seed);
                let s2 = lcg(s1);
                self.seed = s2;
                let x = ((s1 & 0xFFFF) % wx) as i32;
                let y = ((s2 & 0xFFFF) % hy) as i32;
                if self.place_bridge(l, t, x, y, -1) || self.place_bridge(l, t, x, y, 1) {
                    break;
                }
            }
        }
    }

    /// PlaceBridge 0x578B90 (EAX = x; y, step): from x in steps, the first column where a bridge
    /// fits (0x578A80) with room below (0x5789E0) gets it (0x578810)
    fn place_bridge(&mut self, l: &mut Layers, t: &Theme, mut x: i32, y: i32, step: i32) -> bool {
        while x >= 0 && x < self.w8() {
            if let Some(span) = self.bridge_fit(l, x, y) {
                if self.bridge_clear(l, x, y, span) {
                    self.plot_bridge(l, t, x, y, span);
                    return true;
                }
            }
            x += step;
        }
        false
    }

    /// TestBridgeFit 0x578A80 (EDI = x, ESI = out span; y): solid cells at (x, y + 3..5), then
    /// deck pieces (8 cells) while their deck is clear (0x578980) until solid ground at
    /// (x + span * 8 + 15, y + 3..5): a fit of at least 4 pieces
    fn bridge_fit(&self, l: &Layers, x: i32, y: i32) -> Option<i32> {
        if (3..6).any(|d| l.lm.get(x, y + d) != 2) {
            return None;
        }
        let mut span = 0;
        if x >= self.w8() {
            return None;
        }
        loop {
            span += 1;
            if !deck_clear(l, x + span * 8, y) {
                return None;
            }
            if (3..6).all(|d| l.lm.get(x + span * 8 + 0xF, y + d) == 2) {
                return (span >= 4).then_some(span);
            }
            if x + span * 8 >= self.w8() {
                return None;
            }
        }
    }

    /// TestBridgeClearance 0x5789E0 (x, y, span): below the deck from x + 8, a triangle of empty
    /// cells (column i: min(i, n - i) deep, n = span * 8)
    fn bridge_clear(&self, l: &Layers, x: i32, y: i32, span: i32) -> bool {
        let n = span * 8;
        let half = n / 2;
        for i in 0..n {
            let d = if i < half { i } else { n - i };
            for j in 0..d {
                if l.lm.get(x + 8 + i, y + j) != 0 {
                    return false;
                }
            }
        }
        true
    }

    /// PlotBridgeSpan 0x578810 (x, y, span; cells): bridge-l at (8x, 8y), span middle pieces
    /// (64 px) from 8x + 64, bridge-r after them; each into the terrain (mode 3) and mask A
    /// (mode 1); the cells of 6 rows from y over span * 8 + 16 columns taken (3)
    fn plot_bridge(&mut self, l: &mut Layers, t: &Theme, x: i32, y: i32, span: i32) {
        let Some(b) = &t.bridges else { return };
        let py = y * 8;
        let put = |c: &mut Ctx, l: &mut Layers, px: i32, g: &Grid| {
            blit(&mut c.terrain, px, py, g, 3);
            blit(&mut l.a, px, py, g, 1);
        };
        put(self, l, x * 8, &b[0]);
        let mut n = 1;
        if span >= 1 {
            let mut px = x * 8 + 0x40;
            for _ in 0..span {
                put(self, l, px, &b[1]);
                px += 0x40;
            }
            n = span + 1;
        }
        put(self, l, (x + n * 8) * 8, &b[2]);
        for r in 0..6 {
            for i in 0..span * 8 + 0x10 {
                l.lm.set(x + i, y + r, 3);
            }
        }
    }

    /// ScatterObjects 0x577E70 (count): weights (BuildObjectWeightRanges 0x577E00, 16.16 ranges
    /// by inf[0]); each object: an LCG value picks the type, then up to 16 random cells (x below
    /// w / 8 - its width, y below h / 8 - its height), PlaceObject with its side, then the other
    pub fn place_objects(&mut self, l: &mut Layers, t: &Theme, count: i32) {
        let objs = &t.objects;
        if count == 0 || objs.is_empty() {
            return;
        }
        let total: i32 = objs.iter().map(|o| o.inf[0]).sum();
        let mut ranges = Vec::new();
        let mut acc = 0i32;
        for o in objs {
            let lo = fixed_div_pub(acc, total);
            acc += o.inf[0];
            ranges.push((lo, fixed_div_pub(acc, total)));
        }
        let mut left = count;
        loop {
            left -= 1;
            self.seed = lcg(self.seed);
            let r = (self.seed & 0xFFFF) as i32;
            let mut k = 0;
            while !(r >= ranges[k].0 && r < ranges[k].1) {
                k += 1;
            }
            let o = &objs[k];
            for _ in 0..0x10 {
                let s1 = lcg(self.seed);
                let s2 = lcg(s1);
                self.seed = s2;
                let x = ((s1 & 0xFFFF) % (self.w8() - o.cw) as u32) as i32;
                let y = ((s2 & 0xFFFF) % (self.h8() - o.ch) as u32) as i32;
                if self.place_object(l, o, x, y, o.inf[5]) || self.place_object(l, o, x, y, o.inf[5] ^ 1) {
                    break;
                }
            }
            if left == 0 {
                break;
            }
        }
    }

    /// PlaceObject 0x577D40 (ECX = object, EAX = x; y, direction): while inside, the first
    /// position where the footprint fits (0x577B00) gets it (0x577B90), stepping a cell left (0),
    /// right (1), up (2) or down (3)
    fn place_object(&mut self, l: &mut Layers, o: &Object, mut x: i32, mut y: i32, dir: i32) -> bool {
        if x < 0 {
            return false;
        }
        loop {
            if y < 0 || x + o.cw > self.w8() || y + o.ch > self.h8() {
                return false;
            }
            if fits(l, o, x, y) {
                self.plot_object(l, o, x, y);
                return true;
            }
            match dir {
                0 => x -= 1,
                1 => x += 1,
                2 => y -= 1,
                3 => y += 1,
                _ => {}
            }
            if x < 0 {
                return false;
            }
        }
    }

    /// PlotObject 0x577B90 (EDI = object; x, y cells): the sprite into the terrain (mode 3 with
    /// inf[1] 0, else 1), mask A with inf[3], grid C with inf[2] (mode 1); its cells taken (3)
    /// with inf[4], else the LandMap rebuilt there
    fn plot_object(&mut self, l: &mut Layers, o: &Object, x: i32, y: i32) {
        let (px, py) = (x * 8, y * 8);
        blit(&mut self.terrain, px, py, &o.sprite, if o.inf[1] == 0 { 3 } else { 1 });
        if o.inf[3] != 0 {
            blit(&mut l.a, px, py, &o.sprite, 1);
        }
        if o.inf[2] != 0 {
            blit(&mut l.c, px, py, &o.sprite, 1);
        }
        if o.inf[4] != 0 {
            for cy in 0..o.ch {
                for cx in 0..o.cw {
                    l.lm.set(x + cx, y + cy, 3);
                }
            }
        } else {
            self.update_landmap(l, x, x + o.cw, y, y + o.ch);
        }
    }

    /// The spawn points (0x578570; min, capacity): an LCG step, x = its high word; up to
    /// `capacity` places on the surface (FindSurfacePlacement 0x5780B0) as (x + 20, y + 20), each
    /// marking 108 px around (0x578030); short of `min`, forced ones (0x578370: a disc of 50 px
    /// cleared, a ring of 55 px edged, a bridge piece below)
    pub fn spawn_points(&mut self, l: &mut Layers, t: &Theme, min: i32, capacity: i32) {
        l.points.clear();
        self.seed = lcg(self.seed);
        let mut x = (self.seed >> 16) as i32;
        while (l.points.len() as i32) < capacity {
            let Some(y) = self.find_place(l, &mut x) else { break };
            mark_object(l, x - 0x1E, y - 0x1E);
            l.points.push((x + 0x14, y + 0x14));
        }
        let n = l.points.len() as i32;
        if n < capacity && n < min {
            let mut disc = Grid::new(1, 0x6F, 0x6F);
            circle(&mut disc, 0x37, 0x37, 0x32, 1);
            let mut ring = Grid::new(1, 0x6F, 0x6F);
            circle(&mut ring, 0x37, 0x37, 0x37, 1);
            circle(&mut ring, 0x37, 0x37, 0x32, 0);
            while (l.points.len() as i32) < min {
                let Some(p) = self.force_place(l, t, &disc, &ring) else { break };
                l.points.push(p);
            }
        }
    }

    /// FindSurfacePlacement 0x5780B0 (EDI = x in / out, ESI = y out): rows from
    /// ((100 - b4) * h / 100) / 2 down to 60 above that, x stepped by w / 70 (wrapped in
    /// [20, w - 60)); the first solid mask A pixel at (x + 20, y + 60) whose 48 px block is free
    /// (0x577FA0), scanning down then up (to 20); 500 tries
    fn find_place(&mut self, l: &Layers, x: &mut i32) -> Option<i32> {
        let h = self.h;
        let lo = (100 - self.b4).wrapping_mul(h) / 100;
        let mut top = lo / 2;
        let mut bot = lo - 0x3C;
        if bot >= h {
            bot = h - 1;
        }
        if top >= h {
            top = h - 1;
        }
        let step = self.w / 70;
        for _ in 0..0x1F4 {
            *x += step;
            *x = (*x - 0x14) % (self.w - 0x50) + 0x14;
            let px = *x + 0x14;
            let mut y = top;
            while y < bot {
                if l.a.get(px, y + 0x3C) != 0 && !footprint_taken(l, *x, y) {
                    return Some(y);
                }
                y += 1;
            }
            let mut y = top;
            while y > 0x14 {
                if l.a.get(px, y + 0x3C) != 0 && !footprint_taken(l, *x, y) {
                    return Some(y);
                }
                y -= 1;
            }
        }
        None
    }

    /// ForcePlaceObject 0x578370: up to 0x8000 random points in [65, w - 65) x [65, height
    /// limit - 65) at least ~130 px from every point; there the disc cleared and the ring edged
    /// (0x578220) and a bridge piece put 24 px below the centre (mask A, then the terrain, mode 1)
    fn force_place(&mut self, l: &mut Layers, t: &Theme, disc: &Grid, ring: &Grid) -> Option<(i32, i32)> {
        let ylim = (100 - self.b4).wrapping_mul(self.h) / 100 - 0x82;
        let xlim = self.w - 0x82;
        if xlim <= 0 || ylim <= 0 {
            return None;
        }
        for _ in 0..0x8000 {
            self.seed = lcg(self.seed);
            let x = ((self.seed & 0xFFFF) % xlim as u32) as i32 + 0x41;
            self.seed = lcg(self.seed);
            let y = ((self.seed & 0xFFFF) % ylim as u32) as i32 + 0x41;
            if l.points.iter().all(|p| {
                let (dx, dy) = (x.wrapping_sub(p.0), y.wrapping_sub(p.1));
                dy.wrapping_mul(dy).wrapping_add(dx.wrapping_mul(dx)) >= 0x4204
            }) {
                self.stamp(l, t, disc, ring, x - disc.w / 2, y - disc.h / 2);
                if let Some(b) = &t.bridges {
                    let m = &b[1];
                    let (bx, by) = (x - m.w / 2, y - m.h / 2 + 0x18);
                    blit(&mut l.a, bx, by, m, 1);
                    blit(&mut self.terrain, bx, by, m, 1);
                }
                return Some((x, y));
            }
        }
        None
    }

    /// StampObjectMasks 0x578220 (carve, fill, x, y): the carve mask's pixels cleared from the
    /// terrain (where mask A is solid), mask A and grid C; then where the fill mask and mask A
    /// are solid, the terrain takes grass.img's pixel (128, 0)
    fn stamp(&mut self, l: &mut Layers, t: &Theme, carve: &Grid, fill: &Grid, x: i32, y: i32) {
        let v = t.grass.get(0x80, 0);
        for cy in 0..carve.h {
            for cx in 0..carve.w {
                if carve.get(cx, cy) != 0 {
                    let (px, py) = (x + cx, y + cy);
                    if l.a.get(px, py) != 0 {
                        self.terrain.set(px, py, 0);
                    }
                    l.a.set(px, py, 0);
                    l.c.set(px, py, 0);
                }
            }
        }
        for cy in 0..fill.h {
            for cx in 0..fill.w {
                if fill.get(cx, cy) != 0 && l.a.get(x + cx, y + cy) != 0 {
                    self.terrain.set(x + cx, y + cy, v);
                }
            }
        }
    }
}

/// IsBridgeDeckClear 0x578980 (x, y): 8 columns x rows y - 3..=y + 3 empty
fn deck_clear(l: &Layers, x: i32, y: i32) -> bool {
    (0..8).all(|i| (-3..=3).all(|d| l.lm.get(x + i, y + d) == 0))
}

/// TestObjectFootprint 0x577B00 (EDI = object; x, y): no cell taken (3) or flagged (bit 7);
/// '0' cells empty, '2' cells full
fn fits(l: &Layers, o: &Object, x: i32, y: i32) -> bool {
    for cy in 0..o.ch {
        for cx in 0..o.cw {
            let v = l.lm.get(x + cx, y + cy);
            if v == 3 || (v as u8 as i8) < 0 {
                return false;
            }
            match o.fp[(cy * o.cw + cx) as usize] {
                b'0' if v != 0 => return false,
                b'2' if v != 2 => return false,
                _ => {}
            }
        }
    }
    true
}

/// TestFootprintCollision 0x577FA0 (EAX = x, ECX = y): any LandMap cell of the 48 px block
fn footprint_taken(l: &Layers, x: i32, y: i32) -> bool {
    let d = |v: i32| (if v < 0 { v + 7 } else { v }) >> 3;
    for cy in d(y)..d(y + 0x2F) {
        for cx in d(x)..d(x + 0x2F) {
            if l.lm.get(cx, cy) != 0 {
                return true;
            }
        }
    }
    false
}

/// MarkObjectFootprint 0x578030 (EAX = x, ECX = y): the cells of the 108 px block taken (3)
fn mark_object(l: &mut Layers, x: i32, y: i32) {
    let d = |v: i32| (if v < 0 { v + 7 } else { v }) >> 3;
    for cy in d(y)..d(y + 0x6B) {
        for cx in d(x)..d(x + 0x6B) {
            l.lm.set(cx, cy, 3);
        }
    }
}

/// SortPlacementsByX 0x578520 (EAX = count; points): bubble passes, a pair swapped when the
/// second x is not above the first
pub fn sort_points(p: &mut [(i32, i32)]) {
    let n = p.len();
    for _ in 0..n {
        for i in 0..n.saturating_sub(1) {
            if p[i + 1].0 <= p[i].0 {
                p.swap(i, i + 1);
            }
        }
    }
}

/// The generator's inputs as MapView::CopyInfo 0x449B60 passes them for a map of type 2 (the
/// map header at MapView +0x520..: seed, object seed, cavern, variant, objects %, bridges %,
/// +0x540; the theme; the grass mode from MapView::ValidateForGenerate 0x44B540; the spawn
/// capacity 0x20 or 300)
pub struct Params {
    pub seed: u32,
    pub obj_seed: u32,
    pub cave: bool,
    pub variant: i32,
    pub objects: i32,
    pub bridges: i32,
    pub b4: i32,
    pub grass_mode: i32,
    pub capacity: i32,
}

/// GenerateAndSave 0x579580 -> GenerateLandscape 0x578CE0 -> Generate 0x5775B0 (mode 0):
/// the outline, texture, grass, masks C and A, bridges and objects (both from the object seed),
/// the LandMap, at least 18 spawn points, sorted by x
pub fn generate(m: &mut super::mem::Mem, theme: &Theme, p: &Params) -> (Ctx, Layers) {
    let (w, h) = (0x780, 0x2B8);
    let mut c = Ctx::new_generated(w, h, p.seed, p.cave, 0);
    c.b4 = p.b4;
    let mut l = Layers { a: Grid::new(1, w, h), c: Grid::new(1, w, h), lm: Grid::new(8, 0xF0, 0x57), points: Vec::new() };
    let poly = polygon(m, p.cave, p.variant);
    if !poly.is_empty() {
        c.trace(&poly, p.cave);
    }
    c.apply_texture(&theme.text);
    c.apply_grass(&theme.grass, p.grass_mode);
    pack_mask(&c, &mut l.c);
    pack_mask(&c, &mut l.a);
    let pct = |v: i32| v.wrapping_mul(32) / 100;
    c.seed = p.obj_seed;
    c.place_bridges(&mut l, theme, pct(p.bridges));
    c.seed = p.obj_seed;
    c.place_objects(&mut l, theme, pct(p.objects));
    let (w8, h8) = (c.w8(), c.h8());
    c.update_landmap(&mut l, 0, w8, 0, h8);
    c.spawn_points(&mut l, theme, 0x12, p.capacity);
    sort_points(&mut l.points);
    (c, l)
}
