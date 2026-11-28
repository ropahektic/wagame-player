//! The host side of the transliterated functions (wagen.rs) for a headful start: WA.exe's
//! imports bound to host addresses, the renderer backend WA's RenderContext presents through,
//! and the C runtime's file functions over the engine's files (`vfs`, else the WA install).
//!
//! Every host address is outside WA's image; `gen_dispatch` hands them here. A host function
//! not implemented is a Gap::Fn at its host address (`import_name` names an import).

use super::call::Regs;
use super::crt::{ret, OpenFile};
use super::mem::Mem;
use super::{Gap, Wa};
use std::sync::Arc;

/// WA.exe's imports: the IAT slot k calls IMPORTS + 4k
pub const IMPORTS: u32 = 0x7E00_0000;
/// the renderer backend's methods (RenderContext +0x18): slot k at BACKEND + 4k
pub const BACKEND: u32 = 0x7E10_0000;
const BACKEND_SLOTS: u32 = 0x40;
/// the row callback the LEADTOOLS decoder hands its rows to (maps.rs `drawn_mask`)
pub const LT_ROWS: u32 = 0x7E20_0000;
/// the window procedure WA's own passes the messages it does not handle to (0x6B39C4):
/// DefWindowProc, 0
pub const DEF_PROC: u32 = 0x7E20_0004;

/// the imports' names ("DLL!Function", "DLL!#ordinal"), by slot: WA.exe's first, then each
/// module's (maps.rs `map_dll`) as it is mapped
static NAMES: std::sync::Mutex<Vec<&'static str>> = std::sync::Mutex::new(Vec::new());

/// Each IAT slot of WA.exe (`pe`, mapped in `m`) set to its host address
pub fn bind_imports(m: &mut Mem, pe: &[u8]) {
    bind_module_imports(m, pe, 0x40_0000);
}

/// Each IAT slot of a module mapped at `base` set to its host address (a name already
/// registered keeps its address)
pub fn bind_module_imports(m: &mut Mem, pe: &[u8], base: u32) {
    let u32_at = |o: usize| pe.get(o..o + 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]));
    let Some(nt) = u32_at(0x3C) else { return };
    // the import directory (data directory 1) of the PE32 optional header
    let Some(dir) = u32_at(nt as usize + 24 + 96 + 8) else { return };
    let cstr = |m: &mut Mem, a: u32| {
        let mut s = String::new();
        for k in 0..256 {
            let c = m.r8(a + k);
            if c == 0 {
                break;
            }
            s.push(c as char);
        }
        s
    };
    let mut names = NAMES.lock().unwrap();
    let mut d = base + dir;
    loop {
        let (name, first) = (m.r32(d + 12), m.r32(d + 16));
        if first == 0 {
            break;
        }
        let dll = cstr(m, base + name);
        let mut t = base + first;
        loop {
            let v = m.r32(t);
            if v == 0 {
                break;
            }
            let f = if v & 0x8000_0000 != 0 { format!("#{}", v & 0xFFFF) } else { cstr(m, base + v + 2) };
            let name = format!("{dll}!{f}");
            let k = match names.iter().position(|n| *n == name) {
                Some(k) => k,
                None => {
                    names.push(Box::leak(name.into_boxed_str()));
                    names.len() - 1
                }
            };
            m.w32(t, IMPORTS + 4 * k as u32);
            t += 4;
        }
        d += 20;
    }
}

/// The import a host address calls
pub fn import_name(a: u32) -> Option<&'static str> {
    let k = a.checked_sub(IMPORTS)? / 4;
    if k >= 0x4_0000 {
        return None;
    }
    NAMES.lock().ok()?.get(k as usize).copied()
}

