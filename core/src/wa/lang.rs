//! WA's localized text, as the game reads it: the language file parsed into a localization
//! record (0x592B70 / 0x5981E0), each resource id's string (WA__LoadStringResource 0x593180:
//! the record's override, else the key name from WA's key table 0x697708), resolved
//! (LocalizedStringCache::Resolve 0x53EA30: the version / flag branches) and split
//! (ResolveSplitArray 0x53EC70: on 0x1A). The resolved strings are kept in `Wa::texts`; WA's
//! string cache calls are shims over them (below).
//!
//! Only the primary record (DATA\User\Languages\3.8.1\English.txt, 0x592D00) is built; the
//! secondary one (the player's chosen language, 0x593100) is absent, as for an English game.

use super::call::Regs;
use super::load::GI;
use super::maps::data_dir;
use super::mem::Mem;
use super::{Gap, Wa};
use std::collections::HashMap;

/// The resource ids (StringRes count: WA's key table 0x697708 and the cache's slots)
pub const COUNT: u32 = 0x838;

/// Why a language file could not be read (0x598140's messages)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LangError {
    /// no byte-order mark (0x66BA40)
    Bom,
    /// a bad UTF-8 sequence (0x66BA28)
    Utf8,
    /// a code point above 0xFFFF (0x66BA40)
    Wide,
    /// a line break inside quotes (0x66BA60)
    Newline,
    /// an unknown escape (0x66BA78)
    Escape,
    /// a bad condition (0x66BAB8 / 0x66BA8C)
    Condition,
    /// the file ends inside an entry (0x66BADC)
    End,
}

/// WA's code point to its 8-bit character set (0x5923D0; `cyr` the Windows-1251 table of
/// 0x591F70 that Cyrillic letters go through)
fn codepage(cp: u32, cyr: &[u8; 256]) -> Result<u8, LangError> {
    let c = cp as u16;
    if c < 0x80 {
        return Ok(c as u8);
    }
    if c < 0x100 {
        return Ok(if c >= 0xBF || c == 0xA0 || c == 0xA1 || c == 0xA3 { c as u8 } else { 0x7F });
    }
    let v = c as u32;
    if v.wrapping_sub(0x11E) <= 0x53 {
        let k = (v >> 1).wrapping_sub(0x8F);
        let low = (v & 1) as u8;
        return Ok(match k {
            0 => low.wrapping_sub(0x47),
            9 => low.wrapping_sub(0x45),
            0x19 => low.wrapping_sub(0x4B),
            0x20 => low.wrapping_sub(0x49),
            0x29 => low.wrapping_sub(0x43),
            _ => 0x7F,
        });
    }
    if c.wrapping_sub(0x410) <= 0x3F {
        return Ok(cyr[(c as u8).wrapping_sub(0x50) as usize]);
    }
    if c == 0x401 {
        return Ok(0xCB);
    }
    Ok(if c == 0x451 { 0xEB } else { 0x7F })
}

/// The CRT's isspace for a (signed) char, as WA calls it (0x5D58CC: the C locale's table
/// through the pointer at 0x696B38)
fn is_space(m: &mut Mem, c: u8) -> bool {
    if m.r32(0x006B_24E8) != 0 {
        // a changed locale goes through 0x5D587D: not the case in a fresh WA
        return false;
    }
    let t = m.r32(0x0069_6B38);
    let i = c as i8 as i32;
    m.r16(t.wrapping_add((i * 2) as u32)) & 8 != 0
}

/// The localization record of a language file (0x5981E0 into the record of 0x592B70):
/// the value blob and each id's offset in it (0: no override)
pub struct Record {
    pub blob: Vec<u8>,
    pub offsets: Vec<u32>,
}

