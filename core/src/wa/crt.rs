//! The C runtime WA.exe is linked with (MSVC 2005), where WA calls it: memory, strings,
//! formatting, files (on the engine's files: `vfs`, then the WA folder), math helpers and the
//! runtime's internals. Each is a shim for the function at its address (tools/x2rs/spec.json).

use std::sync::Arc;

use super::call::Regs;
use super::{Gap, Wa};

/// A file the C runtime has open (`Wa::files`, keyed by its FILE)
#[derive(Clone, Default)]
pub struct OpenFile {
    pub data: Arc<Vec<u8>>,
    pub pos: usize,
    /// written: its key in `vfs` (stored at fclose)
    pub write: Option<String>,
}

/// A path as `vfs` keys it: lower case, backslashes, relative to the WA folder
pub fn vfs_key(p: &str) -> String {
    p.replace('/', "\\").to_ascii_lowercase()
}

impl Wa {
    /// The CRT's strncpy 0x5D34F0: up to `n` bytes, the rest after the terminator zeroed
    pub(super) fn strncpy(&mut self, d: u32, s: u32, n: u32) {
        let mut end = false;
        for k in 0..n {
            let c = if end { 0 } else { self.m.r8(s + k) };
            end |= c == 0;
            self.m.w8(d + k, c);
        }
    }

    /// The CRT's memset 0x5D9930
    pub(super) fn memset(&mut self, d: u32, v: u32, n: u32) {
        self.m.fill(d, v as u8, n);
    }

    /// operator new 0x5C0AE3 / 0x5C0AB8 (cdecl size)
    pub(super) fn sh_malloc(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let n = self.m.r32(r.esp + 4);
        r.eax = self.malloc(n)?;
        r.esp += 4;
        Ok(())
    }