/// The US keyboard's set-1 scan codes by virtual-key code (0 = none)
const SCAN: &[(u8, u8)] = &[
    (0x08, 0x0E), (0x09, 0x0F), (0x0D, 0x1C), (0x10, 0x2A), (0x11, 0x1D), (0x12, 0x38), (0x13, 0x45),
    (0x14, 0x3A), (0x1B, 0x01), (0x20, 0x39), (0x21, 0x49), (0x22, 0x51), (0x23, 0x4F), (0x24, 0x47),
    (0x25, 0x4B), (0x26, 0x48), (0x27, 0x4D), (0x28, 0x50), (0x2D, 0x52), (0x2E, 0x53),
    (0x30, 0x0B), (0x31, 0x02), (0x32, 0x03), (0x33, 0x04), (0x34, 0x05), (0x35, 0x06), (0x36, 0x07),
    (0x37, 0x08), (0x38, 0x09), (0x39, 0x0A),
    (0x41, 0x1E), (0x42, 0x30), (0x43, 0x2E), (0x44, 0x20), (0x45, 0x12), (0x46, 0x21), (0x47, 0x22),
    (0x48, 0x23), (0x49, 0x17), (0x4A, 0x24), (0x4B, 0x25), (0x4C, 0x26), (0x4D, 0x32), (0x4E, 0x31),
    (0x4F, 0x18), (0x50, 0x19), (0x51, 0x10), (0x52, 0x13), (0x53, 0x1F), (0x54, 0x14), (0x55, 0x16),
    (0x56, 0x2F), (0x57, 0x11), (0x58, 0x2D), (0x59, 0x15), (0x5A, 0x2C),
    (0x70, 0x3B), (0x71, 0x3C), (0x72, 0x3D), (0x73, 0x3E), (0x74, 0x3F), (0x75, 0x40), (0x76, 0x41),
    (0x77, 0x42), (0x78, 0x43), (0x79, 0x44), (0x7A, 0x57), (0x7B, 0x58),
    (0x91, 0x46), (0xBA, 0x27), (0xBB, 0x0D), (0xBC, 0x33), (0xBD, 0x0C), (0xBE, 0x34), (0xBF, 0x35),
    (0xC0, 0x29), (0xDB, 0x1A), (0xDC, 0x2B), (0xDD, 0x1B),
];

/// A virtual key's scan code (US keyboard; 0 when it has none)
pub fn scan_code(vk: u32) -> u32 {
    map_virtual_key(vk, 0)
}

/// MapVirtualKeyA on a US keyboard: 0 virtual key -> scan code, 1 scan code -> virtual key,
/// 2 virtual key -> its unshifted character
fn map_virtual_key(code: u32, ty: u32) -> u32 {
    match ty {
        0 => SCAN.iter().find(|(v, _)| *v as u32 == code).map_or(0, |(_, s)| *s as u32),
        1 => SCAN.iter().find(|(_, s)| *s as u32 == code).map_or(0, |(v, _)| *v as u32),
        2 => match code {
            0x30..=0x39 | 0x41..=0x5A | 0x20 => code,
            0xC0 => b'`' as u32,
            _ => 0,
        },
        _ => 0,
    }
}

/// VkKeyScanA on a US keyboard: the character's virtual key (low byte), shift state 0
fn vk_key_scan(c: u8) -> u32 {
    match c {
        b'a'..=b'z' => (c - 32) as u32,
        b'0'..=b'9' | b' ' => c as u32,
        b'`' => 0xC0,
        b'-' => 0xBD,
        b'=' => 0xBB,
        _ => 0xFFFF_FFFF,
    }
}

