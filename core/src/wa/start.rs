//! The game start as WA does it with a screen (GameInfo +0xF914 = 0, "headful"), and its main
//! loop: WA's own renderer (RenderFrame 0x56E040) draws each frame into its framebuffer.
//!
//! WA's path: CWormsApp's RenderContext (0x79D6D4) -> GameEngine::InitHardware 0x56D350
//! (DisplayGfx 0x569C10 / Init 0x569D00, keyboard, cursor; no sound) -> GameRuntime ctor
//! 0x56DEF0 (InitReplay 0x56F860, GameWorld::Constructor 0x56E220, InitGameState 0x526500),
//! all generated. The map reaches WA's landscape loader as the land.dat file (maps.rs).

use super::maps::MapIn;
use super::HEAP;
use super::call::Regs;
use super::host::BACKEND;
use super::load::{Loader, GI};
use super::{Gap, Wa};
use std::sync::Arc;

/// GameRuntime's allocation
const RUNTIME_SIZE: u32 = 0x6F10;

/// GameSession (g_GameSession 0x7A0884): the fields the start reads
const SESSION_SIZE: u32 = 0x400;

impl Wa {
    /// The game started from a loaded replay (`replay`: the file's bytes) on a `w` x `h` screen
    pub fn start(l: Loader, ld: MapIn, replay: &[u8], w: i32, h: i32) -> Result<Wa, Gap> {
        let wa = Wa::start_partial(l, ld, replay, w, h);
        match wa.boot_error.clone() {
            Some(e) => Err(e),
            None => Ok(wa),
        }
    }

    /// `start`, a stop kept in `boot_error` (with the engine, to look at)
    pub fn start_partial(l: Loader, ld: MapIn, replay: &[u8], w: i32, h: i32) -> Wa {
        let mut wa = Wa { heap: HEAP, ..Wa::default() };
        wa.m = l.m;
        if let Err(e) = wa.start_game(ld, replay, w, h) {
            wa.boot_error = Some(e);
        }
        wa
    }

    fn start_game(&mut self, ld: MapIn, replay: &[u8], w: i32, h: i32) -> Result<(), Gap> {
        let wa = self;
        // the paths WA's frontend fills in: the replay InitReplay opens (GameInfo +0xDB20) and
        // the land.dat the landscape loads (+0xDAAC); their files in `vfs`
        let (rp, lp) = ("replay.WAgame", r"data\land.dat");
        for (o, v) in [(0xDB20, rp), (0xDAAC, lp)] {
            for (k, c) in v.bytes().chain(std::iter::once(0)).enumerate() {
                wa.m.w8(GI + o + k as u32, c);
            }
        }
        Arc::make_mut(&mut wa.vfs).insert(super::crt::vfs_key(rp), Arc::new(replay.to_vec()));
        let land = wa.land_dat(ld)?;
        Arc::make_mut(&mut wa.vfs).insert(super::crt::vfs_key(lp), Arc::new(land));
        // headful
        wa.m.w32(GI + 0xF914, 0);
        // the display options WA's LoadOptions reads from the registry, at their defaults:
        // DetailLevel 5 (the background layers), EnergyBar 1, InfoTransparency 0, InfoSpy 1
        for (o, v) in [(0xF361u32, 5u8), (0xF362, 1), (0xF363, 0), (0xF364, 1)] {
            wa.m.w8(GI + o, v);
        }
        // the RenderContext (0x1C, vtable 0x662EC8) and its renderer backend (host.rs)
        let bvt = wa.malloc(0x100)?;
        for k in 0..0x40 {
            wa.m.w32(bvt + k * 4, BACKEND + k * 4);
        }
        let be = wa.malloc(8)?;
        wa.m.w32(be, bvt);
        let rc = wa.malloc(0x1C)?;
        wa.m.w32(rc, 0x0066_2EC8);
        wa.m.w32(rc + 0x18, be);
        wa.m.w32(0x0079_D6D4, rc);
        // the session; its localized-string cache (+0xBC)
        let s = wa.malloc(SESSION_SIZE)?;
        wa.m.w32(0x007A_0884, s);
        let cache = wa.app_texts()?;
        wa.m.w32(s + 0xBC, cache);
        // InitHardware, headful: the display
        let d = wa.malloc(0x24E28)?;
        wa.gen_call(0x0056_9C10, Regs::default(), &[d])?;
        wa.m.w32(s + 0xAC, d);
        let blend = wa.m.r32(GI + 0xF374);
        let ok = wa.gen_call(0x0056_9D00, Regs { ecx: h as u32, ..Default::default() }, &[d, 0, w as u32, blend])?;
        if ok == 0 {
            return Err(Gap::Fn(0x0056_9D00));
        }
        wa.m.wi(s + 0x54, w / 2);
        wa.m.wi(s + 0x58, h / 2);
        wa.m.wi(s + 0x80, w / 2);
        wa.m.wi(s + 0x84, h / 2);
        // the keyboard (+0xA4: 0x33C, vtable 0x66AEC8) and the cursor (+0xB0: 0x28, vtable
        // 0x66A2E4); no sound (+0xA8), no music (+0xB4), no network (+0xB8)
        let kb = wa.malloc(0x33C)?;
        wa.m.w32(kb, 0x0066_AEC8);
        wa.m.w32(kb + 4, GI + 0xF918);
        wa.m.w32(kb + 8, 1);
        wa.m.w32(s + 0xA4, kb);
        let cur = wa.malloc(0x28)?;
        wa.m.w32(cur, 0x0066_A2E4);
        wa.m.w32(cur + 4, u32::MAX);
        wa.m.w32(s + 0xB0, cur);
        let fs = (wa.m.r16(GI + 0xF3B0) != 0) as u32;
        wa.m.w32(s + 0x28, fs);
        wa.m.w32(s + 0x24, 1);
        // the network wrapper (+0xC0, 0x2C: DDNetGameWrapper 0x56D1F0)
        let nw = wa.malloc(0x2C)?;
        let nw = wa.gen_call(0x0056_D1F0, Regs::default(), &[nw])?;
        wa.m.w32(s + 0xC0, nw);
        // the clock WA reads (GetTickCount; no performance counter: session +0x90 = 0)
        wa.clock = 0x1_0000;
        // GameRuntime::Constructor 0x56DEF0
        let rt = wa.malloc(RUNTIME_SIZE)?;
        wa.runtime = rt;
        wa.m.w32(s + 0xA0, rt);
        wa.m.w32(rt + 0x488, 0);
        wa.m.w32(rt + 0x4CC, 0);
        wa.m.w32(rt, 0x0066_A30C);
        wa.m.w32(rt + 0x4D4, 0);
        wa.m.w32(rt + 0x4D0, d);
        wa.gen_call(0x0056_F860, Regs { eax: GI, esi: rt, edi: GI, ..Default::default() }, &[])?;
        wa.gen_call(0x0056_E220, Regs { edi: GI, ..Default::default() }, &[rt, d, 0, kb, cur, 0, cache, nw, GI])?;
        let w = wa.m.r32(rt + 0x488);
        wa.world = w;
        // InitGameState 0x526500 (stdcall runtime), WA's own: headful it also builds the HUD
        // (its display layers, text boxes, the weapon panel); the engine keeps the entity tree
        // and the collision manager
        wa.gen_call(0x0052_6500, Regs::default(), &[rt])?;
        wa.root = wa.m.r32(rt + 8);
        wa.cm = wa.m.r32(w + 0x528);
        wa.take_fault()
    }