    /// sprintf 0x5D125A (cdecl buffer, format, ...): the C formats WA uses (flags - + 0 space
    /// #, width and precision with *, %d %i %u %x %X %o %c %s %f %e %g %%), the length
    pub(super) fn sh_sprintf(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let (d, f) = (self.m.r32(r.esp + 4), self.m.r32(r.esp + 8));
        let mut ap = r.esp + 12;
        let mut fmt = Vec::new();
        while self.m.r8(f + fmt.len() as u32) != 0 {
            let c = self.m.r8(f + fmt.len() as u32);
            fmt.push(c);
        }
        let mut out: Vec<u8> = Vec::new();
        let mut i = 0;
        while i < fmt.len() {
            let c = fmt[i];
            i += 1;
            if c != b'%' {
                out.push(c);
                continue;
            }
            let (mut left, mut plus, mut zero, mut space, mut alt) = (false, false, false, false, false);
            while i < fmt.len() && b"-+0 #".contains(&fmt[i]) {
                match fmt[i] {
                    b'-' => left = true,
                    b'+' => plus = true,
                    b'0' => zero = true,
                    b' ' => space = true,
                    _ => alt = true,
                }
                i += 1;
            }
            let mut width = 0usize;
            if i < fmt.len() && fmt[i] == b'*' {
                width = self.m.i32(ap).max(0) as usize;
                ap += 4;
                i += 1;
            }
            while i < fmt.len() && fmt[i].is_ascii_digit() {
                width = width * 10 + (fmt[i] - b'0') as usize;
                i += 1;
            }
            let mut prec: Option<usize> = None;
            if i < fmt.len() && fmt[i] == b'.' {
                i += 1;
                let mut p = 0usize;
                if i < fmt.len() && fmt[i] == b'*' {
                    p = self.m.i32(ap).max(0) as usize;
                    ap += 4;
                    i += 1;
                }
                while i < fmt.len() && fmt[i].is_ascii_digit() {
                    p = p * 10 + (fmt[i] - b'0') as usize;
                    i += 1;
                }
                prec = Some(p);
            }
            while i < fmt.len() && b"hlLI".contains(&fmt[i]) {
                i += 1;
            }
            let Some(&conv) = fmt.get(i) else { break };
            i += 1;
            let mut body: Vec<u8>;
            let mut sign = String::new();
            let mut numeric = true;
            match conv {
                b'd' | b'i' => {
                    let v = self.m.i32(ap) as i64;
                    ap += 4;
                    if v < 0 {
                        sign.push('-');
                    } else if plus {
                        sign.push('+');
                    } else if space {
                        sign.push(' ');
                    }
                    body = v.unsigned_abs().to_string().into_bytes();
                }
                b'u' | b'x' | b'X' | b'o' => {
                    let v = self.m.r32(ap);
                    ap += 4;
                    body = match conv {
                        b'u' => v.to_string(),
                        b'x' => format!("{v:x}"),
                        b'X' => format!("{v:X}"),
                        _ => format!("{v:o}"),
                    }
                    .into_bytes();
                    if alt && v != 0 && conv != b'u' {
                        sign = if conv == b'o' { "0".into() } else if conv == b'x' { "0x".into() } else { "0X".into() };
                    }
                }
                b'c' => {
                    body = vec![self.m.r8(ap)];
                    ap += 4;
                    numeric = false;
                }
                b's' => {
                    let p = self.m.r32(ap);
                    ap += 4;
                    body = Vec::new();
                    let max = prec.unwrap_or(usize::MAX);
                    while body.len() < max {
                        let c = self.m.r8(p + body.len() as u32);
                        if c == 0 {
                            break;
                        }
                        body.push(c);
                    }
                    numeric = false;
                }
                b'f' | b'e' | b'g' | b'E' | b'G' => {
                    let bits = (self.m.r32(ap) as u64) | ((self.m.r32(ap + 4) as u64) << 32);
                    ap += 8;
                    let v = f64::from_bits(bits);
                    let p = prec.unwrap_or(6);
                    if v.is_sign_negative() {
                        sign.push('-');
                    } else if plus {
                        sign.push('+');
                    } else if space {
                        sign.push(' ');
                    }
                    let a = v.abs();
                    body = match conv {
                        b'f' => format!("{a:.p$}"),
                        b'e' => format!("{a:.p$e}"),
                        b'E' => format!("{a:.p$E}"),
                        _ => format!("{a}"),
                    }
                    .into_bytes();
                }
                b'%' => {
                    body = b"%".to_vec();
                    numeric = false;
                }
                _ => return Err(Gap::Fn(0x005D_125A)),
            }
            if numeric && conv != b'f' && !b"eEgG".contains(&conv) {
                if let Some(p) = prec {
                    while body.len() < p {
                        body.insert(0, b'0');
                    }
                }
            }
            let len = sign.len() + body.len();
            let pad = width.saturating_sub(len);
            if left {
                out.extend(sign.bytes());
                out.extend(&body);
                out.extend(std::iter::repeat(b' ').take(pad));
            } else if zero && numeric && prec.is_none() {
                out.extend(sign.bytes());
                out.extend(std::iter::repeat(b'0').take(pad));
                out.extend(&body);
            } else {
                out.extend(std::iter::repeat(b' ').take(pad));
                out.extend(sign.bytes());
                out.extend(&body);
            }
        }
        for (k, &c) in out.iter().enumerate() {
            self.m.w8(d + k as u32, c);
        }
        self.m.w8(d + out.len() as u32, 0);
        r.eax = out.len() as u32;
        r.esp += 4;
        Ok(())
    }

    /// strdup 0x5D5646 (cdecl string)
    pub(super) fn sh_strdup(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let s = self.m.r32(r.esp + 4);
        let mut b = Vec::new();
        while self.m.r8(s + b.len() as u32) != 0 {
            let c = self.m.r8(s + b.len() as u32);
            b.push(c);
        }
        let d = self.malloc(b.len() as u32 + 1)?;
        for (k, &c) in b.iter().enumerate() {
            self.m.w8(d + k as u32, c);
        }
        self.m.w8(d + b.len() as u32, 0);
        r.eax = d;
        r.esp += 4;
        Ok(())
    }