/// 0x5981E0 (record, path, 0): the file as UTF-8 with a byte-order mark, then the language
/// name, then `KEY "text" "more text"` entries (comments from `#` to the line's end; in quotes
/// `\n` 0x0A, `\m` 0x0B, `\_` 0xA0, `\1`..`\9` 0x11..0x19, `\,` 0x1A, `\:` 0x1D, `\}` 0x1E,
/// `\I` 0x1F, `\{` a condition: `<` / `>=` a version (0x1B), `+` / `-` a flag (0x1C), the
/// negated forms marking their first `,` with 0x1D). Each entry's text goes to the key's id
/// (the key table's map, 0x592BD0: unknown keys ignored, a later entry wins)
pub fn parse(m: &mut Mem, file: &[u8], keys: &HashMap<Vec<u8>, u32>, cyr: &[u8; 256]) -> Result<Record, LangError> {
    let mut rec = Record { blob: Vec::new(), offsets: vec![0; COUNT as usize] };
    let mut start = 0usize; // the current value's start in the blob
    let terminate = |blob: &mut Vec<u8>, start: &mut usize| -> usize {
        let s = *start;
        blob.push(0);
        *start = blob.len();
        s
    };
    let set = |rec: &mut Record, key: &[u8], off: usize| {
        if let Some(&id) = keys.get(key) {
            rec.offsets[id as usize] = off as u32;
        }
    };
    let (mut state, mut cp, mut dfa) = (0u32, 0u32, 0u32);
    let (mut comment, mut negate) = (false, false);
    let (mut key, mut cond) = (None::<usize>, 0usize);
    // the file is decoded in place: a key ends where its whitespace byte was
    let mut buf = file.to_vec();
    let mut p = 0usize;
    while p < buf.len() {
        let b = buf[p] as u32;
        let class = m.r8(0x0064_92D8 + b) as u32;
        cp = if dfa != 0 { (cp << 6) | (b & 0x3F) } else { (0xFF >> class) & b };
        dfa = m.r8(0x0064_93D8 + dfa * 16 + class) as u32;
        if dfa != 0 {
            if dfa == 1 {
                return Err(LangError::Utf8);
            }
            p += 1;
            continue;
        }
        if cp > 0xFFFF {
            return Err(LangError::Wide);
        }
        let c = codepage(cp, cyr)?;
        if c == b'\n' {
            comment = false;
        } else if comment {
            p += 1;
            continue;
        }
        match state {
            0 => {
                if cp != 0xFEFF {
                    return Err(LangError::Bom);
                }
                state = 1;
            }
            // the language's name (to the record's slot 2, 0x487F10: nothing)
            1 => {
                if is_space(m, c) {
                    terminate(&mut rec.blob, &mut start);
                    state = 2;
                } else {
                    rec.blob.push(c);
                }
            }
            2 => {
                if c == b'#' {
                    comment = true;
                } else if !is_space(m, c) {
                    key = Some(p);
                    state = 3;
                }
            }
            3 => {
                if is_space(m, c) {
                    buf[p] = 0;
                    state = 4;
                }
            }
            4 => {
                if c == b'"' {
                    state = 5;
                } else if c == b'#' {
                    comment = true;
                } else if !is_space(m, c) {
                    let off = terminate(&mut rec.blob, &mut start);
                    let k = key.unwrap_or(0);
                    let end = buf[k..].iter().position(|&x| x == 0).map_or(buf.len(), |e| k + e);
                    set(&mut rec, &buf[k..end].to_vec(), off);
                    key = Some(p);
                    state = 3;
                }
            }
            5 => match c {
                b'"' => state = 4,
                b'\\' => state = 6,
                b'\r' | b'\n' => return Err(LangError::Newline),
                _ => {
                    rec.blob.push(c);
                    if c == b',' && negate {
                        rec.blob.push(0x1D);
                        negate = false;
                    }
                }
            },
            6 => {
                state = 5;
                match c {
                    b'"' | b'\\' => rec.blob.push(c),
                    b'n' => rec.blob.push(0x0A),
                    b'm' => rec.blob.push(0x0B),
                    b'_' => rec.blob.push(0xA0),
                    b'1'..=b'9' => rec.blob.push(c - 0x20),
                    b',' => rec.blob.push(0x1A),
                    b'{' => {
                        state = 7;
                        negate = false;
                        cond = p + 1;
                    }
                    b':' => rec.blob.push(0x1D),
                    b'}' => rec.blob.push(0x1E),
                    b'I' => rec.blob.push(0x1F),
                    _ => return Err(LangError::Escape),
                }
            }
            7 => {
                let hex = c.is_ascii_digit() || (b'A'..=b'F').contains(&c);
                if !hex {
                    if !matches!(c, b'<' | b'>' | b'=' | b'+' | b'-') {
                        return Err(LangError::Condition);
                    }
                } else {
                    let op = &buf[cond..p];
                    match op {
                        b"<" => rec.blob.push(0x1B),
                        b">=" => {
                            rec.blob.push(0x1B);
                            negate = true;
                        }
                        b"+" => rec.blob.push(0x1C),
                        b"-" => {
                            rec.blob.push(0x1C);
                            negate = true;
                        }
                        _ => return Err(LangError::Condition),
                    }
                    rec.blob.push(c);
                    state = 5;
                }
            }
            _ => {}
        }
        p += 1;
    }
    if state != 4 {
        return Err(LangError::End);
    }
    if let Some(k) = key {
        let off = terminate(&mut rec.blob, &mut start);
        let end = buf[k..].iter().position(|&x| x == 0).map_or(buf.len(), |e| k + e);
        set(&mut rec, &buf[k..end].to_vec(), off);
    }
    Ok(rec)
}

