//! The `.WAgame` replay file, as WA's ReplayLoader mode 1 (0x462DF0, version 2+ payload) reads
//! it. Model: OpenWA `engine/replay_loader.rs` / `replay.rs` (stream helpers 0x461340..0x461690),
//! checked against the NNN replays. Pure data: WA's own loader turns it into GameInfo
//! (wa/load.rs).

/// Why a file could not be read (WA's ReplayLoader error codes)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WaGameError {
    /// -2
    InvalidFormat,
    /// -3
    VersionTooNew,
    /// a branch WA has that is not ported (version 1, no scheme, a map seed with team weapons)
    Unsupported(&'static str),
}

/// One active lobby player (13 slots in WA, `G_PLAYER_ARRAY`, stride 0x78)
#[derive(Clone, Debug, Default)]
pub struct Player {
    pub slot: usize,
    /// +0x74
    pub flag: u8,
    /// +0x00 (0x11)
    pub name: Vec<u8>,
    /// +0x11 (0x31)
    pub display: Vec<u8>,
    /// +0x42 (0x29)
    pub config: Vec<u8>,
    /// +0x6C
    pub w6c: u16,
    /// +0x6E
    pub b6e: u8,
    /// +0x70
    pub d70: u32,
    /// +0x77
    pub b77: u8,
}

/// One active team (6 slots, `G_TEAM_DATA`, stride 0xD7B)
#[derive(Clone, Debug)]
pub struct Team {
    pub slot: usize,
    /// +0x124
    pub flag: u8,
    /// +0x00: >= 0 owner player, < 0 CPU level
    pub team_type: i8,
    /// +0x01 (0..5): colour and alliance
    pub alliance: u8,
    /// +0x02
    pub unknown_02: u8,
    /// +0x03 (0x11): the team's name
    pub name: Vec<u8>,
    /// the 8 worm names (`G_WORM_NAMES` + (team * 0xCB + worm) * 0x11)
    pub worms: Vec<Vec<u8>>,
    /// +0x96
    pub worm_count_raw: u8,
    /// +0x14 (0x41)
    pub speech_bank: Vec<u8>,
    /// +0x97 (only with more than 13 observers)
    pub extra_byte: u8,
    /// +0x55 (0x41)
    pub config_name: Vec<u8>,
    /// +0x98 (1..8)
    pub worm_count: u8,
    /// +0x99
    pub handicap: i8,
    /// +0x9A
    pub flag2: u8,
    /// +0x123
    pub wgt_slot: u8,
    /// +0x125
    pub special_weapon: u8,
    /// +0x126
    pub grave_id: i8,
    /// +0x127 (0x400), +0x527 (0x154), +0x67B (0x400), +0xA7B (0x300)
    pub flag_palette: Vec<u8>,
    pub flag_bitmap: Vec<u8>,
    pub grave_palette: Vec<u8>,
    pub grave_bitmap: Vec<u8>,
}

/// A parsed replay header (everything before the input stream)
#[derive(Clone, Debug, Default)]
pub struct WaGame {
    /// the file format version (u16 after "WA"; NNN: 20)
    pub version: u32,
    /// the first payload: its first dword is the map type (>= 1: a theme / map file written to
    /// `playback.thm`; <= 0: built-in, with a seed and extra bytes)
    pub map_payload: Vec<u8>,
    pub sub_format: u16,
    /// version >= 12 (raw byte; version >= 18 0..3)
    pub game_mode_raw: u8,
    /// version >= 10
    pub observer_count: u16,
    /// (id, type) until type 0, whose id is the timestamp
    pub observers: Vec<(u32, u8)>,
    /// the game engine version (GameInfo +0xD778)
    pub game_version: i32,
    /// 1..3 (1: a scheme follows)
    pub scheme_present: u8,
    /// with >= 3 observers: the scheme header byte (>= 0: a built-in scheme loaded first)
    pub scheme_header: Option<u8>,
    /// with >= 0x14 observers
    pub scheme_size_indicator: u32,
    /// SCHM version 1..3
    pub scheme_version: u8,
    /// the scheme body after "SCHM" + version (0xD8 / 0x124 / indicator - 5 bytes)
    pub scheme: Vec<u8>,
    /// the seed read after the scheme (replaces `g_map_seed`)
    pub seed: u32,
    pub map_byte1: u8,
    pub map_byte2: u8,
    pub replay_name: Vec<u8>,
    /// version >= 9 (else -1)
    pub host: Option<u8>,
    pub players: Vec<Player>,
    /// with >= 16 observers: the game id (xor 0xEF5B5C49) and its check word
    pub game_id: Option<(u32, u32)>,
    pub teams: Vec<Team>,
    /// the u16 read after the teams (0: the scheme's weapons; 0xFFFF: the scheme's, then
    /// per-alliance blocks; else per-alliance blocks only)
    pub map_seed: u16,
    /// where reading stopped in the second payload (the per-alliance blocks, if any, follow)
    pub stream_offset: usize,
    /// the second payload (the header)
    pub payload2: Vec<u8>,
    /// where the input stream starts in the file (after the second payload)
    pub input_offset: usize,
}

