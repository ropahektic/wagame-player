//! Replay loading: WA's static memory as a fresh WA.exe process has
//! it (the image's `.rdata` / `.data`, `.bss` zero, the CWormsApp constructor's defaults), then
//! ReplayLoader's version 2+ path (0x462DF0 from 0x463700) writes the lobby globals from the
//! `.WAgame` file and builds GameInfo (0x87D438) with WA's own builders: InitTeamsFromLobby
//! 0x466460, ConvertScheme 0x45D640 (+ SetAmmo 0x45FE40), ProcessSchemeDefaults 0x4670F0, the
//! per-alliance weapon blocks, ValidateTeamSetup 0x465E10 and the map seed (srand / rand).
//!
//! The builders take the prefix P = GameInfo - 0x40 (WA's own convention); offsets below are WA's.
//!
//! Environment, not ported (view or file system state): the observer vector (GameInfo +0xEF24),
//! the speech bank paths (InitTeamsFromLobby's chdir checks, GameInfo +0xF486 on).

use super::mem::Mem;
use super::Gap;
use crate::wagame::WaGame;

/// GameInfo
pub const GI: u32 = 0x0087_D438;
/// the prefix WA's GameInfo builders take (GameInfo - 0x40)
pub const P: u32 = GI - 0x40;
/// the scheme as read from the file (`G_SCHEME_DATA`)
const SCHEME: u32 = 0x0088_DAE0;
/// the lobby players (13 x 0x78) and teams (6 x 0xD7B)
const PLAYERS: u32 = 0x0087_79E4;
const TEAMS: u32 = 0x0087_7FFC;
/// the mapped image: `.text` (its switch tables are data too) to the end of `.data` (`.bss`
/// included)
const IMAGE_LO: u32 = 0x0040_1000;
const IMAGE_HI: u32 = 0x008C_5000;

/// WA.exe in the WA folder on disk (native runs: `files::root`)
pub fn exe_path() -> String {
    format!(r"{}\WA.exe", crate::files::root())
}

/// The sections of a PE file mapped at their virtual addresses: (base, bytes) for [IMAGE_LO,
/// IMAGE_HI), zero where a section has no file data
fn map_image(pe: &[u8]) -> Result<Vec<u8>, String> {
    let u16_at = |o: usize| pe.get(o..o + 2).map(|b| u16::from_le_bytes([b[0], b[1]]) as usize).ok_or("short file");
    let u32_at = |o: usize| pe.get(o..o + 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize).ok_or("short file");
    let nt = u32_at(0x3C)?;
    if pe.get(nt..nt + 4) != Some(b"PE\0\0") {
        return Err("not a PE file".into());
    }
    let nsec = u16_at(nt + 6)?;
    let opt = u16_at(nt + 20)?;
    let base = u32_at(nt + 24 + 28)? as u32;
    if base != 0x40_0000 {
        return Err(format!("image base {base:#x}"));
    }
    let mut img = vec![0u8; (IMAGE_HI - IMAGE_LO) as usize];
    for k in 0..nsec {
        let s = nt + 24 + opt + k * 40;
        let va = base + u32_at(s + 12)? as u32;
        let raw_size = u32_at(s + 16)?;
        let raw = u32_at(s + 20)?;
        for i in 0..raw_size {
            let a = va + i as u32;
            if (IMAGE_LO..IMAGE_HI).contains(&a) {
                img[(a - IMAGE_LO) as usize] = *pe.get(raw + i).ok_or("short section")?;
            }
        }
    }
    Ok(img)
}

/// WA's static memory and the C runtime's rand state while loading a replay
pub struct Loader {
    pub m: Mem,
    /// MSVC rand's state (srand 0x5D293E / rand 0x5D294B)
    holdrand: u32,
    /// WA.exe's built-in schemes (its SCHEMES resources), by resource id
    schemes: std::collections::HashMap<u32, Vec<u8>>,
}

/// The resources of one type (a named type, e.g. SCHEMES) of a PE file: (id, bytes) for each
/// numbered resource (its first language)
fn pe_resources(pe: &[u8], type_name: &str) -> Vec<(u32, Vec<u8>)> {
    let u16_at = |o: usize| pe.get(o..o + 2).map(|b| u16::from_le_bytes([b[0], b[1]]) as usize);
    let u32_at = |o: usize| pe.get(o..o + 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize);
    let mut out = Vec::new();
    let res = (|| -> Option<()> {
        let nt = u32_at(0x3C)?;
        let nsec = u16_at(nt + 6)?;
        let opt = u16_at(nt + 20)?;
        let rva = u32_at(nt + 24 + 96 + 2 * 8)?;
        // an RVA as a file offset (through the section holding it)
        let file = |r: usize| -> Option<usize> {
            (0..nsec).find_map(|k| {
                let sh = nt + 24 + opt + k * 40;
                let (va, vs, raw) = (u32_at(sh + 12)?, u32_at(sh + 8)?.max(u32_at(sh + 16)?), u32_at(sh + 20)?);
                (va..va + vs).contains(&r).then(|| r - va + raw)
            })
        };
        let root = file(rva)?;
        // a directory's entries: (name or id, is a directory, offset)
        let entries = |d: usize| -> Option<Vec<(u32, bool, usize)>> {
            let n = u16_at(d + 12)? + u16_at(d + 14)?;
            (0..n).map(|k| {
                let e = d + 16 + k * 8;
                let (name, off) = (u32_at(e)? as u32, u32_at(e + 4)?);
                Some((name, off & 0x8000_0000 != 0, off & 0x7FFF_FFFF))
            }).collect()
        };
        let named = |name: u32| -> Option<String> {
            if name & 0x8000_0000 == 0 {
                return None;
            }
            let o = root + (name & 0x7FFF_FFFF) as usize;
            let n = u16_at(o)?;
            Some((0..n).map(|k| u16_at(o + 2 + k * 2).map(|c| c as u8 as char)).collect::<Option<String>>()?)
        };
        for (tname, tdir, toff) in entries(root)? {
            if !tdir || named(tname).as_deref() != Some(type_name) {
                continue;
            }
            for (id, idir, ioff) in entries(root + toff)? {
                if !idir {
                    continue;
                }
                let (_, _, loff) = *entries(root + ioff)?.first()?;
                let (drva, dsize) = (u32_at(root + loff)?, u32_at(root + loff + 4)?);
                let at = file(drva)?;
                out.push((id, pe.get(at..at + dsize)?.to_vec()));
            }
        }
        Some(())
    })();
    let _ = res;
    out
}