impl Wa {
    /// A host address `gen_dispatch` reached (the return address on the stack)
    pub(super) fn host_call(&mut self, a: u32, r: &mut Regs) -> Result<(), Gap> {
        if (BACKEND..BACKEND + 4 * BACKEND_SLOTS).contains(&a) {
            return self.backend(((a - BACKEND) / 4) as usize, r);
        }
        if a == LT_ROWS {
            return self.lt_rows(r);
        }
        if a == DEF_PROC {
            ret(r, 4, 0);
            return Ok(());
        }
        match import_name(a) {
            // the window and cursor: no window
            Some("USER32.dll!MoveWindow") => ret(r, 6, 1),
            Some("USER32.dll!ShowCursor") => ret(r, 1, 0),
            // Windows' own cursor (WA draws the game's): a handle, nothing shown
            Some("USER32.dll!LoadImageA") => ret(r, 6, 1),
            Some("USER32.dll!LoadCursorA") => ret(r, 2, 1),
            Some("USER32.dll!SetCursor") => ret(r, 1, 0),
            Some("USER32.dll!DestroyCursor") => ret(r, 1, 1),
            Some("USER32.dll!SetClassLongA") => ret(r, 3, 0),
            // the screen: the game's own size (the session's centre +0x54 / +0x58, doubled)
            Some("USER32.dll!GetSystemMetrics") => {
                let s = self.m.r32(0x007A_0884);
                let v = match self.m.r32(r.esp + 4) {
                    0 => self.m.r32(s + 0x54) * 2,
                    1 => self.m.r32(s + 0x58) * 2,
                    _ => 0,
                };
                ret(r, 1, v);
            }
            Some("USER32.dll!ClipCursor") => ret(r, 1, 1),
            // time: the engine's clock (start.rs `tick`)
            Some("KERNEL32.dll!GetTickCount") => ret(r, 0, self.clock),
            Some("WINMM.dll!timeGetTime") => ret(r, 0, self.clock),
            // one thread
            Some("KERNEL32.dll!EnterCriticalSection") => ret(r, 1, 0),
            Some("KERNEL32.dll!LeaveCriticalSection") => ret(r, 1, 0),
            Some("KERNEL32.dll!InitializeCriticalSection") => ret(r, 1, 0),
            Some("KERNEL32.dll!DeleteCriticalSection") => ret(r, 1, 0),
            Some("KERNEL32.dll!InitializeCriticalSectionAndSpinCount") => ret(r, 2, 1),
            // paths stay relative to the WA folder
            Some("KERNEL32.dll!SetCurrentDirectoryA") => ret(r, 1, 1),
            // no message queue: input.rs hands the window procedure its messages directly
            Some("USER32.dll!PeekMessageA") => ret(r, 5, 0),
            Some("USER32.dll!TranslateMessage") => ret(r, 1, 0),
            Some("USER32.dll!DispatchMessageA") => ret(r, 1, 0),
            // no module handles: the C runtime skips its optional kernel32 lookups
            Some("KERNEL32.dll!GetModuleHandleA") => ret(r, 1, 0),
            Some("KERNEL32.dll!GetLastError") => ret(r, 0, 0),
            Some("KERNEL32.dll!SetLastError") => ret(r, 1, 0),
            Some("KERNEL32.dll!GetCurrentThreadId") => ret(r, 0, 1),
            Some(n @ ("KERNEL32.dll!InterlockedIncrement" | "KERNEL32.dll!InterlockedDecrement")) => {
                let p = self.m.r32(r.esp + 4);
                let v = if n.ends_with("Increment") { self.m.r32(p).wrapping_add(1) } else { self.m.r32(p).wrapping_sub(1) };
                self.m.w32(p, v);
                ret(r, 1, v);
            }
            // the keyboard and mouse the page set (`keys`, `cursor`)
            Some(n @ ("USER32.dll!GetKeyState" | "USER32.dll!GetAsyncKeyState")) => {
                let k = self.keys.get(self.m.r32(r.esp + 4) as usize & 0xFF).copied().unwrap_or(0);
                // SHORT: the high bit down; GetKeyState's low bit the toggle
                let v = if k & 0x80 != 0 { 0xFFFF_8000 } else { 0 } | if n.ends_with("!GetKeyState") { (k & 1) as u32 } else { 0 };
                ret(r, 1, v);
            }
            Some("USER32.dll!GetKeyboardState") => {
                let p = self.m.r32(r.esp + 4);
                for k in 0..0x100u32 {
                    let v = self.keys.get(k as usize).copied().unwrap_or(0);
                    self.m.w8(p + k, v);
                }
                ret(r, 1, 1);
            }
            Some("USER32.dll!SetKeyboardState") => {
                let p = self.m.r32(r.esp + 4);
                self.keys = (0..0x100u32).map(|k| self.m.r8(p + k)).collect();
                ret(r, 1, 1);
            }
            Some("USER32.dll!MapVirtualKeyA") => {
                let (code, ty) = (self.m.r32(r.esp + 4), self.m.r32(r.esp + 8));
                ret(r, 2, map_virtual_key(code, ty));
            }
            Some("USER32.dll!VkKeyScanA") => {
                let c = self.m.r32(r.esp + 4) as u8;
                ret(r, 1, vk_key_scan(c));
            }
            Some("USER32.dll!SetCursorPos") => {
                self.cursor = (self.m.i32(r.esp + 4), self.m.i32(r.esp + 8));
                ret(r, 2, 1);
            }
            Some("USER32.dll!GetCursorPos") => {
                let p = self.m.r32(r.esp + 4);
                let (x, y) = self.cursor;
                self.m.wi(p, x);
                self.m.wi(p + 4, y);
                ret(r, 1, 1);
            }
            Some("USER32.dll!ScreenToClient") | Some("USER32.dll!ClientToScreen") => ret(r, 2, 1),
            Some("USER32.dll!GetForegroundWindow") | Some("USER32.dll!GetActiveWindow") | Some("USER32.dll!GetFocus") => ret(r, 0, 0),
            // the LEADTOOLS kernel the image filter DLLs call: memory and palettes stdcall,
            // files cdecl
            Some("LTKRN10N.dll!#174") => {
                let n = self.m.r32(r.esp + 4);
                let p = self.malloc(n.max(4))?;
                self.memset(p, 0, n);
                ret(r, 1, p);
            }
            Some("LTKRN10N.dll!#179") => ret(r, 1, 0),
            Some("LTKRN10N.dll!#189") => {
                let name = self.m.r32(r.esp + 4);
                let path = self.host_cstr(name);
                r.eax = match self.file_bytes(&path) {
                    Some(data) => {
                        let h = self.malloc(0x20)?;
                        self.files.insert(h, OpenFile { data, pos: 0, write: None });
                        h
                    }
                    None => u32::MAX,
                };
                r.esp += 4;
            }
            Some("LTKRN10N.dll!#190") => {
                let (h, buf, n) = (self.m.r32(r.esp + 4), self.m.r32(r.esp + 8), self.m.r32(r.esp + 12));
                let f = self.files.get(&h).cloned().ok_or(Gap::Fn(a))?;
                let k = (n as usize).min(f.data.len().saturating_sub(f.pos));
                for i in 0..k {
                    self.m.w8(buf + i as u32, f.data[f.pos + i]);
                }
                if let Some(o) = self.files.get_mut(&h) {
                    o.pos += k;
                }
                r.eax = k as u32;
                r.esp += 4;
            }
            Some("LTKRN10N.dll!#191") => {
                let (h, off, org) = (self.m.r32(r.esp + 4), self.m.i32(r.esp + 8), self.m.r32(r.esp + 12));
                let f = self.files.get_mut(&h).ok_or(Gap::Fn(a))?;
                let at = match org {
                    0 => 0,
                    1 => f.pos as i64,
                    _ => f.data.len() as i64,
                } + off as i64;
                f.pos = at.max(0) as usize;
                r.eax = f.pos as u32;
                r.esp += 4;
            }
            Some("LTKRN10N.dll!#188") => {
                let h = self.m.r32(r.esp + 4);
                self.files.remove(&h);
                r.eax = 0;
                r.esp += 4;
            }
            // L_CreatePalette: a handle (the mask's colours are not used)
            Some("LTKRN10N.dll!#163") => ret(r, 2, 1),
            _ => return Err(Gap::Fn(a)),
        }
        Ok(())
    }