    /// The replay's input stream (`file`: the .WAgame), by frame: it starts after the two
    /// size-prefixed payloads (12 + both sizes); WA's reader 0x564EA0 (ECX the bytes, EAX the
    /// message, ESI its data; the bytes left, &size, the game version, the format, the flag)
    /// decodes each message; message 2 (or 0x6C) ends a frame
    pub fn replay_frames(&mut self, file: &[u8]) -> Result<Vec<Vec<(u32, Vec<u32>)>>, Gap> {
        let u = |o: usize| file.get(o..o + 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize);
        let (a, b) = (u(4).ok_or(Gap::Fn(0x0056_4EA0))?, 0);
        let b = u(8 + a).unwrap_or(b);
        let s = file.get(12 + a + b..).ok_or(Gap::Fn(0x0056_4EA0))?;
        let (ver, fmt) = (self.m.r32(GI + 0xD778), self.m.r32(GI + 0xDB10));
        let flag = if self.m.r8(GI + 0xDB0C) != 0 { -2i32 } else if self.m.r8(GI + 0xDB0A) == 0 { -1 } else { -3 };
        let buf = self.malloc(s.len() as u32 + 0x10)?;
        for (k, &v) in s.iter().enumerate() {
            self.m.w8(buf + k as u32, v);
        }
        let out = self.malloc(0x420)?;
        let (mut pos, mut frames, mut cur) = (0u32, Vec::new(), Vec::new());
        while (pos as usize) < s.len() {
            let r = Regs { ecx: buf + pos, eax: out, esi: out + 0x10, ..Default::default() };
            let took = self.gen_call(0x0056_4EA0, r, &[s.len() as u32 - pos, out + 4, ver, fmt, flag as u32])? as i32;
            if took <= 0 {
                break;
            }
            pos += took as u32;
            let (id, size) = (self.m.r32(out), self.m.r32(out + 4));
            if id == 2 || id == 0x6C {
                frames.push(std::mem::take(&mut cur));
                continue;
            }
            cur.push((id, (0..(size + 3) / 4).map(|k| self.m.r32(out + 0x10 + k * 4)).collect()));
        }
        Ok(frames)
    }

    /// One tick of WA's main loop as GameSession::ProcessFrame 0x572C80 runs it headful:
    /// the clock `ms` on, AdvanceFrame 0x56DDC0 (DispatchFrame 0x529160: the timing, the HUD
    /// and menu animations, the game frames due by the clock with the replay's inputs read by
    /// WA itself), then the picture (RenderFrame) when `draw`. The game state (runtime slot 9)
    pub fn tick(&mut self, ms: u32, draw: bool) -> Result<u32, Gap> {
        self.clock = self.clock.wrapping_add(ms);
        let st = self.gen_call(0x0056_DDC0, Regs::default(), &[])?;
        if draw {
            self.render_frame()?;
        }
        self.take_fault()?;
        Ok(st)
    }

    /// One frame drawn by WA (GameRuntime::RenderFrame 0x56E040, vtable slot 7): the
    /// framebuffer WA presents (`frame`)
    pub fn render_frame(&mut self) -> Result<(), Gap> {
        let rt = self.runtime;
        self.gen_call(0x0056_E040, Regs { ecx: rt, ..Default::default() }, &[])?;
        Ok(())
    }

    /// The display's palette (DisplayGfx +0x358D: 256 x R, G, B, flags) as RGB
    pub fn display_palette(&mut self) -> Vec<[u8; 3]> {
        let d = self.m.r32(self.world + 4);
        (0..256u32).map(|k| [0, 1, 2].map(|c| self.m.r8(d + 0x358D + k * 4 + c))).collect()
    }
}