const REPLAY_XOR_KEY: u32 = 0xEF5B_5C49;

struct Stream<'a> {
    d: &'a [u8],
    p: usize,
}

impl<'a> Stream<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8], WaGameError> {
        let e = self.p.checked_add(n).ok_or(WaGameError::InvalidFormat)?;
        let s = self.d.get(self.p..e).ok_or(WaGameError::InvalidFormat)?;
        self.p = e;
        Ok(s)
    }
    fn u8(&mut self) -> Result<u8, WaGameError> {
        Ok(self.take(1)?[0])
    }
    /// Replay__ReadByteValidated 0x4614D0
    fn u8_in(&mut self, lo: u8, hi: u8) -> Result<u8, WaGameError> {
        let v = self.u8()?;
        if v < lo || v > hi {
            return Err(WaGameError::InvalidFormat);
        }
        Ok(v)
    }
    fn u16(&mut self) -> Result<u16, WaGameError> {
        let s = self.take(2)?;
        Ok(u16::from_le_bytes([s[0], s[1]]))
    }
    /// Replay__ReadU16Validated 0x4615B0
    fn u16_in(&mut self, lo: u16, hi: u16) -> Result<u16, WaGameError> {
        let v = self.u16()?;
        if v < lo || v > hi {
            return Err(WaGameError::InvalidFormat);
        }
        Ok(v)
    }
    fn u32(&mut self) -> Result<u32, WaGameError> {
        let s = self.take(4)?;
        Ok(u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
    }
    /// Replay__ReadPrefixedString 0x461340: a length byte (at most `cap` - 1) and the bytes
    fn string(&mut self, cap: usize) -> Result<Vec<u8>, WaGameError> {
        let n = self.u8()? as usize;
        if n > cap - 1 {
            return Err(WaGameError::InvalidFormat);
        }
        Ok(self.take(n)?.to_vec())
    }
    /// Replay__ReadWormName 0x461620: 0x11 fixed bytes (game version < 10) or a string
    fn worm_name(&mut self, fixed: bool) -> Result<Vec<u8>, WaGameError> {
        if fixed {
            let s = self.take(0x11)?;
            let end = s.iter().position(|&c| c == 0).unwrap_or(s.len());
            Ok(s[..end].to_vec())
        } else {
            self.string(0x11)
        }
    }
}

/// Replay__ValidateTeamType 0x461690
fn team_type_ok(t: i8) -> bool {
    if t >= 0 { t < 13 } else { t == -100 || -(t as i32) <= 100 }
}

impl WaGame {
    /// Parse a whole `.WAgame` file
    pub fn parse(file: &[u8]) -> Result<WaGame, WaGameError> {
        let mut f = Stream { d: file, p: 0 };
        let header = f.u32()?;
        if header & 0xFFFF != 0x4157 {
            return Err(WaGameError::InvalidFormat);
        }
        let version = header >> 16;
        if version == 0 || version > 20 {
            return Err(WaGameError::VersionTooNew);
        }
        if version == 1 {
            return Err(WaGameError::Unsupported("replay format version 1"));
        }
        let n1 = f.u32()? as usize;
        let map_payload = f.take(n1)?.to_vec();
        let n2 = f.u32()? as usize;
        let payload2 = f.take(n2)?.to_vec();
        let mut g = WaGame { version, map_payload, input_offset: f.p, ..Default::default() };
        g.parse_v2(&payload2)?;
        g.payload2 = payload2;
        Ok(g)
    }