    /// free 0x5D0D2B / operator delete 0x5C0AE8 (cdecl block): the engine's heap is never
    /// reused, so nothing happens (WA leaves the bytes as they are too)
    pub(super) fn sh_free(&mut self, r: &mut Regs) -> Result<(), Gap> {
        r.esp += 4;
        Ok(())
    }

    /// memset 0x5D9930 (cdecl dst, value, count)
    pub(super) fn sh_memset(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let (d, v, n) = (self.m.r32(r.esp + 4), self.m.r32(r.esp + 8), self.m.r32(r.esp + 12));
        self.memset(d, v, n);
        r.eax = d;
        r.esp += 4;
        Ok(())
    }

    /// memmove / memcpy 0x5DC530 (cdecl dst, src, count; overlap-safe)
    pub(super) fn sh_memmove(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let (d, s, n) = (self.m.r32(r.esp + 4), self.m.r32(r.esp + 8), self.m.r32(r.esp + 12));
        self.m.copy(d, s, n);
        r.eax = d;
        r.esp += 4;
        Ok(())
    }

    /// strncpy 0x5D34F0 (cdecl dst, src, count)
    pub(super) fn sh_strncpy(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let (d, s, n) = (self.m.r32(r.esp + 4), self.m.r32(r.esp + 8), self.m.r32(r.esp + 12));
        self.strncpy(d, s, n);
        r.eax = d;
        r.esp += 4;
        Ok(())
    }

    /// The bytes of a file WA opens (relative to its folder): `vfs`, else the WA install
    pub fn file_bytes(&self, path: &str) -> Option<Arc<Vec<u8>>> {
        let k = vfs_key(path);
        if let Some(d) = self.vfs.get(&k) {
            return Some(d.clone());
        }
        crate::files::read(path)
    }

    pub(super) fn host_cstr(&mut self, a: u32) -> String {
        let mut s = String::new();
        for k in 0..1024 {
            let c = self.m.r8(a + k);
            if c == 0 {
                break;
            }
            s.push(c as char);
        }
        s
    }

    /// fopen 0x5D3271 (cdecl name, mode): a FILE over the file's bytes, 0 when missing
    pub(super) fn sh_fopen(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let (pn, pm) = (self.m.r32(r.esp + 4), self.m.r32(r.esp + 8));
        let (name, mode) = (self.host_cstr(pn), self.host_cstr(pm));
        let f = if mode.contains('w') {
            Some(OpenFile { data: Arc::new(Vec::new()), pos: 0, write: Some(vfs_key(&name)) })
        } else {
            self.file_bytes(&name).map(|data| OpenFile { data, pos: 0, write: None })
        };
        r.eax = match f {
            Some(f) => {
                let h = self.malloc(0x20)?;
                self.files.insert(h, f);
                h
            }
            None => 0,
        };
        r.esp += 4;
        Ok(())
    }

    /// fread 0x5D4531 (cdecl buffer, size, count, FILE): whole elements read
    pub(super) fn sh_fread(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let (buf, size, count, h) = (self.m.r32(r.esp + 4), self.m.r32(r.esp + 8), self.m.r32(r.esp + 12), self.m.r32(r.esp + 16));
        let f = self.files.get(&h).cloned().ok_or(Gap::Fn(0x005D_4531))?;
        let want = size as usize * count as usize;
        let n = want.min(f.data.len().saturating_sub(f.pos));
        let n = if size == 0 { 0 } else { n / size as usize * size as usize };
        for k in 0..n {
            self.m.w8(buf + k as u32, f.data[f.pos + k]);
        }
        if let Some(o) = self.files.get_mut(&h) {
            o.pos += n;
        }
        r.eax = if size == 0 { 0 } else { (n / size as usize) as u32 };
        r.esp += 4;
        Ok(())
    }