    /// The LEADTOOLS decoder's row callback (cdecl file info, bitmap info, the row, flags, row
    /// number, rows, user): the row is LEAD's 1-bit run format (u16 run count, u16 first colour,
    /// then the runs, colours alternating); kept as the DIB row's packed bits (MSB first, colour
    /// 1 = set, as L_ConvertToDIB makes them); SUCCESS (1)
    fn lt_rows(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let (buf, row) = (self.m.r32(r.esp + 12), self.m.r32(r.esp + 20));
        let (n, mut c) = (self.m.r16(buf) as u32, self.m.r16(buf + 2) & 1);
        let mut bits = vec![0u8; 0x780 / 8];
        let mut x = 0usize;
        for k in 0..n {
            let run = self.m.r16(buf + 4 + 2 * k) as usize;
            if c == 1 {
                for p in x..(x + run).min(0x780) {
                    bits[p >> 3] |= 0x80 >> (p & 7);
                }
            }
            x += run;
            c ^= 1;
        }
        self.lt_rows.push((row, bits));
        r.eax = 1;
        r.esp += 4;
        Ok(())
    }

    /// The renderer backend (__fastcall: ECX this, EDX the result buffer; the stack arguments
    /// the RenderContext thunks pass): every method succeeds. FlushRender (RenderContext slot
    /// 13) shows the framebuffer through slot 12 (its data; result 0 = shown), then flips (13):
    /// slot 12 keeps the frame
    pub(super) fn backend(&mut self, slot: usize, r: &mut Regs) -> Result<(), Gap> {
        // the stack arguments of each slot (the RenderContext thunks 0x662EC8)
        let n = match slot {
            0 | 4 | 6 | 9 => 2,
            7 | 12 => 1,
            1 | 2 | 8 | 10 | 11 | 13 => 0,
            _ => return Err(Gap::Fn(BACKEND + 4 * slot as u32)),
        };
        // the success code (the value WA compares the result with, 0x8AC6E8)
        let ok = self.m.r32(0x008A_C6E8);
        if slot == 12 {
            self.present();
            self.m.w32(r.edx, 0);
        } else {
            self.m.w32(r.edx, ok);
        }
        r.eax = r.edx;
        r.esp += 4 + 4 * n;
        Ok(())
    }