    fn parse_v2(&mut self, data: &[u8]) -> Result<(), WaGameError> {
        let mut s = Stream { d: data, p: 0 };
        let version = self.version;
        let mut obs: u16 = 0;
        if version >= 10 {
            self.sub_format = s.u16()?;
            if self.sub_format != 0 {
                return Err(WaGameError::VersionTooNew);
            }
            if version >= 12 {
                self.game_mode_raw = if version < 18 { s.u8_in(0, 2)? } else { s.u8_in(0, 3)? };
            }
            obs = s.u16_in(1, version as u16)?;
            self.observer_count = obs;
            loop {
                let id = s.u32()?;
                let ty = s.u8_in(0, 2)?;
                self.observers.push((id, ty));
                if ty == 0 {
                    break;
                }
            }
        }
        self.game_version = s.u32()? as i32;
        if (self.game_version.wrapping_add(4) as u32) > 0x1F8 {
            return Err(WaGameError::VersionTooNew);
        }
        let fixed_names = self.game_version < 10;
        self.scheme_present = s.u8_in(1, 3)?;
        if (7..=9).contains(&version) {
            s.u32()?;
        }
        if self.scheme_present != 1 {
            return Err(WaGameError::Unsupported("replay without a scheme"));
        }
        if obs >= 3 {
            self.scheme_header = Some(s.u8()?);
        }
        if obs >= 0x14 {
            self.scheme_size_indicator = s.u32()?;
        }
        if s.u32()? != 0x4D48_4353 {
            return Err(WaGameError::InvalidFormat);
        }
        self.scheme_version = s.u8()?;
        let n = match self.scheme_version {
            1 => 0xD8,
            2 => 0x124,
            3 => {
                if !(0x12A..=0x197).contains(&self.scheme_size_indicator) {
                    return Err(WaGameError::InvalidFormat);
                }
                self.scheme_size_indicator as usize - 5
            }
            _ => return Err(WaGameError::VersionTooNew),
        };
        self.scheme = s.take(n)?.to_vec();
        self.seed = s.u32()?;
        self.map_byte1 = s.u8()?;
        self.map_byte2 = s.u8()?;
        self.replay_name = s.string(0x29)?;
        self.host = if version >= 9 { Some(s.u8()?) } else { None };
        for slot in 0..13 {
            let flag = s.u8()?;
            if flag == 0 {
                continue;
            }
            let p = Player {
                slot,
                flag,
                name: s.string(0x11)?,
                display: s.string(0x31)?,
                config: s.string(0x29)?,
                w6c: s.u16()?,
                b6e: s.u8()?,
                d70: s.u32()?,
                b77: s.u8()?,
            };
            self.players.push(p);
        }
        if obs >= 16 {
            let a = s.u32()?;
            let b = s.u32()?;
            self.game_id = Some((a ^ REPLAY_XOR_KEY, b));
        }
        for slot in 0..6 {
            let flag = s.u8()?;
            if flag == 0 {
                continue;
            }
            let team_type = s.u8()? as i8;
            if !team_type_ok(team_type) {
                return Err(WaGameError::InvalidFormat);
            }
            let alliance = s.u8_in(0, 5)?;
            let unknown_02 = s.u8()?;
            let name = s.worm_name(fixed_names)?;
            let mut worms = Vec::new();
            for _ in 0..8 {
                worms.push(s.worm_name(fixed_names)?);
            }
            let worm_count_raw = s.u8()?;
            let speech_bank = s.string(0x41)?;
            let extra_byte = if obs > 13 { s.u8()? } else { 0 };
            let config_name = s.string(0x41)?;
            let worm_count = s.u8()?;
            if worm_count == 0 || worm_count > 8 {
                return Err(WaGameError::InvalidFormat);
            }
            let t = Team {
                slot,
                flag,
                team_type,
                alliance,
                unknown_02,
                name,
                worms,
                worm_count_raw,
                speech_bank,
                extra_byte,
                config_name,
                worm_count,
                handicap: s.u8()? as i8,
                flag2: s.u8()?,
                wgt_slot: s.u8()?,
                special_weapon: s.u8()?,
                grave_id: s.u8()? as i8,
                flag_palette: s.take(0x400)?.to_vec(),
                flag_bitmap: s.take(0x154)?.to_vec(),
                grave_palette: s.take(0x400)?.to_vec(),
                grave_bitmap: s.take(0x300)?.to_vec(),
            };
            self.teams.push(t);
        }
        if self.teams.is_empty() {
            return Err(WaGameError::InvalidFormat);
        }
        // the weapon setup word (WA's 0x87D430, GameInfo - 8): 0 = the scheme's defaults; else
        // per-alliance ammo blocks follow, whose sizes come from GameInfo as ConvertScheme
        // (0x45D640) leaves it: they are read by the GameInfo builder from `stream_offset`
        self.map_seed = s.u16()?;
        self.stream_offset = s.p;
        Ok(())
    }

    /// The map type (the first payload's first dword)
    pub fn map_type(&self) -> i32 {
        self.map_payload.get(0..4).map(|b| i32::from_le_bytes([b[0], b[1], b[2], b[3]])).unwrap_or(0)
    }
}