/// LocalizedStringCache::Resolve 0x53EA30's template pass: a stack of "emit" flags (one set
/// to start); 0x1B `hex,` pushes version < hex, 0x1C `hex,` pushes the cache's flag byte
/// (+0xC, only for 0) or 0, 0x1D toggles the top, 0x1E pops (with one left it is a `}`); a code
/// without its `,` or a bad number becomes `<` / `+`; other bytes are kept while the top is set
pub fn resolve(s: &[u8], version: i32, flag: u8) -> Vec<u8> {
    let mut s = s.to_vec();
    let mut out = Vec::with_capacity(s.len());
    let mut stack = vec![true];
    let mut i = 0usize;
    while i < s.len() && s[i] != 0 {
        let c = s[i];
        match c {
            0x1B | 0x1C => {
                let p = i + 1;
                let comma = s[p..].iter().take_while(|&&x| x != 0).position(|&x| x == b',');
                let ok = comma.map(|q| {
                    let v = strtol16(&s[p..p + q]);
                    (q, v)
                });
                match ok {
                    Some((q, v)) if (c == 0x1B && v > 0 && v != 0x7FFF_FFFF) || (c == 0x1C && v >= 0 && v != 0x7FFF_FFFF) => {
                        s[p + q] = 0;
                        let e = if c == 0x1B { version < v } else if v < 1 { flag != 0 } else { false };
                        stack.push(e);
                        i = p + q + 1;
                    }
                    other => {
                        if let Some((q, _)) = other {
                            s[p + q] = 0;
                        }
                        // the code byte becomes printable and is read again
                        s[i] = if c == 0x1B { b'<' } else { b'+' };
                    }
                }
            }
            0x1D => {
                if let Some(t) = stack.last_mut() {
                    *t = !*t;
                }
                i += 1;
            }
            0x1E => {
                if stack.len() > 1 {
                    stack.pop();
                    i += 1;
                } else {
                    s[i] = b'}';
                }
            }
            _ => {
                if *stack.last().unwrap_or(&false) {
                    out.push(c);
                }
                i += 1;
            }
        }
    }
    out
}