    /// The framebuffer (0x7A0EEC data, 0x7A0EF0 width, 0x7A0EF4 height) at a flip
    fn present(&mut self) {
        let (d, w, h) = (self.m.r32(0x007A_0EEC), self.m.r32(0x007A_0EF0), self.m.r32(0x007A_0EF4));
        if d == 0 {
            return;
        }
        let px = self.m.bytes(d, w * h);
        self.frame = Some((w, h, Arc::new(px)));
    }

    /// The wall clock in 1/64 s (0x56DEA0: GetSystemTimeAsFileTime / 156250, truncated) from
    /// the virtual clock; a live game times its frames by it
    pub(super) fn sh_wall_time(&mut self, r: &mut Regs) -> Result<(), Gap> {
        // 2026-01-01 as a FILETIME, then the clock's ms
        let ft = 0x01DC_7A9F_0B00_0000u64 + self.clock as u64 * 10_000;
        let v = ft / 156_250;
        r.eax = v as u32;
        r.edx = (v >> 32) as u32;
        r.esp += 4;
        Ok(())
    }

    /// CDXCursor 0x40D250 (cdecl cursor): Windows' own cursor, shown or hidden and made from
    /// the game's sprite in a window; the game draws its own: nothing to do
    pub(super) fn sh_os_cursor(&mut self, r: &mut Regs) -> Result<(), Gap> {
        r.esp += 4;
        Ok(())
    }
}