    /// fwrite 0x5D3B76 (cdecl buffer, size, count, FILE)
    pub(super) fn sh_fwrite(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let (buf, size, count, h) = (self.m.r32(r.esp + 4), self.m.r32(r.esp + 8), self.m.r32(r.esp + 12), self.m.r32(r.esp + 16));
        let n = size as usize * count as usize;
        let bytes: Vec<u8> = (0..n).map(|k| self.m.r8(buf + k as u32)).collect();
        let f = self.files.get_mut(&h).ok_or(Gap::Fn(0x005D_3B76))?;
        let d = Arc::make_mut(&mut f.data);
        if d.len() < f.pos + n {
            d.resize(f.pos + n, 0);
        }
        d[f.pos..f.pos + n].copy_from_slice(&bytes);
        f.pos += n;
        r.eax = count;
        r.esp += 4;
        Ok(())
    }

    /// fseek 0x5D38A4 (cdecl FILE, offset, origin)
    pub(super) fn sh_fseek(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let (h, off, org) = (self.m.r32(r.esp + 4), self.m.i32(r.esp + 8), self.m.r32(r.esp + 12));
        let f = self.files.get_mut(&h).ok_or(Gap::Fn(0x005D_38A4))?;
        let base = match org {
            0 => 0,
            1 => f.pos as i64,
            _ => f.data.len() as i64,
        };
        let p = base + off as i64;
        r.eax = if p < 0 {
            u32::MAX
        } else {
            f.pos = p as usize;
            0
        };
        r.esp += 4;
        Ok(())
    }

    /// ftell 0x5D3EB5 (cdecl FILE)
    pub(super) fn sh_ftell(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let h = self.m.r32(r.esp + 4);
        r.eax = self.files.get(&h).map_or(u32::MAX, |f| f.pos as u32);
        r.esp += 4;
        Ok(())
    }

    /// fclose 0x5D399B (cdecl FILE): a written file kept in `vfs`
    pub(super) fn sh_fclose(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let h = self.m.r32(r.esp + 4);
        if let Some(f) = self.files.remove(&h) {
            if let Some(k) = f.write {
                Arc::make_mut(&mut self.vfs).insert(k, f.data);
            }
        }
        r.eax = 0;
        r.esp += 4;
        Ok(())
    }

    /// fgets 0x5D87A0 (cdecl buffer, size, FILE): a line (its newline kept) of at most size - 1
    /// bytes; 0 at the end of the file
    pub(super) fn sh_fgets(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let (buf, size, h) = (self.m.r32(r.esp + 4), self.m.i32(r.esp + 8), self.m.r32(r.esp + 12));
        let f = self.files.get(&h).cloned().ok_or(Gap::Fn(0x005D_87A0))?;
        let mut n = 0usize;
        while (n as i32) < size - 1 && f.pos + n < f.data.len() {
            let c = f.data[f.pos + n];
            self.m.w8(buf + n as u32, c);
            n += 1;
            if c == b'\n' {
                break;
            }
        }
        r.eax = if n == 0 || size <= 0 {
            0
        } else {
            self.m.w8(buf + n as u32, 0);
            buf
        };
        if let Some(o) = self.files.get_mut(&h) {
            o.pos += n;
        }
        r.esp += 4;
        Ok(())
    }

    /// feof 0x5D50F7 (cdecl FILE)
    pub(super) fn sh_feof(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let h = self.m.r32(r.esp + 4);
        r.eax = self.files.get(&h).is_some_and(|f| f.pos >= f.data.len()) as u32;
        r.esp += 4;
        Ok(())
    }