/// The CRT's strtol(s, NULL, 16) over a NUL-free slice (0x5D7770): spaces, a sign, an
/// optional 0x, hex digits; saturating at i32::MAX / MIN
fn strtol16(s: &[u8]) -> i32 {
    let mut i = 0;
    while i < s.len() && matches!(s[i], b' ' | b'\t' | b'\n' | 0x0B | 0x0C | b'\r') {
        i += 1;
    }
    let mut neg = false;
    if i < s.len() && (s[i] == b'+' || s[i] == b'-') {
        neg = s[i] == b'-';
        i += 1;
    }
    if i + 1 < s.len() && s[i] == b'0' && (s[i + 1] == b'x' || s[i + 1] == b'X') {
        i += 2;
    }
    let mut v: u64 = 0;
    let mut over = false;
    while i < s.len() {
        let d = match s[i] {
            b'0'..=b'9' => s[i] - b'0',
            b'a'..=b'f' => s[i] - b'a' + 10,
            b'A'..=b'F' => s[i] - b'A' + 10,
            _ => break,
        } as u64;
        v = v * 16 + d;
        if v > 0xFFFF_FFFF {
            over = true;
        }
        i += 1;
    }
    if neg {
        if over || v > 0x8000_0000 {
            return i32::MIN;
        }
        return (v as i64).wrapping_neg() as i32;
    }
    if over || v > 0x7FFF_FFFF {
        return i32::MAX;
    }
    v as i32
}

/// ResolveSplitArray 0x53EC70: trailing 0x1A dropped, then the parts between 0x1A
pub fn split(s: &[u8]) -> Vec<Vec<u8>> {
    let mut e = s.len();
    while e > 0 && s[e - 1] == 0x1A {
        e -= 1;
    }
    s[..e].split(|&c| c == 0x1A).map(|p| p.to_vec()).collect()
}

/// Every id's resolved text and split form for a game of `version` (the cache's flag byte
/// +0xC is 0), from the language file at `path`
#[allow(clippy::type_complexity)]
pub fn texts(m: &mut Mem, path: &str, version: i32, cyr: &[u8; 256]) -> Result<(HashMap<u32, Vec<u8>>, HashMap<u32, Vec<Vec<u8>>>, Record), LangError> {
    let mut names = Vec::with_capacity(COUNT as usize);
    let mut keys = HashMap::new();
    for id in 0..COUNT {
        let p = m.r32(0x0069_7708 + id * 4);
        let mut n = Vec::new();
        let mut q = p;
        while m.r8(q) != 0 {
            n.push(m.r8(q));
            q += 1;
        }
        keys.entry(n.clone()).or_insert(id);
        names.push(n);
    }
    let file = crate::files::read(path).ok_or(LangError::End)?;
    let rec = parse(m, &file, &keys, cyr)?;
    let (mut t, mut sp) = (HashMap::new(), HashMap::new());
    for id in 0..COUNT {
        let off = rec.offsets[id as usize] as usize;
        let raw: Vec<u8> = if off != 0 {
            rec.blob[off..].iter().take_while(|&&c| c != 0).copied().collect()
        } else {
            names[id as usize].clone()
        };
        let r = resolve(&raw, version, 0);
        sp.insert(id, split(&r));
        t.insert(id, r);
    }
    Ok((t, sp, rec))
}