impl Loader {
    /// A fresh WA.exe process: the image and CWormsApp's constructor's CRoomData::SetDefault
    /// 0x4D2B30 on the room at 0x872444 (its list +4 of 0x2E entries -1, +0x330 -1, +0x33C 11,
    /// +0xC8 1; the rest zero)
    pub fn new(pe: &[u8]) -> Result<Loader, String> {
        let img = map_image(pe)?;
        let words: Vec<u32> = img.chunks(4).map(|c| u32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
        let mut m = Mem::default();
        m.map_words(IMAGE_LO, &words);
        super::host::bind_imports(&mut m, pe);
        let mut l = Loader { m, holdrand: 1, schemes: pe_resources(pe, "SCHEMES").into_iter().collect() };
        let room = 0x0087_2444;
        l.m.w32(room + 0x33C, 0xB);
        l.m.w32(room + 0x340, 0);
        l.m.w32(room + 0x334, 0);
        l.m.w32(room + 0x338, 0);
        l.m.w32(room + 0xC4, 0);
        l.m.w32(room + 0xC0, 0);
        l.m.w32(room + 0xCC, 0);
        l.m.w32(room + 0xC8, 1);
        l.m.w32(room + 0x330, u32::MAX);
        for k in 1..=0x2E {
            l.m.w32(room + k * 4, u32::MAX);
        }
        Ok(l)
    }

    fn srand(&mut self, s: u32) {
        self.holdrand = s;
    }

    fn rand(&mut self) -> u32 {
        self.holdrand = self.holdrand.wrapping_mul(214013).wrapping_add(2531011);
        (self.holdrand >> 16) & 0x7FFF
    }

    fn b(&mut self, a: u32) -> u8 {
        self.m.r8(a)
    }

    /// CScheme::LoadScheme 0x4D4840 (the scheme object 0x88DACC, its number): the number's
    /// SCHEMES resource (0x4D4690: 1..17 as below, else 10052): its version byte (+4) then the
    /// settings (+5) to +0x14: 0xD8 bytes (version 0, 1; +0xEC 0x4C bytes cleared), 0x124
    /// (version 2), 0x190 (later); +0x138 the 0x6E bytes at 0x649AB8; +0xD4..+0xE8 cleared
    /// unless number 17; +0xEC 0x4C bytes cleared; +0x138 copied again; +8 the number, +4 0
    fn load_builtin_scheme(&mut self, n: i32) -> Result<(), Gap> {
        const IDS: [u32; 17] = [10051, 10052, 10053, 285, 286, 10057, 10055, 10061, 10060, 334, 10056, 336, 10059, 10058, 10054, 10062, 10063];
        let id = if (1..=17).contains(&n) { IDS[n as usize - 1] } else { 10052 };
        let data = self.schemes.get(&id).cloned().ok_or(Gap::Fn(0x004D_4840))?;
        let obj = 0x0088_DACCu32;
        let ver = *data.get(4).ok_or(Gap::Fn(0x004D_4840))? as i8;
        let defaults = |l: &mut Loader| {
            let words: Vec<u8> = (0..0x6E).map(|k| l.m.r8(0x0064_9AB8 + k)).collect();
            l.bytes(obj + 0x138, &words);
        };
        let take = |len: usize| data.get(5..5 + len).map(|b| b.to_vec()).ok_or(Gap::Fn(0x004D_4840));
        if ver < 2 {
            let b = take(0xD8)?;
            self.bytes(obj + 0x14, &b);
            for k in 0..0x4C {
                self.w8(obj + 0xEC + k, 0);
            }
            defaults(self);
        } else if ver == 2 {
            let b = take(0x124)?;
            self.bytes(obj + 0x14, &b);
            defaults(self);
        } else {
            let b = take(0x192)?;
            self.bytes(obj + 0x14, &b);
        }
        if n != 0x11 {
            for k in 0..6 {
                self.w32(obj + 0xD4 + k * 4, 0);
            }
        }
        for k in 0..0x4C {
            self.w8(obj + 0xEC + k, 0);
        }
        defaults(self);
        self.w32(obj + 8, n as u32);
        self.w8(obj + 4, 0);
        Ok(())
    }

    fn sb(&mut self, a: u32) -> i8 {
        self.m.r8(a) as i8
    }

    fn i(&mut self, a: u32) -> i32 {
        self.m.i32(a)
    }

    fn w8(&mut self, a: u32, v: u8) {
        self.m.w8(a, v)
    }

    fn w16(&mut self, a: u32, v: u16) {
        self.m.w16(a, v)
    }

    fn w32(&mut self, a: u32, v: u32) {
        self.m.w32(a, v)
    }

    fn bytes(&mut self, a: u32, s: &[u8]) {
        for (k, &c) in s.iter().enumerate() {
            self.m.w8(a + k as u32, c);
        }
    }

    /// Replay__ReadPrefixedString 0x461340: the bytes and a NUL after them (the rest untouched)
    fn string(&mut self, a: u32, s: &[u8]) {
        self.bytes(a, s);
        self.m.w8(a + s.len() as u32, 0);
    }

    fn copy(&mut self, dst: u32, src: u32, n: u32) {
        for k in 0..n {
            let c = self.m.r8(src + k);
            self.m.w8(dst + k, c);
        }
    }

    /// strncpy(dst, src, n): up to the NUL, zero-padded to n
    fn strncpy(&mut self, dst: u32, src: u32, n: u32) {
        let mut end = false;
        for k in 0..n {
            let c = if end { 0 } else { self.m.r8(src + k) };
            end |= c == 0;
            self.m.w8(dst + k, c);
        }
    }

    /// a table byte at `tab` indexed by the signed scheme byte at `idx`, * k / 100
    fn pw(&mut self, tab: u32, idx: u32, k: u32) -> u32 {
        let i = self.sb(idx) as i32;
        self.b(tab.wrapping_add(i as u32)) as u32 * k / 100
    }

    /// A loaded replay turned into a live hot-seat game: GameInfo +0xDB08 off (InitReplay opens
    /// no file; the inputs are this machine's), and every player's team owned by this machine
    /// (GameInfo +0xD9DC), so each gets the local keyboard at its turn (0x557900). A team record
    /// is GameInfo +0x450 + j * 0xBB8, its owner the first byte (negative: no player).
    pub fn live(&mut self) {
        self.w8(GI + 0xDB08, 0);
        let me = self.b(GI + 0xD9DC);
        for j in 0..6 {
            let o = GI + 0x450 + j * 0xBB8;
            if self.sb(o) >= 0 {
                self.w8(o, me);
            }
        }
    }

    /// ReplayLoader mode 1 (0x462DF0), the version 2+ payload from 0x463700 to the map seed
    /// (0x464656): the lobby globals, GameInfo, the map seed. Returns the payload offset after
    /// the per-alliance blocks.
    pub fn load_replay(&mut self, g: &WaGame) -> Result<usize, Gap> {
        let version = g.version;
        // the preamble (0x462E3A..0x46317A): playing a file (P +0xDB48), its path (+0xDB60,
        // environment), the format version (+0xDB50 / +0xDB54), +0xDB58 -1, the map type (+0xDB1C)
        // and for a stored map (type <= 0) its seed / name or id; a generated map's payload
        // becomes `playback.thm` (the map step). Then the lobby (0x8779E4, 0x5728 bytes) and
        // GameInfo below its options block (0xD9DC bytes) are cleared
        self.w8(P + 0xDB48, 1);
        self.w32(P + 0xEF60, 0);
        self.w32(P + 0xDB50, version);
        self.w32(P + 0xDB54, version);
        self.w32(P + 0xDB58, u32::MAX);
        let mp = &g.map_payload;
        let rd = |o: usize| mp.get(o..o + 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]));
        let ty = g.map_type();
        self.w32(P + 0xDB1C, ty as u32);
        if ty <= 0 {
            self.w32(P + 0xDB20, rd(4).ok_or(Gap::Fn(0x0046_30F7))?);
            if ty == -2 {
                if mp.len() - 8 >= 0x21 {
                    return Err(Gap::Fn(0x0046_3112));
                }
                let name = mp[8..].to_vec();
                self.bytes(P + 0xDB24, &name);
                self.w8(P + 0xDB1C + mp.len() as u32, 0);
            } else if ty == -3 || ty == -4 {
                self.w32(P + 0xDB24, rd(8).ok_or(Gap::Fn(0x0046_315A))?);
            }
        }
        for k in 0..0x5728 {
            self.w8(PLAYERS + k, 0);
        }
        for k in 0..0xD9DC {
            self.w8(GI + k, 0);
        }
        let gt7 = (version > 7) as u8;
        self.w8(0x0088_AF42, gt7);
        self.w8(0x0088_AF43, gt7);
        self.w32(0x0088_AF54, 0);
        if version >= 10 {
            self.w32(0x0088_AF54, g.sub_format as u32);
            if version >= 12 {
                let raw = g.game_mode_raw;
                if version < 18 {
                    self.w8(0x0088_AF44, raw);
                } else if (2..=3).contains(&raw) {
                    self.w8(0x0088_AF44, raw - 1);
                    self.w8(0x0088_AF42, 1);
                    self.w8(0x0088_AF43, 1);
                } else {
                    self.w8(0x0088_AF44, 0);
                    self.w8(0x0088_AF42, (raw != 0) as u8);
                    self.w8(0x0088_AF43, (raw != 0) as u8);
                }
            }
            self.w32(0x0088_AF4C, g.observer_count as u32);
        }
        self.w32(0x0088_ABB0, g.game_version as u32);
        self.w32(0x0088_AE0C, g.scheme_present as u32);
        if g.scheme_present != 1 {
            return Err(Gap::Fn(0x0046_3A54));
        }
        let obs = g.observer_count;
        if let Some(h) = g.scheme_header {
            self.w8(0x0088_DAD4, h);
            if (h as i8) >= 0 {
                // a built-in scheme first (CScheme::LoadScheme 0x4D4840 on the scheme object
                // 0x88DACC)
                self.load_builtin_scheme(h as i8 as i32)?;
            }
        }
        let _ = obs;
        let header = self.sb(0x0088_DAD4);
        match g.scheme_version {
            1 => {
                self.bytes(SCHEME, &g.scheme);
                if header < 0 {
                    for k in 0..0x4C {
                        self.w8(0x0088_DBB8 + k, 0);
                    }
                    self.copy(0x0088_DC04, 0x0064_9AB8, 0x6E);
                }
            }
            2 => {
                self.bytes(SCHEME, &g.scheme);
                if header < 0 {
                    self.copy(0x0088_DC04, 0x0064_9AB8, 0x6E);
                }
            }
            _ => {
                self.copy(0x0088_DC04, 0x0064_9AB8, 0x6E);
                self.bytes(SCHEME, &g.scheme);
                // Scheme::ValidateExtendedOptions 0x4D5110 only rejects a file
            }
        }
        self.w32(0x0088_D0B4, g.seed);
        self.w8(0x0087_250C, g.map_byte1);
        self.w8(0x0087_2508, g.map_byte2);
        self.string(0x0087_D0E1, &g.replay_name);
        match g.host {
            Some(h) => self.w8(0x0087_79E0, h),
            None => self.w32(0x0087_79E0, u32::MAX),
        }
        let mut np = 0u8;
        for slot in 0..13u32 {
            let p = PLAYERS + slot * 0x78;
            match g.players.iter().find(|x| x.slot == slot as usize) {
                None => self.w8(p + 0x74, 0),
                Some(x) => {
                    np += 1;
                    self.w8(p + 0x74, x.flag);
                    self.string(p, &x.name);
                    self.string(p + 0x11, &x.display);
                    self.string(p + 0x42, &x.config);
                    self.w16(p + 0x6C, x.w6c);
                    self.w8(p + 0x6E, x.b6e);
                    self.w32(p + 0x70, x.d70);
                    self.w8(p + 0x77, x.b77);
                }
            }
        }
        if version < 9 {
            self.w32(0x0087_79E0, 0);
        }
        self.w8(0x0087_D0DE, np);
        if let Some((id, _)) = g.game_id {
            self.w32(0x0088_AF50, id);
        }
        let fixed = g.game_version < 10;
        for slot in 0..6u32 {
            let t = TEAMS + slot * 0xD7B;
            match g.teams.iter().find(|x| x.slot == slot as usize) {
                None => self.w8(t + 0x124, 0),
                Some(x) => {
                    self.w8(t + 0x124, x.flag);
                    self.w8(t, x.team_type as u8);
                    self.w8(t + 1, x.alliance);
                    self.w8(t + 2, x.unknown_02);
                    self.worm_name(t + 3, &x.name, fixed);
                    for (k, w) in x.worms.iter().enumerate() {
                        self.worm_name(t + 0x9B + k as u32 * 0x11, w, fixed);
                    }
                    self.w8(t + 0x96, x.worm_count_raw);
                    self.string(t + 0x14, &x.speech_bank);
                    if obs > 13 {
                        self.w8(t + 0x97, x.extra_byte);
                    }
                    self.string(t + 0x55, &x.config_name);
                    self.w8(t + 0x98, x.worm_count);
                    self.w8(t + 0x99, x.handicap as u8);
                    self.w8(t + 0x9A, x.flag2);
                    self.w8(t + 0x123, x.wgt_slot);
                    self.w8(t + 0x125, x.special_weapon);
                    self.w8(t + 0x126, x.grave_id as u8);
                    self.bytes(t + 0x127, &x.flag_palette);
                    self.bytes(t + 0x527, &x.flag_bitmap);
                    self.bytes(t + 0x67B, &x.grave_palette);
                    self.bytes(t + 0xA7B, &x.grave_bitmap);
                }
            }
        }
        self.w8(0x0087_D0E0, g.teams.len() as u8);
        self.init_teams_from_lobby();
        let word = g.map_seed as u32;
        self.w32(0x0087_D430, word);
        self.convert_scheme(g)?;
        if self.b(0x0087_7A58) != 0 && (0..6).all(|k| self.m.r8(0x0087_79F5 + k) == self.m.r8(0x0065_0FE4 + k)) {
            self.w8(0x0088_ADD6, 1);
        }
        let mut s = g.stream_offset;
        let data = &g.payload2;
        if word == 0 || word == 0xFFFF {
            self.process_scheme_defaults();
        }
        if word != 0 {
            let byte = |s: &mut usize| -> Result<u8, Gap> {
                let v = *data.get(*s).ok_or(Gap::Fn(0x0046_1540))?;
                *s += 1;
                Ok(v)
            };
            // Replay__ReadByteRange 0x461540: a signed byte in [lo, hi]
            let alliances = self.b(GI + 0xD0BC) as i32;
            let v = byte(&mut s)?;
            if (v as i8 as i32) as u32 > (alliances - 1) as u32 {
                return Err(Gap::Fn(0x0046_1540));
            }
            self.w8(0x0088_ABAA, v);
            let teams = self.b(GI + 0x44C) as i32;
            for a in 0..alliances as u32 {
                let v = byte(&mut s)?;
                if (v as i8 as i32) as u32 > (teams - 1) as u32 {
                    return Err(Gap::Fn(0x0046_1540));
                }
                self.w8(0x0088_A4F6 + a * 0x11E, v);
                if self.b(0x0088_DAE8) != 0 {
                    let n = byte(&mut s)?;
                    self.w8(0x0088_CD54 + a * 0x90, n);
                    if n != 0 {
                        let blk = data.get(s..s + 0x8E).ok_or(Gap::Fn(0x0046_45D8))?.to_vec();
                        s += 0x8E;
                        self.bytes(0x0088_CD56 + a * 0x90, &blk);
                    }
                }
            }
            if version >= 0xC && (self.i(0x0088_ABB0).wrapping_add(1) as u32) <= 2 && self.b(0x0088_DAE9) != 0 {
                // Replay__ReadByteValidated 0x4614D0: an unsigned byte in [0, 1]
                let v = byte(&mut s)?;
                if v > 1 {
                    return Err(Gap::Fn(0x0046_14D0));
                }
                self.w8(0x0088_AD5D, v);
            }
        }
        self.validate_team_setup()?;
        let seed = self.m.r32(0x0088_D0B4);
        self.srand(seed);
        let r1 = self.rand();
        let r2 = self.rand();
        self.w32(0x0088_D0B4, (r1 << 16).wrapping_add(r2));
        self.w32(0x0088_ABAC, seed);
        // Scheme::CheckWeaponLimits 0x4D50E0 (versions < 0x2D but 0x22 / 0x29..0x2A) only logs
        Ok(s)
    }

    /// Replay__ReadWormName 0x461620: 0x11 fixed bytes before game version 10, else a string
    fn worm_name(&mut self, a: u32, s: &[u8], fixed: bool) {
        if fixed {
            let mut b = [0u8; 0x11];
            b[..s.len().min(0x11)].copy_from_slice(&s[..s.len().min(0x11)]);
            self.bytes(a, &b);
        } else {
            self.string(a, s);
        }
    }

    /// GameSync 0x58F610 (ESI = out, EDX = a player's +0x11 blob): magic 0x4096F86B + a byte, or
    /// 0x697EE15E + records decoded by 0x58F460 (zero bytes restored along the chain from 4), then
    /// [size][type][data] from 5: 0 / 3 a dword (2: i16, 4: u32), 1 a word, 2 a byte or word
    /// below 9, 4 / 5 keyed dwords. Out: [-1, 0x80000000, -1, 0, w0, b0, -, 0, 0]
    fn player_info(&mut self, blob: u32) -> [u32; 8] {
        let mut o = [u32::MAX, 0x8000_0000, u32::MAX, 0, 0, 0, 0, 0];
        // o[4] = the word at +0x10 and the byte at +0x12 (as w | b << 16)
        let magic = self.m.r32(blob);
        if magic == 0x4096_F86B {
            o[0] = self.b(blob + 4) as u32;
            return o;
        }
        if magic != 0x697E_E15E {
            return o;
        }
        let mut buf = Vec::new();
        loop {
            let c = self.b(blob + buf.len() as u32);
            buf.push(c);
            if c == 0 {
                break;
            }
        }
        let len = buf.len() - 1;
        let mut c = 4usize;
        if len > 4 {
            loop {
                let next = (buf[c] as i8 as isize + c as isize) as usize;
                buf[c] = 0;
                c = next;
                if c >= len {
                    break;
                }
            }
        }
        if c != len {
            return o;
        }
        buf.resize(len + 0x40, 0);
        let mut e = 5usize;
        if e < len {
            while e < len {
                e = (e as isize + buf[e] as i8 as isize + 2) as usize;
            }
        }
        if e != len {
            return o;
        }
        let w = |i: usize| u16::from_le_bytes([buf[i], buf[i + 1]]);
        let d = |i: usize| u32::from_le_bytes([buf[i], buf[i + 1], buf[i + 2], buf[i + 3]]);
        let flag = len >= 0x11 && w(5) == 0x304 && w(0xB) == 0x404;
        let mut w10 = 0u32;
        let b12 = flag as u32;
        let mut e = 5usize;
        while e < len {
            let size = buf[e];
            match buf[e + 1] as i8 {
                0 => match size {
                    2 => o[0] = w(e + 2) as i16 as i32 as u32,
                    4 => o[0] = d(e + 2),
                    _ => {}
                },
                1 => {
                    if size == 2 {
                        w10 = w(e + 2) as u32;
                    }
                }
                2 => {
                    let v = match size {
                        1 => Some(buf[e + 2] as u32),
                        2 => Some(w(e + 2) as u32),
                        _ => None,
                    };
                    if let Some(v) = v.filter(|&v| v < 9) {
                        o[2] = v;
                    }
                }
                3 => match size {
                    2 => o[1] = w(e + 2) as i16 as i32 as u32,
                    4 => o[1] = d(e + 2),
                    _ => {}
                },
                4 => {
                    if size == 4 {
                        o[3] = d(e + 2) ^ 0xD258_99A7;
                    }
                }
                5 => match size {
                    4 => {
                        o[6] = d(e + 2) ^ 0x15E3_986B;
                        o[7] = 0;
                    }
                    8 => {
                        o[6] = d(e + 2) ^ 0x1402_1830;
                        o[7] = d(e + 6) ^ 0x59E6_51EB;
                    }
                    _ => {}
                },
                _ => {}
            }
            e = (e as isize + size as i8 as isize + 2) as usize;
        }
        o[4] = w10 | b12 << 16;
        o
    }

    /// GameInfo::InitTeamsFromLobby 0x466460 (P): the players (GameInfo +4 + k * 0x50: name,
    /// blob, the blob's version fields; +0x414 their slots; host +0xD9DC / +0xD9DD), the alliance
    /// count +0xD0BC, the teams (GameInfo +0x450 + j * 0xBB8: owner, alliances, name, palettes and
    /// bitmaps, worms with their energy; +0x4AA0 their slots)
    fn init_teams_from_lobby(&mut self) {
        let mut slot_of = [0u32; 13];
        self.w8(P + 0xDA1C, 0xFF);
        self.w8(P + 0xDA1D, 0xFF);
        let mut colours = 0u8;
        for c in 0..6u32 {
            let n = (0..6u32).filter(|&t| self.m.r8(TEAMS + t * 0xD7B + 0x124) != 0 && self.m.r8(TEAMS + t * 0xD7B + 1) as u32 == c).count();
            if n != 0 {
                colours += 1;
            }
        }
        self.w8(P + 0xD0FC, colours);
        let np = self.b(0x0087_D0DE);
        self.w8(P + 0x40, np);
        let nt = self.b(0x0087_D0E0);
        self.w8(P + 0x48C, nt);
        let long_names = self.i(P + 0xD7B8) > 9;
        let host = self.m.r32(0x0087_79E0);
        let mut k = 0u32;
        for i in 0..13u32 {
            let pl = PLAYERS + i * 0x78;
            if self.b(pl + 0x74) == 0 {
                continue;
            }
            slot_of[i as usize] = k;
            if i == host {
                self.w8(P + 0xDA1C, k as u8);
                self.w8(P + 0xDA1D, k as u8);
            }
            self.w32(P + 0x454 + k * 4, i);
            let r = P + k * 0x50;
            if long_names {
                self.strncpy(r + 0x44, pl, 0x10);
            } else {
                self.copy(r + 0x44, pl, 0x11);
            }
            self.copy(r + 0x55, pl + 0x11, 0x31);
            let o = self.player_info(pl + 0x11);
            let (l80, l7c, l78) = (o[0] as i32, o[1] as i32, o[2] as i32);
            let mut v = l7c;
            if l7c == i32::MIN {
                v = if l80 < 0 { self.i(P + 0xD7B8) } else { 0x2C };
            }
            self.w32(r + 0x88, v as u32);
            self.w32(r + 0x8C, l80 as u32);
            self.w32(r + 0x90, l78 as u32);
            let (w70, b6e) = (o[4] & 0xFFFF, (o[4] >> 16) & 0xFF);
            if k == 0 {
                let ok = o[6] == 0
                    && o[7] == 0
                    && ((l80 == -1 && l78 == -1 && w70 == 0) || (l80 == 0x1D && l78 == 1 && w70 != 0));
                self.w8(P + 0x488, ok as u8);
            } else {
                let v = self.b(P + 0x488) & (b6e == 0) as u8;
                self.w8(P + 0x488, v);
            }
            k += 1;
        }
        if k == 0 {
            self.w8(P + 0xDA1C, 0);
            self.w8(P + 0xDA1D, 0);
        }
        let mut renum = [-1i8; 6];
        let mut next = 0i8;
        let ver7c0d40 = self.m.r32(0x007C_0D40);
        let mut j = 0u32;
        for t in 0..6u32 {
            let tm = TEAMS + t * 0xD7B;
            if self.b(tm + 0x124) == 0 {
                continue;
            }
            // R = P + 0x4A8 + j * 0xBB8 (the team record at GameInfo +0x450 + j * 0xBB8 is R - 0x18)
            let r = P + 0x4A8 + j * 0xBB8;
            self.w32(P + 0x4AE0 + j * 4, t);
            let mut owner = self.sb(tm);
            if owner >= 0 {
                owner = slot_of[owner as usize] as i8;
            }
            self.w8(r - 0x18, owner as u8);
            let grave = self.sb(tm + 0x126) as i32 + 1;
            self.w32(r, grave as u32);
            for e in 0..0x100u32 {
                self.copy(r + 4 + e * 3, tm + 0x67B + e * 4, 3);
            }
            self.copy(r + 0x304, tm + 0xA7B, 0x300);
            let al = self.sb(tm + 1);
            let num = if renum[al as usize] == -1 {
                renum[al as usize] = next;
                next += 1;
                next - 1
            } else {
                renum[al as usize]
            };
            self.w32(r + 0xA58, 0);
            let own = self.sb(tm);
            if own >= 0 && ver7c0d40 != 0 {
                let v = self.sb(PLAYERS + own as u32 * 0x78 + 0x77) as i32;
                self.w32(r + 0xA58, v as u32);
            }
            self.w8(r - 0x15, num as u8);
            let v = self.b(tm + 0x9A);
            self.w8(r - 0x16, v);
            let v = self.b(tm + 1);
            self.w8(r - 0x17, v);
            let v = self.b(tm + 2);
            self.w8(r - 0x13, v);
            for e in 0..0x100u32 {
                self.copy(r + 0x604 + e * 3, tm + 0x127 + e * 4, 3);
            }
            self.copy(r + 0x904, tm + 0x527, 0x154);
            if long_names {
                self.strncpy(r - 0x12, tm + 3, 0x10);
            } else {
                self.copy(r - 0x12, tm + 3, 0x11);
            }
            // the speech bank record (GameInfo +0xF486 + j * 0xC2): environment
            let energy = self.b(0x0088_DAF5) as i32;
            let hc = self.sb(tm + 0x99) as i32;
            for w in 0..8u32 {
                let wr = r + 0xA5F + w * 0x28;
                let hp = (hc * energy * 25) / 100 + energy;
                self.w16(wr - 3, hp as u16);
                if long_names {
                    self.strncpy(wr, tm + 0x9B + w * 0x11, 0x10);
                } else {
                    self.copy(wr, tm + 0x9B + w * 0x11, 0x11);
                }
                let v = self.b(0x0088_DAE6);
                self.w8(wr + 0x17, v);
                for o in (0x11..=0x16).chain(0x19..=0x1B).chain(0x1D..=0x24) {
                    self.w8(wr + o, 0);
                }
            }
            let v = self.b(tm + 0x98);
            self.w8(r + 0xB9C, v);
            j += 1;
        }
    }

    /// Replay__ProcessSchemeDefaults 0x4670F0 (ESI = P): the first alliance to play (+0xD7B2 =
    /// seed % alliances) and each alliance's first team (+0xD0FE + a * 0x11E), the seed (P +0xFCBC
    /// = 0x88D0B4) advanced by srand / rand for each
    fn process_scheme_defaults(&mut self) {
        let n = self.b(P + 0xD0FC) as u32;
        let seed = self.m.r32(P + 0xFCBC);
        self.srand(seed);
        let (a, b) = (self.rand(), self.rand());
        self.w32(P + 0xFCBC, b.wrapping_add(a.wrapping_mul(0x10000)));
        if n != 0 {
            self.w8(P + 0xD7B2, (seed % n) as u8);
        }
        for a in 0..n {
            let nt = self.b(P + 0x48C) as u32;
            if nt == 0 {
                continue;
            }
            let cnt = (0..nt).filter(|&j| self.m.r8(P + 0x493 + j * 3000) as u32 == a).count() as u32;
            if cnt != 0 {
                let s = self.m.r32(P + 0xFCBC);
                self.srand(s);
                let (x, y) = (self.rand(), self.rand());
                self.w32(P + 0xFCBC, y.wrapping_add(x.wrapping_mul(0x10000)));
                self.w8(P + 0xD0FE + a * 0x11E, (s % cnt) as u8);
            }
        }
    }

    /// Replay__ValidateTeamSetup 0x465E10 (P): the weapon delays (0x47 words from table 0x6ACD96
    /// {scheme index, kind}) into each alliance's block (+0xD18E + a * 0x11E), each alliance's
    /// ammo from the file's blocks (0x88CD56 + a * 0x90) plus the scheme's for its first team
    /// (stockpiling: each team), the room's ammo list (0x872448), team weapons (scheme +0x22: the
    /// team's special weapon from table 0x650F70); the weapon word +1
    fn validate_team_setup(&mut self) -> Result<(), Gap> {
        let ver = self.i(P + 0xD7B8);
        let hdr = self.m.r32(0x0088_DAD4);
        // a built-in scheme's settings (its SCHEMES resource 0x2743 + k by the table 0x4663C0,
        // after the version byte): for numbers 1, 2, 3, 6, 8, 9, 13..17
        let k = match hdr {
            1 => Some(0),
            2 => Some(1),
            3 => Some(2),
            6 => Some(6),
            8 => Some(0xA),
            9 => Some(9),
            0xD => Some(8),
            0xE => Some(7),
            0xF => Some(3),
            0x10 => Some(0xB),
            0x11 => Some(0xC),
            _ => None,
        };
        let res: Option<Vec<u8>> = match k {
            Some(k) => Some(self.schemes.get(&(0x2743 + k)).and_then(|d| d.get(5..)).map(|d| d.to_vec()).ok_or(Gap::Fn(0x0046_5E83))?),
            None => None,
        };
        let rb = |r: &[u8], o: u32| r.get(o as usize).copied().unwrap_or(0) as i8;
        let mut d = [0u16; 0x47];
        for i in 1..0x47u32 {
            let idx = self.b(0x006A_CD96 + i * 2) as u32;
            let kind = self.b(0x006A_CD97 + i * 2);
            let delay = |l: &mut Self| l.sb(0x0088_DB06 + idx * 4) as i16;
            let room = |l: &mut Self| -> i16 {
                for k in 0..0x16u32 {
                    if l.i(0x006A_9760 + k * 4) == i as i32 {
                        return l.m.r32(0x0087_2518 + k * 8) as i16;
                    }
                }
                0
            };
            let v: i16 = match kind {
                0 | 1 => delay(self),
                2 | 4 => 0,
                3 => if ver >= 0x5C { delay(self) } else { 0 },
                5 => if ver >= 0x1A4 { delay(self) } else { 0 },
                6 => if ver >= 0x5C { delay(self) } else { room(self) },
                7 => room(self),
                8 => self.sb(0x0088_DBBA + idx * 4) as i16,
                _ => return Err(Gap::Fn(0x0046_5ED8)),
            };
            d[i as usize] = if ver >= 0x196 && v < 0 { (v - 1) as u16 } else { v as u16 };
        }
        if ver < 0x35 {
            d[0x29] = 0;
        }
        // 0x465FE2: a built-in scheme's own delay (kind 3: +0x26, kind 8: +0xDA) when not 0,
        // unless the room lists the weapon with a value
        if let Some(r) = &res {
            for i in 1..=0x43u32 {
                let idx = self.b(0x006A_CD96 + i * 2) as u32;
                let o = match self.b(0x006A_CD97 + i * 2) {
                    3 => 0x26 + idx * 4,
                    8 => 0xDA + idx * 4,
                    _ => continue,
                };
                let v = rb(r, o);
                if v == 0 {
                    continue;
                }
                let listed = (0..0x16u32).find(|&k| self.i(0x006A_9760 + k * 4) == i as i32);
                if let Some(k) = listed {
                    if self.m.r32(0x0087_2514 + k * 8) != 0 {
                        continue;
                    }
                }
                d[i as usize] = v as i16 as u16;
            }
        }
        for a in 0..6u32 {
            for (k, &v) in d.iter().enumerate() {
                self.w16(P + 0xD18E + a * 0x11E + k as u32 * 2, v);
            }
        }
        let na = self.b(P + 0xD0FC) as u32;
        for a in 0..na {
            self.copy(P + 0xD100 + a * 0x11E, P + 0xF95E + a * 0x90, 0x8E);
        }
        let mut seen = [0i32; 6];
        let nt = self.b(P + 0x48C) as u32;
        for j in 0..nt {
            let e = P + 0x493 + j * 0xBB8;
            if self.b(e - 1) != 0 {
                continue;
            }
            let a = self.sb(e) as i32 as u32;
            let blk = P + 0xD100 + a.wrapping_mul(0x11E);
            let stock = self.b(0x0088_DAE8);
            if self.sb(P + 0xD99A) < 0 && stock == 0 {
                for k in 0..0x8E {
                    self.w8(blk + k, 0);
                }
            }
            if stock == 2 && self.m.r32(P + 0x38) != 0 {
                continue;
            }
            if self.b(P + 0xD99A) != 0 || seen[a as usize] == 0 {
                // weapons 1..=0x43 (the table walk ends at 0x6ACE1C): the crate-only utilities
                // 0x44..0x46 keep the file's value
                for i in 1..=0x43u32 {
                    let idx = self.b(0x006A_CD96 + i * 2) as u32;
                    let kind = self.b(0x006A_CD97 + i * 2);
                    let at = blk + i * 2;
                    let cur = self.m.r16(at);
                    match kind {
                        1 => {}
                        2 => self.w16(at, 0xFFFF),
                        8 => {
                            let s = self.sb(0x0088_DBB8 + idx * 4);
                            if s == 10 {
                                self.w16(at, 0xFFFF);
                            } else {
                                self.w16(at, cur.wrapping_add(s as i16 as u16));
                            }
                        }
                        _ => {
                            if cur != 0xFFFF {
                                let s = self.sb(0x0088_DB04 + idx * 4);
                                if s == 10 {
                                    self.w16(at, 0xFFFF);
                                } else {
                                    self.w16(at, (s as i16 as u16).wrapping_add(cur));
                                }
                            }
                        }
                    }
                }
                // 0x466222: a built-in scheme's own ammo on top (kind 3: +0x24, kind 8: +0xD8,
                // kind 1 for scheme 17: +0x24); 10 is infinite (-2)
                if let Some(r) = &res {
                    for i in 1..=0x43u32 {
                        let at = blk + i * 2;
                        let cur = self.m.r16(at);
                        if cur == 0xFFFF {
                            continue;
                        }
                        let idx = self.b(0x006A_CD96 + i * 2) as u32;
                        let o = match self.b(0x006A_CD97 + i * 2) {
                            1 if hdr == 0x11 => 0x24 + idx * 4,
                            3 => 0x24 + idx * 4,
                            8 => 0xD8 + idx * 4,
                            _ => continue,
                        };
                        let v = rb(r, o);
                        if v == 10 {
                            self.w16(at, 0xFFFE);
                        } else {
                            self.w16(at, (v as i16 as u16).wrapping_add(cur));
                        }
                    }
                }
                // the room's list {weapon, delta} to -1
                let mut li = 0x0087_2448u32;
                let mut w = self.i(li);
                while w >= 0 {
                    let at = P + (w as u32 + a * 0x8F + 0x6880) * 2;
                    let cur = self.m.r16(at);
                    li += 4;
                    if cur != 0xFFFF {
                        let dlt = self.i(li);
                        if dlt == -1 {
                            self.w16(at, 0xFFFF);
                        } else {
                            self.w16(at, (dlt as u16).wrapping_add(cur));
                        }
                    }
                    w = self.i(li + 4);
                    li += 4;
                }
            }
            if self.b(0x0088_DB02) == 1 {
                // FindCurrentTeamIndex 0x46A7D0: the present lobby team named as this one
                let name = e + 3;
                let found = (0..6u32).find(|&t| {
                    let tm = TEAMS + t * 0xD7B;
                    self.m.r8(tm + 0x124) != 0 && self.cstr_eq(tm + 3, name)
                });
                if let Some(t) = found {
                    let sw = self.sb(TEAMS + t * 0xD7B + 0x125) as i32;
                    let first = self.sb(P + 0xD0FE + a * 0x11E) as i32;
                    let ok = ver < 0x15 || self.sb(P + 0xD99A) < 0 || seen[a as usize] == first;
                    if ok && (sw as u32) < 8 {
                        let row = 0x0065_0F70 + sw as u32 * 12;
                        let add = if ver < -2 { self.m.r32(row) } else { self.m.r32(row + 4) } as u16;
                        let widx = self.m.r32(row + 8);
                        let at = P + 0xD100 + (widx.wrapping_add(a * 0x8F)) * 2;
                        let cur = self.m.r16(at);
                        self.w16(at, cur.wrapping_add(add));
                    }
                }
            }
            seen[a as usize] += 1;
        }
        let w = self.m.r32(P + 0x38).wrapping_add(1);
        self.w32(P + 0x38, w);
        Ok(())
    }

    fn cstr_eq(&mut self, a: u32, b: u32) -> bool {
        for k in 0.. {
            let (x, y) = (self.m.r8(a + k), self.m.r8(b + k));
            if x != y {
                return false;
            }
            if x == 0 {
                return true;
            }
        }
        true
    }

    /// CGameInfo::sub_45D540 (EAX = a game version): its era 0..8
    fn version_era(v: i32) -> u32 {
        match v {
            0x1D => 1,
            0x39 => 2,
            0x94 => 3,
            0x96 => 4,
            0x98 => 5,
            0xA5 => 6,
            0x162 => 7,
            0x1BE | 0x1BF => 8,
            _ => 0,
        }
    }

    /// CGameInfo::ConvertScheme 0x45D640 (P): the scheme (0x88DAE0) into GameInfo's options and
    /// weapon records, then SetAmmo 0x45FE40. The time / version override (0x88E458 / 0x88E464:
    /// command line options, zero by default) as WA has it
    fn convert_scheme(&mut self, g: &WaGame) -> Result<(), Gap> {
        self.w8(P + 0xD9F3, 0);
        self.w8(P + 0xD9F2, 0);
        let (mut lo, mut hi) = (self.m.r32(0x0088_E458), self.m.r32(0x0088_E45C));
        'era: {
            if lo == 0 && hi == 0 {
                self.w8(P + 0xD9F1, 0);
                break 'era;
            }
            let dl = self.b(P + 0xDB48);
            let era = if dl == 0 {
                0
            } else if self.b(P + 0x40) == 0 {
                let v = self.i(P + 0xDB58);
                if v != -1 {
                    Self::version_era(v)
                } else {
                    let ver = self.i(P + 0xD7B8);
                    if (ver.wrapping_sub(0x48) as u32) <= 4 { 1 } else if ver == 0x52 { 2 } else { 0 }
                }
            } else {
                let h = self.sb(P + 0xDA1D);
                if h < 0 { 0 } else {
                    let v = self.i(P + h as i32 as u32 * 0x50 + 0x8C);
                    Self::version_era(v)
                }
            };
            if lo == 1 && hi == 0 && era != 0 && dl != 0 && self.m.r32(P + 0xEF74) != 0 {
                // the first observer's time (the deque at P +0xEF64)
                lo = g.observers.first().map(|o| o.0).unwrap_or(0);
                hi = 0;
            }
            let t = (hi as u64) << 32 | lo as u64;
            let hi_neg = (hi as i32) < 0;
            let ver = self.i(P + 0xD7B8);
            // (table version, era byte); None: the default (era 0)
            let pick = |th: &[(u64, u8)], last: u8, below: Option<u8>| -> Option<u8> {
                if hi_neg {
                    return below;
                }
                for &(x, v) in th {
                    if t < x {
                        return Some(v);
                    }
                }
                Some(last)
            };
            let (top, v) = match era {
                1 => (0x4C, Some(1)),
                2 => (0x52, Some(2)),
                3 => {
                    self.w8(P + 0xD9F3, 1);
                    (0x97, Some((ver == 0x52) as u8 + 1))
                }
                4 => {
                    self.w8(P + 0xD9F3, 1);
                    (0x98, Some((ver > 0x51) as u8 + 1))
                }
                5 => {
                    if hi_neg || t < 0x4CD5_871A {
                        (0, None)
                    } else if t <= 0x4CD6_7226 {
                        self.w8(P + 0xD9F1, 3);
                        break 'era;
                    } else {
                        (0x9F, pick(&[(0x4CDC_1901, 4), (0x4CDC_4A6B, 5), (0x4CDC_5C87, 6), (0x4CDC_9407, 7), (0x4CDD_B6A8, 8), (0x4CE0_604A, 9), (0x4CE1_EB37, 10)], 0xB, None))
                    }
                }
                6 => {
                    if hi_neg || t < 0x4CE2_D6EE {
                        (0, None)
                    } else {
                        (0xA7, pick(&[(0x4CE4_4835, 0xC), (0x4D1E_334C, 0xD), (0x4D1E_334D, 0xE), (0x4D1F_A4DF, 0xF), (0x4D23_B85B, 0x10), (0x4D64_1EC8, 0x11), (0x4DFC_6CEE, 0x12), (0x4DFD_1C6D, 0x13), (0x4E04_EF75, 0x14), (0x4E29_CCC0, 0x15), (0x4F4B_A48F, 0x16), (0x5079_B5C9, 0x17)], 0x18, None))
                    }
                }
                7 => {
                    if hi_neg || t < 0x50ED_40B8 {
                        (0, None)
                    } else {
                        (0xFB, pick(&[(0x50ED_650D, 0x19), (0x50EE_AA61, 0x1A), (0x50EE_DF6B, 0x1B), (0x50F2_F2EC, 0x1C), (0x50F3_F043, 0x1D), (0x50F4_1866, 0x1E), (0x50F4_8C78, 0x1F), (0x50F4_8E26, 0x20)], 0x21, None))
                    }
                }
                8 => {
                    if hi_neg || t < 0x5148_8EE1 {
                        (0, None)
                    } else {
                        (300, Some(if t < 0x520D_2139 { 0x21 } else { 0x22 }))
                    }
                }
                _ => (0, None),
            };
            let Some(v) = v else {
                self.w8(P + 0xD9F1, 0);
                break 'era;
            };
            self.w8(P + 0xD9F1, v);
            let sv = self.b(0x0088_DBE3) as u32;
            if era < 8 {
                if sv == 0 {
                    self.w8(P + 0xD9F2, 0);
                } else {
                    self.w32(P + 0xD7B8, if sv > top { top } else { sv });
                    self.w8(P + 0xD9F2, 1);
                }
            } else {
                let lv = (self.b(0x0088_DBBB) as u32) << 8 | sv;
                if lv.wrapping_sub(1) > top - 1 {
                    self.w8(P + 0xD9F2, 0);
                } else {
                    self.w32(P + 0xD7B8, lv);
                    self.w8(P + 0xD9F2, 1);
                }
            }
        }
        // the cheat override 0x88E464
        let v = if self.m.r32(0x0088_E464) == 0 || self.b(P + 0xDB48) == 0 {
            0
        } else if self.b(P + 0x40) == 0 {
            (self.i(P + 0xDB58) == 0xA5) as u8
        } else {
            let h = self.sb(P + 0xDA1D);
            if h < 0 { 0 } else { (self.i(P + h as i32 as u32 * 0x50 + 0x8C) == 0xA5) as u8 }
        };
        self.w8(P + 0xD9F0, v);
        // the weapon power tables
        let ver = self.i(P + 0xD7B8);
        let (t11, t13, t1c, t18) = if ver == 0x1D {
            (0x006A_A630, 0x006A_A630, 0x006A_A638, 0x006A_A640)
        } else {
            let src = match ver {
                0x22 => Some(0x006A_A6C0),
                0x29 => Some(0x006A_A740),
                0x2A => Some(0x006A_A7C0),
                _ => None,
            };
            match src {
                Some(s) => self.copy(0x006A_CCB4, s, 0x7B),
                None => {
                    for k in 0..0x7B {
                        self.w8(0x006A_CCB4 + k, 0);
                    }
                }
            }
            (0x006A_CCA0, 0x006A_CCA5, 0x006A_CCAA, 0x006A_CCAF)
        };
        let c8 = self.b(0x0088_DB07);
        if self.b(0x0088_DB02) != 0 {
            // team weapons: their scheme entries (0x88DB80..)
            for (a, v) in [
                (0x0088_DB99, 2), (0x0088_DB98, 0), (0x0088_DB9A, 7), (0x0088_DB9B, 1),
                (0x0088_DB8D, 2), (0x0088_DB8C, 0), (0x0088_DB8E, 4), (0x0088_DB8F, 1),
                (0x0088_DB95, 2), (0x0088_DB94, 0), (0x0088_DB96, 1), (0x0088_DB97, 1),
                (0x0088_DB91, 2), (0x0088_DB90, 0), (0x0088_DB92, 1), (0x0088_DB93, 1),
                (0x0088_DB81, 2), (0x0088_DB80, 0), (0x0088_DB82, 1), (0x0088_DB83, 1),
                (0x0088_DB85, 2), (0x0088_DB84, 0), (0x0088_DB86, 2), (0x0088_DB87, 1),
                (0x0088_DB89, 2), (0x0088_DB88, 0), (0x0088_DB8A, 1), (0x0088_DB8B, 1),
                (0x0088_DB9D, 3), (0x0088_DB9C, 0), (0x0088_DB9E, 0), (0x0088_DB9F, 1),
            ] {
                self.w8(a, v);
            }
            if ver < -2 {
                self.w8(0x0088_DB96, 2);
                self.w8(0x0088_DB92, 2);
                self.w8(0x0088_DB86, 0);
                self.w8(0x0088_DB9D, 2);
            }
        }
        let _ = (t13, t1c, t18);
        let v = 1; self.w8(P + 0xd7cd, v as u8);
        let v = 1; self.w8(P + 0xd7ce, v as u8);
        let v = (c8 as u32).wrapping_mul(20); self.w8(P + 0xd7cc, v as u8);
        let v = self.b(0x88DAE1) as u32; self.w8(P + 0xd7cf, v as u8);
        let v = self.pw(t11, 0x88DB05, 0x32); self.w8(P + 0xd7d0, v as u8);
        let v = self.pw(t11, 0x88DB05, 100); self.w8(P + 0xd7d1, v as u8);
        let v = 0; self.w8(P + 0xd7d2, v as u8);
        let v = 100; self.w8(P + 0xd7d3, v as u8);
        let v = (self.b(0x88DB0B) as u32).wrapping_mul(20); self.w8(P + 0xd7d4, v as u8);
        let v = 1; self.w8(P + 0xd7d5, v as u8);
        let v = 0; self.w8(P + 0xd7d6, v as u8);
        let v = self.b(0x88DAE1) as u32; self.w8(P + 0xd7d7, v as u8);
        let v = self.pw(t11, 0x88DB09, 0x32); self.w8(P + 0xd7d8, v as u8);
        let v = self.pw(t11, 0x88DB09, 100); self.w8(P + 0xd7d9, v as u8);
        let v = self.pw(t11, 0x88DB09, 5); self.w8(P + 0xd7da, v as u8);
        let v = 500; self.w16(P + 0xd7dc, v as u16);
        let v = 0xdac; self.w16(P + 0xd7de, v as u16);
        let v = (self.b(0x88DB0F) as u32).wrapping_mul(20); self.w8(P + 0xd7e0, v as u8);
        let v = 1; self.w8(P + 0xd7e1, v as u8);
        let v = 1; self.w8(P + 0xd7e2, v as u8);
        let v = self.b(0x88DAE1) as u32; self.w8(P + 0xd7e3, v as u8);
        let v = self.pw(t11, 0x88DB0D, 0xf); self.w8(P + 0xd7e4, v as u8);
        let v = 0; self.w8(P + 0xd7e5, v as u8);
        let v = 0; self.w8(P + 0xd7e6, v as u8);
        let v = 0; self.w8(P + 0xd7e7, v as u8);
        let v = self.pw(t13, 0x88DB0D, 5); self.w8(P + 0xd7e8, v as u8);
        let v = self.pw(t11, 0x88DB0D, 0x14); self.w16(P + 0xd7ea, v as u16);
        let v = self.pw(t11, 0x88DB0D, 0x28); self.w8(P + 0xd7ec, v as u8);
        let v = self.pw(t11, 0x88DB0D, 0xf); self.w8(P + 0xd7ed, v as u8);
        let v = (self.b(0x88DB87) as u32).wrapping_mul(20); self.w8(P + 0xd7ee, v as u8);
        let v = 1; self.w8(P + 0xd7ef, v as u8);
        let v = 0; self.w8(P + 0xd7f0, v as u8);
        let v = self.b(0x88DAE1) as u32; self.w8(P + 0xd7f1, v as u8);
        let v = self.pw(t11, 0x88DB85, 0x4b); self.w8(P + 0xd7f2, v as u8);
        let v = self.pw(t11, 0x88DB85, 100); self.w8(P + 0xd7f3, v as u8);
        let v = self.pw(t11, 0x88DB85, 0x19); self.w8(P + 0xd7f4, v as u8);
        let v = 0x1f9; self.w16(P + 0xd7f6, v as u16);
        let v = 0x11bc; self.w16(P + 0xd7f8, v as u16);
        let v = (self.b(0x88DB13) as u32).wrapping_mul(20); self.w8(P + 0xd7fa, v as u8);
        let v = 3; self.w8(P + 0xd7fb, v as u8);
        let v = 1; self.w8(P + 0xd7fc, v as u8);
        let v = self.b(0x88DAE1) as u32; self.w8(P + 0xd7fd, v as u8);
        let v = self.pw(t11, 0x88DB11, 0x32); self.w8(P + 0xd7fe, v as u8);
        let v = self.pw(t11, 0x88DB11, 100); self.w8(P + 0xd7ff, v as u8);
        let v = self.pw(t11, 0x88DB11, 10); self.w8(P + 0xd800, v as u8);
        let v = 0; self.w8(P + 0xd802, v as u8);
        let v = 0; self.w8(P + 0xd801, v as u8);
        if self.b(0x0088_DAFE) != 0 {
        let v = 0x50; self.w8(P + 0xd7fe, v as u8);
        let v = 0x96; self.w8(P + 0xd7ff, v as u8);
        let v = 0x1e; self.w8(P + 0xd800, v as u8);
        }
        let v = (self.b(0x88DB17) as u32).wrapping_mul(20); self.w8(P + 0xd804, v as u8);
        let v = 3; self.w8(P + 0xd805, v as u8);
        let v = 1; self.w8(P + 0xd806, v as u8);
        let v = self.b(0x88DAE1) as u32; self.w8(P + 0xd807, v as u8);
        let k = if self.i(P + 0xD7B8) < -2 { 0xF } else { 10 };
        let iv = { let i = self.sb(0x0088_DB15) as i32; self.b(t11.wrapping_add(i as u32)) as u32 } * k;
        self.w8(P + 0xD808, (iv * 2 / 100) as u8);
        let v = 0; self.w8(P + 0xd809, v as u8);
        let v = 0; self.w8(P + 0xd80a, v as u8);
        if self.i(P + 0xD7B8) < -2 {
        let v = self.pw(t11, 0x88DB15, 100); self.w8(P + 0xd809, v as u8);
        let v = self.pw(t11, 0x88DB15, 10); self.w8(P + 0xd80a, v as u8);
        }
        let v = 0; self.w8(P + 0xd80c, v as u8);
        let v = self.pw(t13, 0x88DB15, 5); self.w8(P + 0xd80e, v as u8);
        let v = self.pw(t11, 0x88DB15, 0x1e); self.w16(P + 0xd810, v as u16);
        let v = self.pw(t11, 0x88DB15, 0x2d); self.w8(P + 0xd812, v as u8);
        let k = if self.i(P + 0xD7B8) < -2 { 0xF } else { 10 };
        let iv = { let i = self.sb(0x0088_DB15) as i32; self.b(t11.wrapping_add(i as u32)) as u32 } * k;
        self.w8(P + 0xD813, (iv * 2 / 100) as u8);
        let v = 0; self.w8(P + 0xd80b, v as u8);
        if self.b(0x0088_DAFE) != 0 {
        let v = 0x32; self.w8(P + 0xd808, v as u8);
        let v = 0x96; self.w8(P + 0xd809, v as u8);
        let v = 0x1e; self.w8(P + 0xd80a, v as u8);
        let v = 0; self.w8(P + 0xd80c, v as u8);
        let v = 8; self.w8(P + 0xd80e, v as u8);
        let v = 0x32; self.w16(P + 0xd810, v as u16);
        let v = 0x1e; self.w8(P + 0xd812, v as u8);
        let v = 0x32; self.w8(P + 0xd813, v as u8);
        }
        let c8 = self.b(0x88DB23);
        let v = 1; self.w8(P + 0xd815, v as u8);
        let v = 0; self.w8(P + 0xd816, v as u8);
        let v = (c8 as u32).wrapping_mul(20); self.w8(P + 0xd814, v as u8);
        let v = self.b(0x88DAE1) as u32; self.w8(P + 0xd817, v as u8);
        let v = self.pw(t11, 0x88DB21, 0x4b); self.w8(P + 0xd818, v as u8);
        let v = self.pw(t11, 0x88DB21, 100); self.w8(P + 0xd819, v as u8);
        let v = self.pw(t11, 0x88DB21, 0x32); self.w8(P + 0xd81a, v as u8);
        let v = 0; self.w8(P + 0xd81c, v as u8);
        let v = self.pw(t13, 0x88DB21, 5); self.w8(P + 0xd81e, v as u8);
        let v = self.pw(t11, 0x88DB21, 0x2d); self.w16(P + 0xd820, v as u16);
        let v = self.pw(t11, 0x88DB21, 0x19); self.w8(P + 0xd822, v as u8);
        let v = self.pw(t11, 0x88DB21, 0x4b); self.w8(P + 0xd823, v as u8);
        let v = 0; self.w8(P + 0xd81b, v as u8);
        if self.b(0x0088_DB00) != 0 {
        let v = 100; self.w8(P + 0xd818, v as u8);
        let v = 200; self.w8(P + 0xd819, v as u8);
        let v = 0x32; self.w8(P + 0xd81a, v as u8);
        let v = 8; self.w8(P + 0xd81e, v as u8);
        let v = 0x46; self.w16(P + 0xd820, v as u16);
        let v = 10; self.w8(P + 0xd822, v as u8);
        let v = 100; self.w8(P + 0xd823, v as u8);
        }
        let v = 0; self.w32(P + 0xd824, v as u32);
        let v = 0; self.w32(P + 0xd828, v as u32);
        let v = 0; self.w32(P + 0xd82c, v as u32);
        let v = 0; self.w32(P + 0xd830, v as u32);
        let v = 0; self.w16(P + 0xd834, v as u16);
        let v = (self.b(0x88DB2B) as u32).wrapping_mul(20); self.w8(P + 0xd836, v as u8);
        let v = 1; self.w8(P + 0xd837, v as u8);
        let v = 1; self.w8(P + 0xd838, v as u8);
        let v = self.b(0x88DAE1) as u32; self.w8(P + 0xd839, v as u8);
        let v = self.pw(t11, 0x88DB29, 0x19); self.w8(P + 0xd83a, v as u8);
        let v = self.pw(t11, 0x88DB29, 100); self.w8(P + 0xd83b, v as u8);
        let v = self.pw(t11, 0x88DB29, 5); self.w8(P + 0xd83c, v as u8);
        let v = 1; self.w8(P + 0xd83d, v as u8);
        let v = 0; self.w8(P + 0xd83e, v as u8);
        if self.b(0x0088_DAFF) != 0 {
        let v = 0x28; self.w8(P + 0xd83a, v as u8);
        let v = 0x96; self.w8(P + 0xd83b, v as u8);
        let v = 0xf; self.w8(P + 0xd83c, v as u8);
        let v = 2; self.w8(P + 0xd83d, v as u8);
        let v = 0; self.w8(P + 0xd83e, v as u8);
        }
        let c8 = self.b(0x88DB27);
        let v = 1; self.w8(P + 0xd840, v as u8);
        let v = 1; self.w8(P + 0xd841, v as u8);
        let v = (c8 as u32).wrapping_mul(20); self.w8(P + 0xd83f, v as u8);
        let v = self.b(0x88DAE1) as u32; self.w8(P + 0xd842, v as u8);
        let v = self.pw(t11, 0x88DB25, 5); self.w8(P + 0xd843, v as u8);
        let v = self.pw(t11, 0x88DB25, 0x32); self.w8(P + 0xd844, v as u8);
        let v = self.pw(t11, 0x88DB25, 5); self.w8(P + 0xd845, v as u8);
        let v = 6; self.w8(P + 0xd846, v as u8);
        let v = self.pw(t11, 0x88DB25, 10); self.w8(P + 0xd847, v as u8);
        let v = (self.b(0x88DB2F) as u32).wrapping_mul(20); self.w8(P + 0xd848, v as u8);
        let v = 1; self.w8(P + 0xd849, v as u8);
        let v = 1; self.w8(P + 0xd84a, v as u8);
        let v = self.b(0x88DAE1) as u32; self.w8(P + 0xd84b, v as u8);
        let v = self.pw(t11, 0x88DB2D, 5); self.w8(P + 0xd84c, v as u8);
        let v = self.pw(t11, 0x88DB2D, 100); self.w8(P + 0xd84d, v as u8);
        let v = self.pw(t11, 0x88DB2D, 5); self.w8(P + 0xd84e, v as u8);
        let v = 10; self.w8(P + 0xd84f, v as u8);
        let v = self.pw(t11, 0x88DB2D, 0xf); self.w8(P + 0xd850, v as u8);
        let v = (self.b(0x88DB33) as u32).wrapping_mul(20); self.w8(P + 0xd851, v as u8);
        let v = 1; self.w8(P + 0xd852, v as u8);
        let v = 0; self.w8(P + 0xd853, v as u8);
        let v = self.b(0x88DAE1) as u32; self.w8(P + 0xd854, v as u8);
        let v = self.pw(t11, 0x88DB31, 5); self.w8(P + 0xd855, v as u8);
        let v = self.pw(t11, 0x88DB31, 100); self.w8(P + 0xd856, v as u8);
        let v = self.pw(t11, 0x88DB31, 0x14); self.w8(P + 0xd857, v as u8);
        let v = 0x14; self.w8(P + 0xd858, v as u8);
        let v = self.pw(t11, 0x88DB31, 0x19); self.w8(P + 0xd859, v as u8);
        let v = (self.b(0x88DB47) as u32).wrapping_mul(20); self.w8(P + 0xd85a, v as u8);
        let v = 1; self.w8(P + 0xd85b, v as u8);
        let v = 1; self.w8(P + 0xd85c, v as u8);
        let v = self.b(0x88DAE1) as u32; self.w8(P + 0xd85d, v as u8);
        let v = self.pw(t11, 0x88DB45, 0x4b); self.w8(P + 0xd85e, v as u8);
        let v = self.pw(t11, 0x88DB45, 0x1e); self.w8(P + 0xd85f, v as u8);
        let v = self.pw(t11, 0x88DB45, 0x1e); self.w8(P + 0xd860, v as u8);
        let v = 100; self.w8(P + 0xd861, v as u8);
        let v = (self.b(0x88DB4B) as u32).wrapping_mul(20); self.w8(P + 0xd862, v as u8);
        let v = 1; self.w8(P + 0xd863, v as u8);
        let v = 0; self.w8(P + 0xd864, v as u8);
        let v = self.b(0x88DAE1) as u32; self.w8(P + 0xd865, v as u8);
        let v = self.pw(t11, 0x88DB49, 0x4b); self.w8(P + 0xd866, v as u8);
        let v = self.pw(t11, 0x88DB49, 0x3c); self.w8(P + 0xd867, v as u8);
        let v = self.pw(t11, 0x88DB49, 0x1e); self.w8(P + 0xd868, v as u8);
        let v = 700; self.w16(P + 0xd86a, v as u16);
        let v = (self.b(0x88DB4F) as u32).wrapping_mul(20); self.w8(P + 0xd86c, v as u8);
        let v = 1; self.w8(P + 0xd86d, v as u8);
        let v = 0; self.w8(P + 0xd86e, v as u8);
        let v = self.b(0x88DAE1) as u32; self.w8(P + 0xd86f, v as u8);
        let v = self.pw(t11, 0x88DB4D, 100); self.w8(P + 0xd870, v as u8);
        let v = self.pw(t11, 0x88DB4D, 0x1e); self.w8(P + 0xd871, v as u8);
        let v = self.pw(t11, 0x88DB4D, 0x1e); self.w8(P + 0xd872, v as u8);
        let v = 500; self.w16(P + 0xd874, v as u16);
        let v = 0x1e; self.w8(P + 0xd876, v as u8);
        let v = (self.b(0x88DB53) as u32).wrapping_mul(20); self.w8(P + 0xd878, v as u8);
        let v = 1; self.w8(P + 0xd879, v as u8);
        let v = 0; self.w8(P + 0xd87a, v as u8);
        let v = self.b(0x88DAE1) as u32; self.w8(P + 0xd87b, v as u8);
        let v = self.pw(t11, 0x88DB51, 0x1e); self.w8(P + 0xd87c, v as u8);
        let v = self.pw(t11, 0x88DB51, 0x2d); self.w8(P + 0xd87d, v as u8);
        let v = 0; self.w8(P + 0xd87e, v as u8);
        let v = (self.b(0x88DB77) as u32).wrapping_mul(20); self.w8(P + 0xd87f, v as u8);
        let v = 1; self.w8(P + 0xd880, v as u8);
        let v = 0; self.w8(P + 0xd881, v as u8);
        let v = 5; self.w8(P + 0xd882, v as u8);
        let v = self.pw(t11, 0x88DB75, 0x4b); self.w8(P + 0xd883, v as u8);
        let v = self.pw(t11, 0x88DB75, 100); self.w8(P + 0xd884, v as u8);
        let v = self.pw(t11, 0x88DB75, 0x32); self.w8(P + 0xd885, v as u8);
        let v = 5; self.w8(P + 0xd886, v as u8);
        let v = (self.b(0x88DB43) as u32).wrapping_mul(20); self.w8(P + 0xd887, v as u8);
        let v = 1; self.w8(P + 0xd888, v as u8);
        let v = 0; self.w8(P + 0xd889, v as u8);
        let v = 5; self.w8(P + 0xd88a, v as u8);
        let v = self.pw(t11, 0x88DB41, 0x32); self.w8(P + 0xd88b, v as u8);
        let v = self.pw(t11, 0x88DB41, 100); self.w8(P + 0xd88c, v as u8);
        let v = self.pw(t11, 0x88DB41, 0x32); self.w8(P + 0xd88d, v as u8);
        let v = 4; self.w8(P + 0xd88e, v as u8);
        let v = (self.b(0x88DB7B) as u32).wrapping_mul(20); self.w8(P + 0xd88f, v as u8);
        let v = 1; self.w8(P + 0xd890, v as u8);
        let v = 0; self.w8(P + 0xd891, v as u8);
        let v = self.b(0x88DAE1) as u32; self.w8(P + 0xd892, v as u8);
        let v = self.pw(t11, 0x88DB79, 0x4b); self.w8(P + 0xd893, v as u8);
        let v = self.pw(t11, 0x88DB79, 100); self.w8(P + 0xd894, v as u8);
        let v = self.pw(t11, 0x88DB79, 0x32); self.w8(P + 0xd895, v as u8);
        let v = 0x14; self.w8(P + 0xd896, v as u8);
        let v = (self.b(0x88DB9B) as u32).wrapping_mul(20); self.w8(P + 0xd897, v as u8);
        let v = 1; self.w8(P + 0xd898, v as u8);
        let v = 1; self.w8(P + 0xd899, v as u8);
        let v = self.b(0x88DAE1) as u32; self.w8(P + 0xd89a, v as u8);
        let v = self.pw(t11, 0x88DB99, 0x4b); self.w8(P + 0xd89b, v as u8);
        let v = self.pw(t11, 0x88DB99, 100); self.w8(P + 0xd89c, v as u8);
        let v = self.pw(t11, 0x88DB99, 0x32); self.w8(P + 0xd89d, v as u8);
        let v = 0x14; self.w8(P + 0xd89e, v as u8);
        let v = (self.b(0x88DB3B) as u32).wrapping_mul(20); self.w8(P + 0xd89f, v as u8);
        let v = 1; self.w8(P + 0xd8a0, v as u8);
        let v = 0; self.w8(P + 0xd8a1, v as u8);
        let v = self.b(0x88DAE1) as u32; self.w8(P + 0xd8a2, v as u8);
        let v = self.pw(t11, 0x88DB39, 0x1e); self.w8(P + 0xd8a3, v as u8);
        let v = self.pw(t11, 0x88DB39, 0x73); self.w8(P + 0xd8a4, v as u8);
        let v = self.pw(t11, 0x88DB39, 0x32); self.w8(P + 0xd8a5, v as u8);
        let v = self.pw(t13, 0x88DB39, 5); self.w8(P + 0xd8a6, v as u8);
        let v = 0; self.w32(P + 0xd8a8, v as u32);
        let v = 0; self.w32(P + 0xd8ac, v as u32);
        let v = 0; self.w32(P + 0xd8b0, v as u32);
        let v = (self.b(0x88DB3F) as u32).wrapping_mul(20); self.w8(P + 0xd8b4, v as u8);
        let v = 1; self.w8(P + 0xd8b5, v as u8);
        let v = 0; self.w8(P + 0xd8b6, v as u8);
        let v = self.b(0x88DAE1) as u32; self.w8(P + 0xd8b7, v as u8);
        let v = self.pw(t11, 0x88DB3D, 0xf); self.w8(P + 0xd8b8, v as u8);
        let v = self.pw(t11, 0x88DB3D, 0x28); self.w8(P + 0xd8b9, v as u8);
        let v = 0; self.w8(P + 0xd8ba, v as u8);
        let v = self.pw(t13, 0x88DB3D, 5); self.w8(P + 0xd8bb, v as u8);
        let v = self.pw(t11, 0x88DB3D, 0x3c); self.w8(P + 0xd8bc, v as u8);
        let v = 0x7d; self.w8(P + 0xd8bd, v as u8);
        let v = 0x96; self.w8(P + 0xd8be, v as u8);
        let v = (self.b(0x88DB5B) as u32).wrapping_mul(20); self.w8(P + 0xd8c0, v as u8);
        let v = 3; self.w8(P + 0xd8c1, v as u8);
        let v = 1; self.w8(P + 0xd8c2, v as u8);
        let v = self.b(0x88DAE1) as u32; self.w8(P + 0xd8c3, v as u8);
        let v = self.pw(t11, 0x88DB59, 0x1e); self.w8(P + 0xd8c4, v as u8);
        let v = self.pw(t11, 0x88DB59, 0xf); self.w8(P + 0xd8c5, v as u8);
        let v = self.pw(t11, 0x88DB59, 0xf); self.w8(P + 0xd8c6, v as u8);
        let v = 5000; self.w16(P + 0xd8c8, v as u16);
        let v = (self.b(0x88DB5F) as u32).wrapping_mul(20); self.w8(P + 0xd8ca, v as u8);
        let v = 1; self.w8(P + 0xd8cb, v as u8);
        let v = 1; self.w8(P + 0xd8cc, v as u8);
        let v = 0xff; self.w8(P + 0xd8cd, v as u8);
        let v = self.pw(t11, 0x88DB5D, 0x1e); self.w8(P + 0xd8ce, v as u8);
        let v = self.pw(t11, 0x88DB5D, 0x3c); self.w8(P + 0xd8cf, v as u8);
        let v = self.pw(t11, 0x88DB5D, 0xf); self.w8(P + 0xd8d0, v as u8);
        let v = 5000; self.w16(P + 0xd8d2, v as u16);
        let v = (self.b(0x88DB63) as u32).wrapping_mul(20); self.w8(P + 0xd8d4, v as u8);
        let v = 3; self.w8(P + 0xd8d5, v as u8);
        let v = 0; self.w8(P + 0xd8d6, v as u8);
        let v = self.b(0x88DAE1) as u32; self.w8(P + 0xd8d7, v as u8);
        let v = ((self.sb(0x0088_DB61) as i16).wrapping_add(1)).wrapping_mul(200) as u16; self.w16(P + 0xD990, v);
        let v = (self.b(0x88DB7F) as u32).wrapping_mul(20); self.w8(P + 0xd8d8, v as u8);
        let v = 1; self.w8(P + 0xd8d9, v as u8);
        let v = 0; self.w8(P + 0xd8da, v as u8);
        let v = self.b(0x88DAE1) as u32; self.w8(P + 0xd8db, v as u8);
        let v = self.pw(t11, 0x88DB7D, 0x7d); self.w8(P + 0xd8dc, v as u8);
        let v = self.pw(t11, 0x88DB7D, 0x1e); self.w8(P + 0xd8dd, v as u8);
        let v = (self.b(0x88DB67) as u32).wrapping_mul(20); self.w8(P + 0xd8de, v as u8);
        let v = 3; self.w8(P + 0xd8df, v as u8);
        let v = 1; self.w8(P + 0xd8e0, v as u8);
        let v = 0; self.w8(P + 0xd8e1, v as u8);
        let (u1, u9, b2) = match self.b(0x0088_DB65) { 0 => (0u8, 0x46u8, 2u8), 1 => (1, 0x50, 2), 2 => (1, 0x5A, 1), 3 => (3, 100, 1), _ => (0xFF, 0x6E, 1) };
        self.w8(P + 0xD8E2, u1);
        self.w8(P + 0xD8E3, u9);
        let v = if self.b(0x0088_DC16) != 0 { 0 } else { b2 }; self.w8(P + 0xD8E4, v);
        let v = (self.b(0x88DB6F) as u32).wrapping_mul(20); self.w8(P + 0xd8e5, v as u8);
        let v = 1; self.w8(P + 0xd8e6, v as u8);
        let v = 0; self.w8(P + 0xd8e7, v as u8);
        let v = 0; self.w8(P + 0xd8e8, v as u8);
        let v = (self.b(0x88DB6B) as u32).wrapping_mul(20); self.w8(P + 0xd8e9, v as u8);
        let v = 1; self.w8(P + 0xd8ea, v as u8);
        let v = 0; self.w8(P + 0xd8eb, v as u8);
        let v = 0; self.w8(P + 0xd8ec, v as u8);
        let v = 100; self.w8(P + 0xd8ed, v as u8);
        let v = (self.b(0x88DB73) as u32).wrapping_mul(20); self.w8(P + 0xd8ee, v as u8);
        let v = 1; self.w8(P + 0xd8ef, v as u8);
        let v = 0; self.w8(P + 0xd8f0, v as u8);
        let v = 0xff; self.w8(P + 0xd8f1, v as u8);
        let v = (self.b(0x88DB8F) as u32).wrapping_mul(20); self.w8(P + 0xd8f2, v as u8);
        let v = 1; self.w8(P + 0xd8f3, v as u8);
        let v = 0; self.w8(P + 0xd8f4, v as u8);
        let v = self.b(0x88DAE1) as u32; self.w8(P + 0xd8f5, v as u8);
        let i5 = { let x = self.sb(0x0088_DB8D); if x < 3 { x as i32 } else { 2 } };
        let v = self.b(t11.wrapping_add(i5 as u32)) as u32 * 100 / 100; self.w8(P + 0xD8F6, v as u8);
        let v = self.pw(t11, 0x88DB8D, 0x7d); self.w8(P + 0xd8f7, v as u8);
        let v = self.pw(t11, 0x88DB8D, 0x4b); self.w8(P + 0xd8f8, v as u8);
        let v = 0; self.w8(P + 0xd8fa, v as u8);
        let v = 3; self.w8(P + 0xd8f9, v as u8);
        let v = (self.b(0x88DB1F) as u32).wrapping_mul(20); self.w8(P + 0xd8fb, v as u8);
        let v = 2; self.w8(P + 0xd8fc, v as u8);
        let v = 1; self.w8(P + 0xd8fd, v as u8);
        let v = self.b(0x88DAE1) as u32; self.w8(P + 0xd8fe, v as u8);
        let v = self.pw(t11, 0x88DB1D, 0xf); self.w8(P + 0xd8ff, v as u8);
        let v = self.pw(t11, 0x88DB1D, 0x4b); self.w8(P + 0xd900, v as u8);
        let v = 0; self.w8(P + 0xd901, v as u8);
        let v = self.pw(t11, 0x88DB1D, 0x28); self.w8(P + 0xd902, v as u8);
        let v = self.pw(t11, 0x88DB1D, 0x50); self.w8(P + 0xd903, v as u8);
        let v = self.pw(t11, 0x88DB1D, 100); self.w8(P + 0xd904, v as u8);
        let v = (self.b(0x88DB8B) as u32).wrapping_mul(20); self.w8(P + 0xd905, v as u8);
        let v = 3; self.w8(P + 0xd906, v as u8);
        let v = 0; self.w8(P + 0xd907, v as u8);
        let v = self.b(0x88DAE1) as u32; self.w8(P + 0xd908, v as u8);
        let v = self.pw(t11, 0x88DB89, 0x4b); self.w8(P + 0xd909, v as u8);
        let v = self.pw(t11, 0x88DB89, 100); self.w8(P + 0xd90a, v as u8);
        let v = self.pw(t11, 0x88DB89, 0x32); self.w8(P + 0xd90b, v as u8);
        let v = (self.b(0x88DB93) as u32).wrapping_mul(20); self.w8(P + 0xd90c, v as u8);
        let v = 1; self.w8(P + 0xd90d, v as u8);
        let v = 0; self.w8(P + 0xd90e, v as u8);
        let v = self.b(0x88DAE1) as u32; self.w8(P + 0xd90f, v as u8);
        let v = self.pw(t11, 0x88DB91, 0x4b); self.w8(P + 0xd910, v as u8);
        let v = self.pw(t11, 0x88DB91, 100); self.w8(P + 0xd911, v as u8);
        let v = self.pw(t11, 0x88DB91, 0x32); self.w8(P + 0xd912, v as u8);
        let v = 5; self.w8(P + 0xd913, v as u8);
        let v = (self.b(0x88DB1B) as u32).wrapping_mul(20); self.w8(P + 0xd939, v as u8);
        let v = 1; self.w8(P + 0xd93a, v as u8);
        let v = 0; self.w8(P + 0xd93b, v as u8);
        let v = self.b(0x88DAE1) as u32; self.w8(P + 0xd93c, v as u8);
        let v = self.pw(t11, 0x88DB19, 0x1e); self.w8(P + 0xd93d, v as u8);
        let v = self.pw(t11, 0x88DB19, 100); self.w8(P + 0xd93e, v as u8);
        let v = 0; self.w8(P + 0xd93f, v as u8);
        let v = 10; self.w8(P + 0xd940, v as u8);
        let v = self.pw(t1c, 0x88DB19, 5); self.w8(P + 0xd941, v as u8);
        let v = (self.b(0x88DB37) as u32).wrapping_mul(20); self.w8(P + 0xd942, v as u8);
        let v = 1; self.w8(P + 0xd943, v as u8);
        let v = 1; self.w8(P + 0xd944, v as u8);
        let v = self.b(0x88DAE1) as u32; self.w8(P + 0xd945, v as u8);
        let v = self.pw(t1c, 0x88DB35, 0xf); self.w8(P + 0xd946, v as u8);
        if self.b(0x0088_DB01) != 0 {
        let v = 0x32; self.w8(P + 0xd946, v as u8);
        }
        let v = (self.b(0x88DB57) as u32).wrapping_mul(20); self.w8(P + 0xd947, v as u8);
        let v = 1; self.w8(P + 0xd948, v as u8);
        let v = 1; self.w8(P + 0xd949, v as u8);
        let v = self.b(0x88DAE1) as u32; self.w8(P + 0xd94a, v as u8);
        let v = self.pw(t18, 0x88DB55, 0x32); self.w8(P + 0xd94b, v as u8);
        let v = (self.b(0x88DB83) as u32).wrapping_mul(20); self.w8(P + 0xd94c, v as u8);
        let v = 1; self.w8(P + 0xd94d, v as u8);
        let v = 1; self.w8(P + 0xd94e, v as u8);
        let v = 0; self.w8(P + 0xd94f, v as u8);
        let v = self.pw(t11, 0x88DB81, 0x38); self.w8(P + 0xd950, v as u8);
        let v = (self.b(0x88DB97) as u32).wrapping_mul(20); self.w8(P + 0xd951, v as u8);
        let v = 1; self.w8(P + 0xd952, v as u8);
        let v = 0; self.w8(P + 0xd953, v as u8);
        let v = self.b(0x88DAE1) as u32; self.w8(P + 0xd954, v as u8);
        let v = self.pw(t11, 0x88DB95, 0x4b); self.w8(P + 0xd955, v as u8);
        let v = self.pw(t11, 0x88DB95, 100); self.w8(P + 0xd956, v as u8);
        let v = 0; self.w8(P + 0xd957, v as u8);
        let v = 0x14; self.w8(P + 0xd958, v as u8);
        let v = (self.b(0x88DB9F) as u32).wrapping_mul(20); self.w8(P + 0xd959, v as u8);
        let v = 1; self.w8(P + 0xd95a, v as u8);
        let v = 1; self.w8(P + 0xd95b, v as u8);
        let v = 0; self.w8(P + 0xd95c, v as u8);
        let v = self.pw(t11, 0x88DB9D, 0x1e); self.w8(P + 0xd95d, v as u8);
        let v = self.pw(t11, 0x88DB9D, 100); self.w8(P + 0xd95e, v as u8);
        let v = 0; self.w8(P + 0xd95f, v as u8);
        let v = 10; self.w8(P + 0xd960, v as u8);
        let v = 1; self.w8(P + 0xd961, v as u8);
        let v = 0; self.w8(P + 0xd962, v as u8);
        let v = 0; self.w8(P + 0xd963, v as u8);
        let v = 0x14; self.w8(P + 0xd914, v as u8);
        let v = 1; self.w8(P + 0xd915, v as u8);
        let v = 0; self.w8(P + 0xd916, v as u8);
        let v = 0; self.w8(P + 0xd917, v as u8);
        let v = 10; self.w8(P + 0xd918, v as u8);
        let v = 1; self.w8(P + 0xd919, v as u8);
        let v = 0; self.w8(P + 0xd91a, v as u8);
        let v = 0; self.w8(P + 0xd91b, v as u8);
        let v = 0xf; self.w8(P + 0xd91c, v as u8);
        let v = 1; self.w8(P + 0xd91d, v as u8);
        let v = 0; self.w8(P + 0xd91e, v as u8);
        let v = 0; self.w8(P + 0xd91f, v as u8);
        let v = 5; self.w8(P + 0xd920, v as u8);
        let v = 1; self.w8(P + 0xd921, v as u8);
        let v = 0; self.w8(P + 0xd922, v as u8);
        let v = 0; self.w8(P + 0xd923, v as u8);
        let v = 10; self.w8(P + 0xd924, v as u8);
        let v = 1; self.w8(P + 0xd925, v as u8);
        let v = 0; self.w8(P + 0xd926, v as u8);
        let v = 0; self.w8(P + 0xd927, v as u8);
        let v = 0xf; self.w8(P + 0xd928, v as u8);
        let v = 1; self.w8(P + 0xd929, v as u8);
        let v = 0; self.w8(P + 0xd92a, v as u8);
        let v = 0; self.w8(P + 0xd92b, v as u8);
        let v = 10; self.w8(P + 0xd92c, v as u8);
        let v = 1; self.w8(P + 0xd92d, v as u8);
        let v = 0; self.w8(P + 0xd92e, v as u8);
        let v = 0; self.w8(P + 0xd92f, v as u8);
        let v = self.b(0x0088_DBA1); if self.i(P + 0xD7B8) < 0x4D || v < 5 { self.w8(P + 0xD930, 0x1E); } else { self.w8(P + 0xD930, v - 5); }
        let v = 0x1e; self.w8(P + 0xd930, v as u8);
        let v = 0xf; self.w8(P + 0xd931, v as u8);
        let v = 1; self.w8(P + 0xd932, v as u8);
        let v = 0; self.w8(P + 0xd933, v as u8);
        let v = 0; self.w8(P + 0xd934, v as u8);
        let v = 5; self.w8(P + 0xd935, v as u8);
        let v = 1; self.w8(P + 0xd936, v as u8);
        let v = 0; self.w8(P + 0xd937, v as u8);
        let v = 0; self.w8(P + 0xd938, v as u8);

        // srand(_time64(0)): reseeded before the next rand (ProcessSchemeDefaults / the map seed)
        self.srand(0);
        let v = self.m.r16(0x0088_DC09);
        self.w16(P + 0xD7BC, v);
        let v = self.b(0x0088_DC08);
        self.w8(P + 0xD7BE, v);
        let i5 = self.i(0x0088_DC10);
        self.w32(P + 0xD7C0, i5 as u32);
        let b2 = ((i5.wrapping_mul(100).wrapping_add(99)) as u32 >> 16) as u8;
        self.w8(P + 0xD7C4, b2);
        let v = (((b2 as u64 * 0x51EB_851F_0000) >> 0x25) as u32 == self.m.r32(P + 0xD7C0)) as u8;
        self.w8(P + 0xD7C5, v);
        self.w16(P + 0xD7C8, 0x96);
        self.w16(P + 0xD7CA, 0x96);
        let v = self.b(0x0088_DAF4);
        self.w8(P + 0xD964, v);
        let v = self.b(0x0088_DAE9);
        self.w8(P + 0xD965, if ver < 0x4D { (v != 0) as u8 } else { v });
        let v = self.b(0x0088_DAE5).wrapping_mul(0x32);
        self.w8(P + 0xD966, v);
        let v = self.b(0x0088_DAE3);
        self.w8(P + 0xD968, v);
        let v = self.b(0x0088_DAF3);
        self.w8(P + 0xD969, v);
        let v = self.b(0x0088_DC2D);
        self.w8(P + 0xD983, v);
        if self.b(0x0088_DAE4) == 0 {
            self.w16(P + 0xD96A, 25000);
            self.w8(P + 0xD96C, 0x14);
        } else {
            self.w16(P + 0xD96A, 0x15E);
            self.w8(P + 0xD96C, 3);
        }
        let v = self.b(0x0088_DAE1);
        self.w8(P + 0xD96E, v);
        let v = self.b(0x0088_DAE2);
        self.w8(P + 0xD96D, v);
        let t = self.sb(0x0088_DAF7) as i16;
        self.w16(P + 0xD970, if t < 0 { (-t) as u16 } else { t.wrapping_mul(0x3C) as u16 });
        let v = self.sb(0x0088_DAF6) as i16 as u16;
        self.w16(P + 0xD972, v);
        let v = self.b(0x0088_DAED);
        self.w8(P + 0xD98D, v);
        let v = self.b(0x0088_DC2E);
        self.w8(P + 0xD984, v);
        let v = self.b(0x0088_DC2F);
        self.w8(P + 0xD986, v);
        // sudden death / water rise (0x88DAF1, 0x88DAF2)
        let f1 = self.b(0x0088_DAF1);
        let f2 = self.sb(0x0088_DAF2);
        let f2v = if f2 == 4 { 0xFF } else { f2 as u8 };
        let f3 = self.b(0x0088_DAF3);
        let tail = |l: &mut Self, rise: bool| {
            if rise {
                l.w8(P + 0xD974, f2v);
                l.w8(P + 0xD969, f3);
            } else {
                l.w8(P + 0xD974, 3);
                l.w8(P + 0xD969, 0);
            }
        };
        match f1 {
            0 => {
                self.w8(P + 0xD975, 0);
                self.w8(P + 0xD976, 0);
                self.w8(P + 0xD974, f2v);
                self.w8(P + 0xD969, 0);
            }
            1 => {
                self.w8(P + 0xD975, 8);
                self.w8(P + 0xD976, 0);
                tail(self, true);
            }
            2 => {
                self.w8(P + 0xD975, 8);
                self.w8(P + 0xD976, 1);
                tail(self, false);
            }
            3 | 4 => {
                self.w8(P + 0xD975, 0);
                self.w8(P + 0xD976, 0);
                tail(self, false);
            }
            5 => {
                self.w8(P + 0xD975, 8);
                self.w8(P + 0xD976, 2);
                tail(self, true);
            }
            _ => {
                if ver < 0x3A || f1 & 3 == 0 || (f1 & 0xFC) < 8 {
                    self.w8(P + 0xD975, 0);
                    self.w8(P + 0xD976, 0);
                    tail(self, false);
                } else {
                    let u = (f1 >> 2) as i32;
                    let mut i = u - 2;
                    if i > 0x1D {
                        i = if i < 0x2C { u * 5 - 0x82 } else { (u * 5 - 0xB4) * 2 };
                    }
                    if i > 0xFA {
                        i = 0xFA;
                    }
                    self.w8(P + 0xD975, i as u8);
                    self.w8(P + 0xD976, (f1 & 3).wrapping_sub(1));
                    tail(self, true);
                }
            }
        }
        let v = self.b(0x0088_DC17);
        self.w8(P + 0xD977, v);
        let d18 = self.b(0x0088_DC18);
        let on = d18 != 0xFF;
        self.w8(P + 0xD9AB, on as u8);
        let mut n = (self.sb(0x0088_DAF0) > 0) as i32 + (self.sb(0x0088_DAEE) > 0) as i32 + (self.sb(0x0088_DAEC) > 0) as i32;
        if on {
            self.w8(P + 0xD9AA, d18);
            if ver >= 0x1F2 && d18 != 0 {
                n += 1;
                self.w8(P + 0xD9AA, (d18 as i32 / n) as u8);
            }
        }
        let c = if n == 0 { 1 } else { n as i8 as i32 };
        for (d, s) in [(0xD978, 0x0088_DAEC), (0xD979, 0x0088_DAEE), (0xD97A, 0x0088_DAF0)] {
            let v = self.sb(s) as i32 / c;
            self.w8(P + d, v as u8);
        }
        let v = self.b(0x0088_DAEF);
        self.w8(P + 0xD97B, v);
        let v = self.b(0x0088_DB03);
        self.w8(P + 0xD97C, v);
        match self.sb(0x0088_DAEA) {
            1 => {
                self.w8(P + 0xD981, 0);
                let v = self.b(0x0088_DC1C) as u16;
                self.w16(P + 0xD97E, v);
                self.w8(P + 0xD982, 1);
            }
            2 => {
                self.w8(P + 0xD981, 0);
                self.w16(P + 0xD97E, 0xFFFF);
                self.w8(P + 0xD982, 0);
            }
            3 => {
                self.w8(P + 0xD981, 0);
                self.w16(P + 0xD97E, 0);
                self.w8(P + 0xD982, 0);
            }
            _ => {
                self.w8(P + 0xD981, 1);
                self.w16(P + 0xD97E, 0);
                self.w8(P + 0xD982, 0);
            }
        }
        let e = self.b(0x0088_DAEB);
        self.w8(P + 0xD97D, e.wrapping_mul(e).wrapping_mul(5));
        for (d, s) in [(0xD995, 0x0088_DAFB), (0xD996, 0x0088_DAFA), (0xD997, 0x0088_DAF9), (0xD998, 0x0088_DAFC), (0xD980, 0x0088_DC1B)] {
            let v = self.b(s);
            self.w8(P + d, v);
        }
        let v = self.sb(0x0088_DC15);
        let v = if v == -1 { self.b(0x0087_250C).wrapping_mul(0x19) } else { v as u8 };
        self.w8(P + 0xD993, v);
        let v = self.sb(0x0088_DC14);
        let v = if v == -1 { self.b(0x0087_2508).wrapping_mul(0x14) } else { v as u8 };
        self.w8(P + 0xD992, v);
        self.w8(P + 0xD98A, 1);
        for (d, s) in [(0xD98C, 0x0088_DAFD), (0xD98E, 0x0088_DAE0), (0xD98F, 0x0088_DAF8), (0xD999, 0x0088_DAE8)] {
            let v = self.b(s);
            self.w8(P + d, v);
        }
        self.set_ammo();
        Ok(())
    }

    /// CGameInfo::SetAmmo 0x45FE40 (ESI = P): the extended options (scheme +0x124 on, 0x88DC04..)
    /// into GameInfo and the version's adjustments
    fn set_ammo(&mut self) {
        let ver = self.i(P + 0xD7B8);
        self.w8(P + 0xD99A, if ver < 0xE { 0xFF } else { (ver < 0x12) as u8 });
        self.w8(P + 0xD9DD, 0);
        self.w8(P + 0xD9DE, 0);
        self.w32(P + 0xD9D0, if ver > 0x39 { 0xFA } else { 0x18 });
        let v = self.m.r16(0x0088_DC19);
        self.w16(P + 0xD9A8, v);
        for k in 0..7 {
            let v = self.b(0x0088_DC1D + k);
            self.w8(P + 0xD99C + k, v);
        }
        let v = if self.b(0x0088_DC24) != 0 { (ver > 0x1E3) as u8 + 9 } else { 0 };
        self.w8(P + 0xD9A3, v);
        for k in 0..4 {
            let v = self.b(0x0088_DC25 + k);
            self.w8(P + 0xD9A4 + k, v);
        }
        let v = self.b(0x0088_DC29);
        self.w8(P + 0xD99B, v);
        // -0x80: the version's default
        let opt = |l: &mut Self, a: u32, d: bool| -> u8 {
            let v = l.b(a);
            if v == 0x80 { d as u8 } else { v }
        };
        let v = opt(self, 0x0088_DC2A, ver == 0x4E);
        self.w8(P + 0xD9DF, v);
        let v = opt(self, 0x0088_DC2B, ver > 0x4F);
        self.w8(P + 0xD9E0, v);
        let v = opt(self, 0x0088_DC2C, ver > 0x4F);
        self.w8(P + 0xD9E1, v);
        for (d, s) in [(0xD9E2, 0x0088_DC30), (0xD9EC, 0x0088_DC6A), (0xD9E3, 0x0088_DC6B), (0xD9E4, 0x0088_DC6C), (0xD9E5, 0x0088_DC6E)] {
            let v = self.b(s);
            self.w8(P + d, v);
        }
        let v = opt(self, 0x0088_DC31, ver == 0x5D);
        self.w8(P + 0xD9C4, v);
        let v = self.b(0x0088_DC32);
        self.w8(P + 0xD9CC, v);
        let v = (self.m.r16(0x0088_DC33) as u32) >> (ver < 0x5C) as u32;
        self.w32(P + 0xD9D8, v);
        let v = self.b(0x0088_DC35);
        self.w8(P + 0xD9DC, v);
        let v = self.m.r16(0x0088_DC36) as u32;
        self.w32(P + 0xD9D4, v);
        let v = self.b(0x0088_DC0B);
        self.w8(P + 0xD9E6, v);
        let v = self.m.r32(0x0088_DC0C);
        self.w32(P + 0xD9E8, v);
        for k in 0..3 {
            let v = self.b(0x0088_DC6F + k);
            self.w8(P + 0xD9ED + k, v);
        }
        for (d, s) in [(0xD9B8, 0x0088_DC38), (0xD9BC, 0x0088_DC3C), (0xD9C0, 0x0088_DC40), (0xD9C8, 0x0088_DC44)] {
            let v = self.m.r32(s);
            self.w32(P + d, v);
        }
        let v = opt(self, 0x0088_DC48, ver < -2);
        self.w8(P + 0xD9AC, v);
        let v = opt(self, 0x0088_DC49, ver < -1);
        self.w8(P + 0xD9AD, v);
        for k in 0..6 {
            let v = self.b(0x0088_DC4A + k);
            self.w8(P + 0xD9AE + k, v);
        }
        let v = opt(self, 0x0088_DC69, ver < 0x1E4);
        self.w8(P + 0xD9B4, v);
        if self.b(P + 0xD9F1) == 0 && ver > 0x1E5 {
            self.w8(P + 0xD9F1, 0x23);
        }
        let v = self.m.r32(0x0088_DC50);
        self.w32(P + 0xD9F4, v);
        let v = self.m.r32(0x0088_DC54);
        self.w32(P + 0xD9F8, v);
        let v = self.b(0x0088_DC58);
        self.w8(P + 0xD9FC, v);
        let v = self.m.r32(0x0088_DC59);
        self.w32(P + 0xDA00, v);
        let v = self.b(0x0088_DC5D);
        self.w8(P + 0xDA04, v);
        let v = self.b(0x0088_DC5E);
        self.w8(P + 0xDA05, v);
        let v = self.m.r32(0x0088_DC5F);
        self.w32(P + 0xDA08, v);
        for k in 0..6 {
            let v = self.b(0x0088_DC63 + k);
            self.w8(P + 0xDA0C + k, v);
        }
        let v = self.b(0x0088_DC6D);
        self.w8(P + 0xDA12, v);
        // the version's table 0x6AC430
        if ver >= 0 {
            let b1 = self.b(0x006A_C430u32.wrapping_add(ver as u32));
            let add8 = |l: &mut Self, a: u32, d: i8| {
                let v = (l.b(a) as i8).wrapping_add(d) as u8;
                l.w8(a, v);
            };
            let add32 = |l: &mut Self, a: u32, d: i32| {
                let v = l.i(a).wrapping_add(d) as u32;
                l.w32(a, v);
            };
            let mut flag_a1 = true;
            match b1 {
                3 | 4 | 5 | 7..=0xB => {
                    if b1 >= 5 {
                        self.w8(P + 0xD992, 100);
                    }
                    self.w8(P + 0xD9A3, b1 - 2);
                    flag_a1 = false;
                }
                0xC..=0x14 => {
                    if b1 >= 0xD {
                        if b1 >= 0xE {
                            if b1 >= 0xF {
                                if b1 >= 0x10 {
                                    if b1 >= 0x11 {
                                        add8(self, P + 0xD9CC, 1);
                                    }
                                    add32(self, P + 0xD9B8, -0x40_0000);
                                }
                                add8(self, P + 0xD9CC, -1);
                                add32(self, P + 0xD9B8, 0x40_0000);
                                add32(self, P + 0xD9BC, 0x20_0000);
                                add32(self, P + 0xD9C0, 0x5_0000);
                                self.w8(P + 0xD99E, 1);
                                self.w8(P + 0xD9A0, 1);
                            }
                            add32(self, P + 0xD9B8, -0x20_0000);
                            add32(self, P + 0xD9BC, -0x10_0000);
                        }
                        let t = self.b(0x006A_CE17 + b1 as u32);
                        add8(self, P + 0xD9A4, 1);
                        self.w8(P + 0xD9A3, t);
                        self.w8(P + 0xD9A5, 0xFF);
                    }
                    add8(self, P + 0xD9CC, 1);
                    add8(self, P + 0xD9A4, 1);
                    self.w8(P + 0xD992, 100);
                    for o in [0xD9A6, 0xD9A7, 0xD99B, 0xD9B1, 0xD9AC] {
                        self.w8(P + o, 1);
                    }
                }
                0x15 => {
                    self.w32(P + 0xD9C8, 0x1_8000);
                    flag_a1 = false;
                }
                0x16 => {
                    self.w8(P + 0xD99C, 2);
                    self.w8(P + 0xD99D, 2);
                }
                0x17 => {
                    self.w8(P + 0xD99C, 1);
                    self.w8(P + 0xD99D, 1);
                }
                0x18 => self.w8(P + 0xD99D, 3),
                _ => flag_a1 = false,
            }
            if flag_a1 {
                self.w8(P + 0xD9A1, 1);
            }
        }
        // the era's options (+0xD9F1), chained as WA's switch falls through
        let mut c5 = self.b(P + 0xD9F2);
        let era = self.sb(P + 0xD9F1);
        // the first label each era enters at, in chain order
        let entry: u32 = match era {
            0x18..=0x22 => 0,
            0x17 => 1,
            0x16 => 2,
            0x13..=0x15 => 3,
            0x11 | 0x12 => 4,
            0xF | 0x10 => 5,
            0xD | 0xE => 6,
            1 | 2 | 9..=0xC => 7,
            8 => 8,
            7 => 9,
            6 => 10,
            4 | 5 => 11,
            3 => 12,
            _ => 13,
        };
        let eb = self.b(0x0088_DBEB);
        let cb = self.b(0x0088_DBCB);
        if entry <= 0 {
            let v = self.b(0x0088_DBBF);
            if v != 0 {
                c5 = 1;
                self.w8(P + 0xD992, v);
            }
        }
        if entry <= 1 && self.b(0x0088_DBEF) & 1 != 0 {
            c5 = 1;
            self.w8(P + 0xD9A2, 1);
        }
        if entry <= 2 && (self.sb(P + 0xD9F1) as i32 - 0x19) as u32 > 1 && eb & 0x80 != 0 {
            c5 = 1;
            self.w8(P + 0xDA10, 1);
        }
        if entry <= 3 {
            let v = self.b(0x0088_DBC3);
            if v != 0 {
                self.w32(P + 0xD9BC, if v == 0xFF { 0 } else { (v as u32) << 16 });
                c5 = 1;
            }
            for (bit, o) in [(8, 0xD9E2), (4, 0xD9A0), (2, 0xD99E), (1, 0xDA11)] {
                if cb & bit != 0 {
                    self.w8(P + o, 1);
                    c5 = 1;
                }
            }
        }
        if entry <= 4 && eb & 0x40 != 0 {
            c5 = 1;
            self.w8(P + 0xDA0F, 1);
        }
        if entry <= 5 && eb & 0x20 != 0 {
            self.w8(P + 0xD9DF, 1);
            c5 = 1;
        }
        if entry <= 6 {
            let v = self.b(0x0088_DBCF);
            if v != 0 {
                self.w32(P + 0xD9D4, v as u32 * 100);
                c5 = 1;
            }
            if cb & 0x10 != 0 {
                let cv = self.sb(P + 0xD9F1);
                let mut b = cb >> 5;
                if cv < 0x10 {
                    b = 0;
                } else if cv < 0x12 {
                    b &= 1;
                } else if cv < 0x15 {
                    b &= 3;
                    if b > 2 {
                        b = 0;
                    }
                }
                self.w8(P + 0xDA12, b + 1);
                c5 = 1;
            }
        }
        if entry <= 7 {
            let b1 = self.b(0x0088_DBFF);
            if b1 != 0 {
                c5 = 1;
                let cv = self.sb(P + 0xD9F1);
                if (b1 as i8) < 0 && cv != 9 {
                    let b7 = if b1 & 0x20 == 0 { b1 & 0x1F } else { b1 | 0xE0 };
                    let iv = if b1 & 0x40 == 0 {
                        self.w8(P + 0xDA05, 2);
                        (b7 as i8 as i32) << 0xD
                    } else {
                        self.w8(P + 0xDA05, 3);
                        (b7 as i8 as i32).wrapping_mul(0xC_0000)
                    };
                    self.w32(P + 0xDA08, iv as u32);
                    let mask = if cv > 2 { 0x20 } else { 1 };
                    self.w8(P + 0xDA06, (b1 & mask != 0) as u8);
                } else {
                    let b = if b1 & 0x40 == 0 { b1 & 0x3F } else { (b1 | 0x80).wrapping_add(1) } as i8 as i32;
                    self.w8(P + 0xDA05, 1);
                    let v = (b * 0x4000 + (b >= 0) as i32 * 2 - 1) / 3;
                    self.w32(P + 0xDA08, v as u32);
                }
            }
        }
        if entry <= 8 && eb & 0x10 != 0 {
            self.w8(P + 0xDA0D, 1);
            c5 = 1;
        }
        let spread = |l: &mut Self, v: u8| -> u32 {
            let near = ((l.sb(P + 0xD9F1) as i32 - 3) as u32) < 0xB;
            ((if near { 0 } else { 1 }) + v as i32 * 0x1_0101 >> 8) as u32
        };
        if entry <= 9 {
            let v = self.b(0x0088_DC03);
            if v != 0 {
                c5 = 1;
                let x = spread(self, v);
                self.w32(P + 0xD9F4, x);
            }
        }
        if entry <= 10 {
            let v = self.b(0x0088_DBF3);
            if v != 0 {
                let x = ((((v as u64) << 16) * 0x2AD5_802B) >> 40) as u32;
                self.w32(P + 0xD9F8, x);
                self.w8(P + 0xD9FC, v & 1);
                c5 = 1;
            }
            let v = self.b(0x0088_DBF7);
            if v != 0 {
                let x = spread(self, v);
                self.w32(P + 0xDA00, x);
                self.w8(P + 0xDA04, v & 1);
                c5 = 1;
            }
            if self.b(0x0088_DBFB) != 0 {
                c5 = 1;
                self.w8(P + 0xDA0E, 1);
            }
        }
        if entry <= 11 {
            let v = self.b(0x0088_DBDB);
            if v != 0 {
                self.w16(P + 0xD9A8, v as u16);
                c5 = 1;
            }
            let v = self.b(0x0088_DBE7);
            if v != 0 {
                self.w8(P + 0xD7C4, v);
                self.w32(P + 0xD7C0, ((v as u64 * 0x51EB_851F_0000) >> 0x25) as u32);
                self.w8(P + 0xD7C5, 1);
                c5 = 1;
            }
            let v = self.b(0x0088_DBDF);
            if v != 0 {
                c5 = 1;
                self.w8(P + 0xDA0C, v);
            }
        }
        if entry <= 12 {
            for (bit, o, v) in [(1, 0xD986, 1), (2, 0xD984, 1), (4, 0xD983, 0), (8, 0xD8E4, 0)] {
                if eb & bit != 0 {
                    self.w8(P + o, v);
                    c5 = 1;
                }
            }
            if self.b(P + 0xD9F3) == 0 {
                let cv = self.sb(P + 0xD9F1);
                if cv == 9 || cv == 0x19 {
                    self.w32(P + 0xD9F4, 0);
                }
            } else {
                self.w8(P + 0xDA05, 0);
            }
            if c5 == 0 {
                self.w8(P + 0xD9F1, 0);
                self.w8(P + 0xD9F3, 0);
            }
        }
        if self.b(P + 0xDA0C) != 0 {
            self.w8(P + 0xD967, 1);
        }
        let v = self.sb(P + 0xDA12);
        if v != 0 {
            let set: &[(u32, u8)] = match v {
                2 => &[(0xD918, 0xF), (0xD91C, 10), (0xD931, 10), (0xD935, 0)],
                3 => &[(0xD914, 0x19), (0xD918, 0xF), (0xD91C, 5), (0xD920, 0), (0xD924, 0x14), (0xD928, 0x14), (0xD92C, 10), (0xD931, 5), (0xD935, 0)],
                4 => &[(0xD914, 0x19), (0xD918, 0x19), (0xD91C, 0), (0xD920, 5), (0xD924, 0x14), (0xD928, 10), (0xD92C, 10), (0xD931, 5), (0xD935, 0)],
                5 => &[(0xD914, 0x19), (0xD918, 0xF), (0xD91C, 5), (0xD920, 5), (0xD924, 0x19), (0xD928, 10), (0xD92C, 10), (0xD931, 5), (0xD935, 0)],
                _ => &[(0xD91C, 10), (0xD931, 0xC)],
            };
            for &(o, x) in set {
                self.w8(P + o, x);
            }
        }
        if self.sb(P + 0xD9DD) > 1 {
            let nt = self.b(P + 0x48C) as u32;
            for j in 0..nt {
                self.w8(P + 0x491 + j * 3000, 5);
            }
        }
    }
}