    /// sscanf_s 0x5D29F4 (cdecl string, format, ...): whitespace in the format skips
    /// whitespace; %s (buffer, size) a word, %c (buffer, size) one byte, %d (int) a decimal; the
    /// fields assigned (-1 at the end of the input before the first)
    pub(super) fn sh_sscanf_s(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let (src, f) = (self.m.r32(r.esp + 4), self.m.r32(r.esp + 8));
        let input = self.host_cstr(src).into_bytes();
        let fmt = self.host_cstr(f).into_bytes();
        let mut ap = r.esp + 12;
        let (mut i, mut k, mut n) = (0usize, 0usize, 0i32);
        let mut ended = false;
        while k < fmt.len() {
            let c = fmt[k];
            k += 1;
            if c.is_ascii_whitespace() {
                while i < input.len() && input[i].is_ascii_whitespace() {
                    i += 1;
                }
                continue;
            }
            if c != b'%' {
                if input.get(i) != Some(&c) {
                    break;
                }
                i += 1;
                continue;
            }
            let Some(&conv) = fmt.get(k) else { break };
            k += 1;
            match conv {
                b's' => {
                    while i < input.len() && input[i].is_ascii_whitespace() {
                        i += 1;
                    }
                    if i >= input.len() {
                        ended = true;
                        break;
                    }
                    let (buf, size) = (self.m.r32(ap), self.m.r32(ap + 4));
                    ap += 8;
                    let st = i;
                    while i < input.len() && !input[i].is_ascii_whitespace() {
                        i += 1;
                    }
                    if (i - st) as u32 >= size {
                        // too long for the buffer: an empty string, the scan ends
                        if size > 0 {
                            self.m.w8(buf, 0);
                        }
                        break;
                    }
                    for (j, &b) in input[st..i].iter().enumerate() {
                        self.m.w8(buf + j as u32, b);
                    }
                    self.m.w8(buf + (i - st) as u32, 0);
                    n += 1;
                }
                b'c' => {
                    if i >= input.len() {
                        ended = true;
                        break;
                    }
                    let buf = self.m.r32(ap);
                    ap += 8;
                    self.m.w8(buf, input[i]);
                    i += 1;
                    n += 1;
                }
                b'd' => {
                    while i < input.len() && input[i].is_ascii_whitespace() {
                        i += 1;
                    }
                    if i >= input.len() {
                        ended = true;
                        break;
                    }
                    let st = i;
                    if input[i] == b'-' || input[i] == b'+' {
                        i += 1;
                    }
                    let ds = i;
                    while i < input.len() && input[i].is_ascii_digit() {
                        i += 1;
                    }
                    if i == ds {
                        break;
                    }
                    let v: i64 = std::str::from_utf8(&input[st..i]).ok().and_then(|t| t.parse().ok()).unwrap_or(0);
                    let p = self.m.r32(ap);
                    ap += 4;
                    self.m.w32(p, v as i32 as u32);
                    n += 1;
                }
                _ => return Err(Gap::Fn(0x005D_29F4)),
            }
        }
        r.eax = if n == 0 && ended { u32::MAX } else { n as u32 };
        r.esp += 4;
        Ok(())
    }

    /// _CIsqrt 0x606210: st(0) = sqrt(st(0))
    pub(super) fn sh_cisqrt(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let v = self.fpu.last_mut().ok_or(Gap::Fn(0x0060_6210))?;
        *v = v.sqrt();
        r.esp += 4;
        Ok(())
    }

    /// _CIpow 0x6064E0: st(1) to the power st(0), both popped, the result pushed
    pub(super) fn sh_cipow(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let e = self.fpu.pop().ok_or(Gap::Fn(0x0060_64E0))?;
        let b = self.fpu.pop().ok_or(Gap::Fn(0x0060_64E0))?;
        self.fpu.push(b.powf(e));
        r.esp += 4;
        Ok(())
    }

    /// ceil 0x5D3C00 (cdecl double): the result in st(0)
    pub(super) fn sh_ceil(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let v = f64::from_bits((self.m.r32(r.esp + 4) as u64) | ((self.m.r32(r.esp + 8) as u64) << 32));
        self.fpu.push(v.ceil());
        r.esp += 4;
        Ok(())
    }

    /// _CIexp 0x60681C: st(0) = e^st(0)
    pub(super) fn sh_ciexp(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let v = self.fpu.last_mut().ok_or(Gap::Fn(0x0060_681C))?;
        *v = v.exp();
        r.esp += 4;
        Ok(())
    }