impl Wa {
    /// What WA's application sets up before a game (CWormsApp): the localized text
    /// (lang.rs, the engine's `texts` / `splits`), the Cyrillic table, the primary localization
    /// record, and the localized-string cache the world keeps (+0x18; returned)
    pub(super) fn app_texts(&mut self) -> Result<u32, Gap> {
        // the localized text (lang.rs): the engine's `texts` / `splits`
        let ver = self.m.i32(GI + 0xD778);
        let path = format!("{}/User/Languages/3.8.1/English.txt", data_dir());
        // the Cyrillic table (0x592250: 0x200 bytes at 0x7A0ED4, filled by 0x591F70)
        let cy = self.malloc(0x200)?;
        self.gen_call(0x0059_1F70, super::call::Regs { eax: cy, ..Default::default() }, &[])?;
        self.m.w32(0x007A_0ED4, cy);
        let mut cyr = [0u8; 256];
        for (k, b) in cyr.iter_mut().enumerate() {
            *b = self.m.r8(cy + k as u32);
        }
        let (t, _, rec) = super::lang::texts(&mut self.m, &path, ver, &cyr).map_err(|_| Gap::Fn(0x0059_81E0))?;
        self.texts = std::sync::Arc::new(t);
        // the primary localization record (0x592D00 -> 0x7A0EDC: vtable 0x66B98C, +4 the text
        // blob, +8 the id -> offset table) for LoadStringResource 0x593180
        let blob = self.malloc(rec.blob.len() as u32 + 1)?;
        for (k, &b) in rec.blob.iter().enumerate() {
            self.m.w8(blob + k as u32, b);
        }
        let offs = self.malloc(super::lang::COUNT * 4)?;
        for (k, &o) in rec.offsets.iter().enumerate() {
            self.m.w32(offs + k as u32 * 4, o);
        }
        let r = self.malloc(0xC)?;
        self.m.w32(r, 0x0066_B98C);
        self.m.w32(r + 4, blob);
        self.m.w32(r + 8, offs);
        self.m.w32(0x007A_0EDC, r);
        // the localized-string cache (+0x18; 0x53E950: 0x30, the version, two 0x20E0 slot
        // tables, +0xC 0): its strings are the engine's `texts` above
        let c = self.malloc(0x30)?;
        let v = self.m.r32(GI + 0xD778);
        self.m.w32(c, v);
        for o in [4, 8] {
            let t = self.malloc(0x20E0)?;
            self.m.w32(c + o, t);
        }
        Ok(c)
    }

    /// LocalizedStringCache::Resolve 0x53EA30 (stdcall cache, id): the cached string (+4 slot
    /// table), else the resolved text (lang.rs) copied to a new block and cached
    pub(super) fn sh_resolve(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let (cache, id) = (self.m.r32(r.esp + 4), self.m.r32(r.esp + 8));
        r.eax = self.resolve_mem(cache, id)?;
        r.esp += 4 + 8;
        Ok(())
    }

    fn resolve_mem(&mut self, cache: u32, id: u32) -> Result<u32, Gap> {
        let slot = self.m.r32(cache + 4).wrapping_add(id.wrapping_mul(4));
        let p = self.m.r32(slot);
        if p != 0 {
            return Ok(p);
        }
        let t = self.texts.get(&id).cloned().ok_or(Gap::Fn(0x0053_EA30))?;
        let p = self.malloc(t.len() as u32 + 1)?;
        for (k, &b) in t.iter().enumerate() {
            self.m.w8(p + k as u32, b);
        }
        self.m.w8(p + t.len() as u32, 0);
        self.m.w32(slot, p);
        Ok(p)
    }

    /// LocalizedStringCache::ResolveSplitArray 0x53EC70 (EDI = id; stdcall cache): the cached
    /// array (+8 slot table), else the resolved string cut in place at its 0x1A separators
    /// (trailing ones dropped) and a NULL-terminated array of its parts
    pub(super) fn sh_resolve_split(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let (cache, id) = (self.m.r32(r.esp + 4), r.edi);
        let slot = self.m.r32(cache + 8).wrapping_add(id.wrapping_mul(4));
        let a = self.m.r32(slot);
        if a != 0 {
            r.eax = a;
            r.esp += 4 + 4;
            return Ok(());
        }
        let s = self.resolve_mem(cache, id)?;
        let mut n = 0u32;
        while self.m.r8(s + n) != 0 {
            n += 1;
        }
        while n > 0 && self.m.r8(s + n - 1) == 0x1A {
            n -= 1;
        }
        self.m.w8(s + n, 0);
        let mut parts = vec![s];
        for k in 0..n {
            if self.m.r8(s + k) == 0x1A {
                self.m.w8(s + k, 0);
                parts.push(s + k + 1);
            }
        }
        let arr = self.malloc((parts.len() as u32 + 1) * 4)?;
        for (k, &v) in parts.iter().enumerate() {
            self.m.w32(arr + k as u32 * 4, v);
        }
        self.m.w32(arr + parts.len() as u32 * 4, 0);
        self.m.w32(slot, arr);
        r.eax = arr;
        r.esp += 4 + 4;
        Ok(())
    }
}