    /// _CIlog 0x606390: st(0) = ln st(0)
    pub(super) fn sh_cilog(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let v = self.fpu.last_mut().ok_or(Gap::Fn(0x0060_6390))?;
        *v = v.ln();
        r.esp += 4;
        Ok(())
    }

    /// _ftol2 0x5DB560: st(0) popped, truncated toward zero into EDX:EAX
    pub(super) fn sh_ftol(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let v = self.fpu.pop().ok_or(Gap::Fn(0x005D_B560))?;
        let t = v.trunc() as i64 as u64;
        r.eax = t as u32;
        r.edx = (t >> 32) as u32;
        r.esp += 4;
        Ok(())
    }

    /// __getptd_noexit 0x5DCCFE: the C runtime's per-thread data. Its fiber-local slot is set
    /// up by the runtime's startup, which never ran here: one block (0x214, zeroed) made on
    /// first use as the runtime makes it (__initptd 0x5DCC3F with no locale, +0 the thread id,
    /// +4 -1) and kept
    pub(super) fn sh_getptd_noexit(&mut self, r: &mut Regs) -> Result<(), Gap> {
        if self.ptd == 0 {
            let p = self.malloc(0x214)?;
            self.memset(p, 0, 0x214);
            self.gen_call(0x005D_CC3F, Regs::default(), &[p, 0])?;
            self.m.w32(p, 1);
            self.m.w32(p + 4, u32::MAX);
            self.ptd = p;
        }
        r.eax = self.ptd;
        r.esp += 4;
        Ok(())
    }

    /// _lock 0x5DB946 / _unlock 0x5DB86E (cdecl lock number): one thread, nothing to lock
    pub(super) fn sh_crt_lock(&mut self, r: &mut Regs) -> Result<(), Gap> {
        r.esp += 4;
        Ok(())
    }

    /// The two 64-bit stack arguments of the compiler's long-long helpers (dividend, divisor)
    fn i64_args(&mut self, r: &Regs) -> (u64, u64) {
        let q = |m: &mut super::mem::Mem, a: u32| (m.r32(a) as u64) | ((m.r32(a + 4) as u64) << 32);
        (q(&mut self.m, r.esp + 4), q(&mut self.m, r.esp + 12))
    }

    /// The compiler's 64-bit division helpers (stdcall, 16 bytes of arguments): __aulldvrm
    /// 0x5E5280 / __alldvrm 0x5EE130 (quotient EDX:EAX, remainder EBX:ECX), __aulldiv 0x5E1530
    /// / __alldiv 0x5DB650 (quotient), __aullrem 0x606760 / __allrem 0x5E1470 (remainder); `kind`
    /// bit 0 signed, bit 1 the quotient, bit 2 the remainder in EDX:EAX
    fn div64(&mut self, r: &mut Regs, at: u32, kind: u32) -> Result<(), Gap> {
        let (a, b) = self.i64_args(r);
        if b == 0 {
            return Err(Gap::Insn(at));
        }
        let (q, m) = if kind & 1 != 0 {
            let (a, b) = (a as i64, b as i64);
            (a.wrapping_div(b) as u64, a.wrapping_rem(b) as u64)
        } else {
            (a / b, a % b)
        };
        let v = if kind & 4 != 0 { m } else { q };
        r.eax = v as u32;
        r.edx = (v >> 32) as u32;
        if at == 0x005E_5280 || at == 0x005E_E130 {
            r.ecx = m as u32;
            r.ebx = (m >> 32) as u32;
        }
        r.esp += 4 + 16;
        Ok(())
    }

    pub(super) fn sh_aulldvrm(&mut self, r: &mut Regs) -> Result<(), Gap> {
        self.div64(r, 0x005E_5280, 2)
    }

    pub(super) fn sh_alldvrm(&mut self, r: &mut Regs) -> Result<(), Gap> {
        self.div64(r, 0x005E_E130, 3)
    }

    pub(super) fn sh_aulldiv(&mut self, r: &mut Regs) -> Result<(), Gap> {
        self.div64(r, 0x005E_1530, 2)
    }

    pub(super) fn sh_alldiv(&mut self, r: &mut Regs) -> Result<(), Gap> {
        self.div64(r, 0x005D_B650, 3)
    }

    pub(super) fn sh_aullrem(&mut self, r: &mut Regs) -> Result<(), Gap> {
        self.div64(r, 0x0060_6760, 4)
    }

    pub(super) fn sh_allrem(&mut self, r: &mut Regs) -> Result<(), Gap> {
        self.div64(r, 0x005E_1470, 5)
    }

    /// __security_check_cookie 0x5D956B (ECX): equal to the cookie (0x696330) returns; a
    /// smashed frame is WA's own fatal error (__report_gsfailure), a Gap here
    pub(super) fn sh_check_cookie(&mut self, r: &mut Regs) -> Result<(), Gap> {
        if r.ecx != self.m.r32(0x0069_6330) {
            return Err(Gap::Insn(0x005D_9575));
        }
        r.esp += 4;
        Ok(())
    }

    /// fprintf 0x5D692D (cdecl FILE, format, ...): formatted as sprintf does (its arguments sit
    /// where sprintf's do, the FILE in the buffer's place) into a scratch buffer, then written
    pub(super) fn sh_fprintf(&mut self, r: &mut Regs) -> Result<(), Gap> {
        if self.fmt_buf == 0 {
            self.fmt_buf = self.malloc(0x1_0000)?;
        }
        let h = self.m.r32(r.esp + 4);
        self.m.w32(r.esp + 4, self.fmt_buf);
        let mut t = *r;
        let res = self.sh_sprintf(&mut t);
        self.m.w32(r.esp + 4, h);
        res?;
        let n = t.eax;
        let bytes = self.m.bytes(self.fmt_buf, n);
        let f = self.files.get_mut(&h).ok_or(Gap::Fn(0x005D_692D))?;
        let d = Arc::make_mut(&mut f.data);
        if d.len() < f.pos + bytes.len() {
            d.resize(f.pos + bytes.len(), 0);
        }
        d[f.pos..f.pos + bytes.len()].copy_from_slice(&bytes);
        f.pos += bytes.len();
        r.eax = n;
        r.esp += 4;
        Ok(())
    }

    /// fputs 0x5D7FE7 (cdecl string, FILE): the string written; 0
    pub(super) fn sh_fputs(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let (p, h) = (self.m.r32(r.esp + 4), self.m.r32(r.esp + 8));
        let bytes = self.host_cstr(p).into_bytes();
        let f = self.files.get_mut(&h).ok_or(Gap::Fn(0x005D_7FE7))?;
        let d = Arc::make_mut(&mut f.data);
        if d.len() < f.pos + bytes.len() {
            d.resize(f.pos + bytes.len(), 0);
        }
        d[f.pos..f.pos + bytes.len()].copy_from_slice(&bytes);
        f.pos += bytes.len();
        r.eax = 0;
        r.esp += 4;
        Ok(())
    }

    /// __get_osfhandle 0x5D7273 (cdecl fd): the engine's files have no OS handle (-1; WA's
    /// callers then skip what they wanted it for: pre-sizing a file)
    pub(super) fn sh_get_osfhandle(&mut self, r: &mut Regs) -> Result<(), Gap> {
        r.eax = u32::MAX;
        r.esp += 4;
        Ok(())
    }

    /// fflush 0x5D3792 (cdecl FILE)
    pub(super) fn sh_fflush(&mut self, r: &mut Regs) -> Result<(), Gap> {
        r.eax = 0;
        r.esp += 4;
        Ok(())
    }
}

/// A stdcall / cdecl return: pop the return address and `n` arguments, EAX = `v`
pub(super) fn ret(r: &mut Regs, n: u32, v: u32) {
    r.eax = v;
    r.esp += 4 + 4 * n;
}
