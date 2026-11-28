//! Part of wagen.rs (generated: do not edit).

use crate::wa::call::Regs;
use crate::wa::{Gap, Wa};

impl Wa {
    /// WA 0x5ccfbd (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5ccfbd(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5CCFBD, 0);
        let mut pc = 0x5CCFBDu32;
        loop {
            match pc {
            0x5CCFBD => {
                { let v = self.m.r32(esp.wrapping_add(4)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x40; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A1C8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CCFC9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CCFC9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CCFBD, 0x5CCFC9);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5CCFD2; continue; }
                pc = 0x5CCFCD;
                continue;
            }
            0x5CCFCD => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CCFD2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0bad(&mut r) { self.gen_bt.push(0x5CCFD2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CCFBD, 0x5CCFD2);
                pc = 0x5CCFD2;
                continue;
            }
            0x5CCFD2 => {
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5ccfe5 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5ccfe5(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5CCFE5, 0);
        let mut pc = 0x5CCFE5u32;
        loop {
            match pc {
            0x5CCFE5 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = esi.wrapping_add(0x1C);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A1D4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CCFF4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CCFF4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CCFE5, 0x5CCFF4);
                edi = self.m.r32(esp.wrapping_add(0x10));
                fl_a = edi & edi; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x5CD023; continue; }
                pc = 0x5CCFFC;
                continue;
            }
            0x5CCFFC => {
                fl_a = edi; fl_b = self.m.r32(esi.wrapping_add(0xC));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5CD023; continue; }
                pc = 0x5CD001;
                continue;
            }
            0x5CD001 => {
                { let v = self.m.r32(esi); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A1D0);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CD009);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CD009); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CCFE5, 0x5CD009);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5CD023; continue; }
                pc = 0x5CD00D;
                continue;
            }
            0x5CD00D => {
                fl_a = edi; fl_b = self.m.r32(eax.wrapping_add(8));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5CD023; continue; }
                pc = 0x5CD012;
                continue;
            }
            0x5CD012 => {
                eax = self.m.r32(eax.wrapping_add(0xC));
                edi = self.m.r32(eax.wrapping_add(edi.wrapping_mul(4)));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A1CC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CD01F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CD01F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CCFE5, 0x5CD01F);
                eax = edi;
                pc = 0x5CD02C;
                continue;
            }
            0x5CD023 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A1CC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CD02A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CD02A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CCFE5, 0x5CD02A);
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5CD02C;
                continue;
            }
            0x5CD02C => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5cd04c (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5cd04c(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5CD04C, 0);
        let mut pc = 0x5CD04Cu32;
        loop {
            match pc {
            0x5CD04C => {
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x609A60;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CD058);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d95ad(&mut r) { self.gen_bt.push(0x5CD058); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CD04C, 0x5CD058);
                esi = ecx;
                eax = self.m.r32(esi);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5CD081; continue; }
                pc = 0x5CD060;
                continue;
            }
            0x5CD060 => {
                { let v = 0x10; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CD067);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5cddd3(&mut r) { self.gen_bt.push(0x5CD067); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CD04C, 0x5CD067);
                eax = self.m.r32(esi);
                { let v = (self.m.r32(ebp.wrapping_sub(4)) & 0); self.m.w32(ebp.wrapping_sub(4), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5CD076; continue; }
                pc = 0x5CD071;
                continue;
            }
            0x5CD071 => {
                let tgt = self.m.r32(ebp.wrapping_add(8));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CD074);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CD074); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CD04C, 0x5CD074);
                self.m.w32(esi, (eax));
                pc = 0x5CD076;
                continue;
            }
            0x5CD076 => {
                { let v = (self.m.r32(ebp.wrapping_sub(4)) | 0xFFFFFFFF); self.m.w32(ebp.wrapping_sub(4), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                { let v = 0x10; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CD081);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5cde40(&mut r) { self.gen_bt.push(0x5CD081); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CD04C, 0x5CD081);
                pc = 0x5CD081;
                continue;
            }
            0x5CD081 => {
                eax = self.m.r32(esi);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CD088);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9619(&mut r) { self.gen_bt.push(0x5CD088); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CD04C, 0x5CD088);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5cd0c3 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5cd0c3(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5CD0C3, 0);
        let mut pc = 0x5CD0C3u32;
        loop {
            match pc {
            0x5CD0C3 => {
                fl_a = self.m.r32(esp.wrapping_add(4)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5CD0CF; continue; }
                pc = 0x5CD0CA;
                continue;
            }
            0x5CD0CA => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CD0CF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0be1(&mut r) { self.gen_bt.push(0x5CD0CF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CD0C3, 0x5CD0CF);
                pc = 0x5CD0CF;
                continue;
            }
            0x5CD0CF => {
                eax = self.m.r32(ecx.wrapping_add(4));
                let addo = self.m.r32(esp.wrapping_add(4));
                eax = eax.wrapping_add(self.m.r32(esp.wrapping_add(4)));
                fl_a = eax; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5cd0d9 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5cd0d9(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5CD0D9, 0);
        let mut pc = 0x5CD0D9u32;
        loop {
            match pc {
            0x5CD0D9 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0xC));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CD0E7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5cd0c3(&mut r) { self.gen_bt.push(0x5CD0E7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CD0D9, 0x5CD0E7);
                ecx = self.m.r32(esi);
                self.m.w32(eax, (ecx));
                self.m.w32(esi, (edi));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5cd158 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5cd158(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5CD158, 0);
        let mut pc = 0x5CD158u32;
        loop {
            match pc {
            0x5C0BAD => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x680018; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(4);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_sub(4), (0x695180));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C0BC6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d8c87(&mut r) { self.gen_bt.push(0x5C0BC6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CD158, 0x5C0BC6);
                return Err(Gap::Insn(0x5C0BC6));
            }
            0x5CD158 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                eax = esi.wrapping_add(0x1C);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x14), (eax));
                let tgt = self.m.r32(0x61A1D4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CD16D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CD16D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CD158, 0x5CD16D);
                eax = self.m.r32(esi.wrapping_add(4));
                edi = self.m.r32(esi.wrapping_add(8));
                fl_a = edi; fl_b = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5CD184; continue; }
                pc = 0x5CD177;
                continue;
            }
            0x5CD177 => {
                ecx = self.m.r32(esi.wrapping_add(0x10));
                fl_a = (((self.m.r8(ecx.wrapping_add(edi.wrapping_mul(8))) as u32) & 1) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5CD23C; continue; }
                pc = 0x5CD184;
                continue;
            }
            0x5CD184 => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = 0;
                fl_a = eax; fl_b = edi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5CD1A6; continue; }
                pc = 0x5CD18B;
                continue;
            }
            0x5CD18B => {
                ecx = self.m.r32(esi.wrapping_add(0x10));
                let addo = 8;
                ecx = ecx.wrapping_add(8);
                fl_a = ecx; fl_b = addo;
                pc = 0x5CD191;
                continue;
            }
            0x5CD191 => {
                fl_a = (((self.m.r8(ecx) as u32) & 1) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5CD19E; continue; }
                pc = 0x5CD196;
                continue;
            }
            0x5CD196 => {
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = 0;
                let addo = 8;
                ecx = ecx.wrapping_add(8);
                fl_a = ecx; fl_b = addo;
                fl_a = edi; fl_b = eax;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5CD191; continue; }
                pc = 0x5CD19E;
                continue;
            }
            0x5CD19E => {
                fl_a = edi; fl_b = eax;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5CD23C; continue; }
                pc = 0x5CD1A6;
                continue;
            }
            0x5CD1A6 => {
                ebp = eax.wrapping_add(0x20);
                eax = self.m.r32(esi.wrapping_add(0x10));
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5CD1C5; continue; }
                pc = 0x5CD1B0;
                continue;
            }
            0x5CD1B0 => {
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CD1B8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_598da0(&mut r) { self.gen_bt.push(0x5CD1B8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CD158, 0x5CD1B8);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A3A4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CD1C3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CD1C3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CD158, 0x5CD1C3);
                pc = 0x5CD1EC;
                continue;
            }
            0x5CD1C5 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A1DC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CD1CC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CD1CC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CD158, 0x5CD1CC);
                ebx = eax;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A3A0);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CD1D5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CD1D5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CD158, 0x5CD1D5);
                { let v = 0x2002; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CD1E2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_598da0(&mut r) { self.gen_bt.push(0x5CD1E2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CD158, 0x5CD1E2);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A1D8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CD1EC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CD1EC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CD158, 0x5CD1EC);
                pc = 0x5CD1EC;
                continue;
            }
            0x5CD1EC => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5CD214; continue; }
                pc = 0x5CD1F0;
                continue;
            }
            0x5CD1F0 => {
                esi = self.m.r32(esi.wrapping_add(0x10));
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x5CD205; continue; }
                pc = 0x5CD1F7;
                continue;
            }
            0x5CD1F7 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A1DC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CD1FE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CD1FE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CD158, 0x5CD1FE);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A398);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CD205);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CD205); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CD158, 0x5CD205);
                pc = 0x5CD205;
                continue;
            }
            0x5CD205 => {
                { let v = self.m.r32(esp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A1CC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CD20F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CD20F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CD158, 0x5CD20F);
                pc = 0x5C0BAD;
                continue;
            }
            0x5CD214 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A398);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CD21B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CD21B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CD158, 0x5CD21B);
                ebx = eax;
                eax = self.m.r32(esi.wrapping_add(4));
                ecx = ebp;
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                fl_c = ((ecx as u64) >> (32 - 3)) as u32 & 1;
                ecx = ecx.wrapping_shl(3 & 31);
                fl_a = ecx; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx.wrapping_add(eax.wrapping_mul(8));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CD233);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x5CD233); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CD158, 0x5CD233);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esi.wrapping_add(4), (ebp));
                self.m.w32(esi.wrapping_add(0x10), (ebx));
                pc = 0x5CD23C;
                continue;
            }
            0x5CD23C => {
                fl_a = edi; fl_b = self.m.r32(esi.wrapping_add(0xC));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5CD247; continue; }
                pc = 0x5CD241;
                continue;
            }
            0x5CD241 => {
                eax = edi.wrapping_add(1);
                self.m.w32(esi.wrapping_add(0xC), (eax));
                pc = 0x5CD247;
                continue;
            }
            0x5CD247 => {
                eax = self.m.r32(esi.wrapping_add(0x10));
                { let v = self.m.r32(esp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = eax.wrapping_add(edi.wrapping_mul(8));
                { let v = (self.m.r32(eax) | 1); self.m.w32(eax, v); }
                fl_a = self.m.r32(eax); fl_b = 0;
                eax = edi.wrapping_add(1);
                self.m.w32(esi.wrapping_add(8), (eax));
                let tgt = self.m.r32(0x61A1CC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CD260);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CD260); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CD158, 0x5CD260);
                eax = edi;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5cd268 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5cd268(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5CD268, 0);
        let mut pc = 0x5CD268u32;
        loop {
            match pc {
            0x5C0BAD => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x680018; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(4);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_sub(4), (0x695180));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C0BC6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d8c87(&mut r) { self.gen_bt.push(0x5C0BC6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CD268, 0x5C0BC6);
                return Err(Gap::Insn(0x5C0BC6));
            }
            0x5CD268 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                self.m.w32(esi.wrapping_add(0x14), (eax));
                self.m.w32(esi.wrapping_add(0x18), (4));
                self.m.w32(esi.wrapping_add(4), (eax));
                self.m.w32(esi.wrapping_add(8), (1));
                self.m.w32(esi.wrapping_add(0xC), (eax));
                self.m.w32(esi.wrapping_add(0x10), (eax));
                let tgt = self.m.r32(0x61A1E4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CD28D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CD28D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CD268, 0x5CD28D);
                fl_a = eax; fl_b = 0xFFFFFFFF;
                self.m.w32(esi, (eax));
                if fl_a != fl_b { pc = 0x5CD299; continue; }
                pc = 0x5CD294;
                continue;
            }
            0x5CD294 => {
                pc = 0x5C0BAD;
                continue;
            }
            0x5CD299 => {
                eax = esi.wrapping_add(0x1C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A1E0);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CD2A3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CD2A3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CD268, 0x5CD2A3);
                eax = esi;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5cd30a (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5cd30a(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5CD30A, 0);
        let mut pc = 0x5CD30Au32;
        loop {
            match pc {
            0x5CD30A => {
                { let v = 0x10; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x609A7B;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CD316);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d95ad(&mut r) { self.gen_bt.push(0x5CD316); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CD30A, 0x5CD316);
                edi = ecx;
                self.m.w32(ebp.wrapping_sub(0x18), (edi));
                esi = edi.wrapping_add(0x1C);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_sub(0x14), (esi));
                let tgt = self.m.r32(0x61A1D4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CD328);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CD328); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CD30A, 0x5CD328);
                eax = self.m.r32(ebp.wrapping_add(8));
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5CD430; continue; }
                pc = 0x5CD335;
                continue;
            }
            0x5CD335 => {
                fl_a = eax; fl_b = self.m.r32(edi.wrapping_add(0xC));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5CD430; continue; }
                pc = 0x5CD33E;
                continue;
            }
            0x5CD33E => {
                { let v = self.m.r32(edi); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A1D0);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CD346);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CD346); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CD30A, 0x5CD346);
                esi = eax;
                fl_a = esi; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5CD37C; continue; }
                pc = 0x5CD34C;
                continue;
            }
            0x5CD34C => {
                ecx = self.m.r32(ebp.wrapping_add(8));
                fl_a = ecx; fl_b = self.m.r32(esi.wrapping_add(8));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5CD419; continue; }
                pc = 0x5CD358;
                continue;
            }
            0x5CD358 => {
                fl_a = self.m.r32(ebp.wrapping_add(0xC)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x5CD419; continue; }
                pc = 0x5CD361;
                continue;
            }
            0x5CD361 => {
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x5CD3C1; continue; }
                pc = 0x5CD366;
                continue;
            }
            0x5CD366 => {
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(edi.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CD370);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_598da0(&mut r) { self.gen_bt.push(0x5CD370); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CD30A, 0x5CD370);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A1C8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CD37A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CD37A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CD30A, 0x5CD37A);
                pc = 0x5CD3D9;
                continue;
            }
            0x5CD37C => {
                { let v = 0x10; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_sub(4), (ebx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CD386);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ccfbd(&mut r) { self.gen_bt.push(0x5CD386); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CD30A, 0x5CD386);
                fl_a = eax; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5CD394; continue; }
                pc = 0x5CD38A;
                continue;
            }
            0x5CD38A => {
                self.m.w32(eax, (0x61E28C));
                esi = eax;
                pc = 0x5CD396;
                continue;
            }
            0x5CD394 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5CD396;
                continue;
            }
            0x5CD396 => {
                { let v = (self.m.r32(ebp.wrapping_sub(4)) | 0xFFFFFFFF); self.m.w32(ebp.wrapping_sub(4), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi.wrapping_add(0x14);
                self.m.w32(esi.wrapping_add(8), (ebx));
                self.m.w32(esi.wrapping_add(0xC), (ebx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CD3A9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5cd0d9(&mut r) { self.gen_bt.push(0x5CD3A9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CD30A, 0x5CD3A9);
                pc = 0x5CD361;
                continue;
            }
            0x5CD3C1 => {
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(edi.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CD3CD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_598da0(&mut r) { self.gen_bt.push(0x5CD3CD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CD30A, 0x5CD3CD);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esi.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A1EC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CD3D9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CD3D9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CD30A, 0x5CD3D9);
                pc = 0x5CD3D9;
                continue;
            }
            0x5CD3D9 => {
                fl_a = eax; fl_b = ebx;
                if fl_a != fl_b { pc = 0x5CD3EB; continue; }
                pc = 0x5CD3DD;
                continue;
            }
            0x5CD3DD => {
                { let v = self.m.r32(ebp.wrapping_sub(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A1CC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CD3E6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CD3E6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CD30A, 0x5CD3E6);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CD3EB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0bad(&mut r) { self.gen_bt.push(0x5CD3EB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CD30A, 0x5CD3EB);
                pc = 0x5CD3EB;
                continue;
            }
            0x5CD3EB => {
                ecx = self.m.r32(esi.wrapping_add(8));
                self.m.w32(esi.wrapping_add(0xC), (eax));
                edx = self.m.r32(edi.wrapping_add(0xC));
                fl_a = edx; fl_b = ecx;
                edx = edx.wrapping_sub(ecx);
                fl_c = ((edx as u64) >> (32 - 2)) as u32 & 1;
                edx = edx.wrapping_shl(2 & 31);
                fl_a = edx; fl_b = 0;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = eax.wrapping_add(ecx.wrapping_mul(4));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CD404);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x5CD404); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CD30A, 0x5CD404);
                eax = self.m.r32(edi.wrapping_add(0xC));
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(8), (eax));
                { let v = self.m.r32(edi); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A1E8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CD416);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CD416); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CD30A, 0x5CD416);
                ecx = self.m.r32(ebp.wrapping_add(8));
                pc = 0x5CD419;
                continue;
            }
            0x5CD419 => {
                eax = self.m.r32(esi.wrapping_add(0xC));
                fl_a = eax; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5CD42B; continue; }
                pc = 0x5CD420;
                continue;
            }
            0x5CD420 => {
                fl_a = ecx; fl_b = self.m.r32(esi.wrapping_add(8));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5CD42B; continue; }
                pc = 0x5CD425;
                continue;
            }
            0x5CD425 => {
                edx = self.m.r32(ebp.wrapping_add(0xC));
                self.m.w32(eax.wrapping_add(ecx.wrapping_mul(4)), (edx));
                pc = 0x5CD42B;
                continue;
            }
            0x5CD42B => {
                { let v = self.m.r32(ebp.wrapping_sub(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5CD431;
                continue;
            }
            0x5CD430 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5CD431;
                continue;
            }
            0x5CD431 => {
                let tgt = self.m.r32(0x61A1CC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CD437);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CD437); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CD30A, 0x5CD437);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CD43C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9619(&mut r) { self.gen_bt.push(0x5CD43C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CD30A, 0x5CD43C);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5cd543 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5cd543(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5CD543, 0);
        let mut pc = 0x5CD543u32;
        loop {
            match pc {
            0x5CD543 => {
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x609AA6;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CD54F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d957a(&mut r) { self.gen_bt.push(0x5CD54F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CD543, 0x5CD54F);
                esi = ecx;
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ebp.wrapping_add(8)); fl_b = eax;
                eax = (eax & !0xFF) | (((fl_a != fl_b) as u32) & 0xFF);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5CD562; continue; }
                pc = 0x5CD55D;
                continue;
            }
            0x5CD55D => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CD562);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0be1(&mut r) { self.gen_bt.push(0x5CD562); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CD543, 0x5CD562);
                pc = 0x5CD562;
                continue;
            }
            0x5CD562 => {
                fl_a = self.m.r32(esi); fl_b = 0;
                if fl_a != fl_b { pc = 0x5CD59D; continue; }
                pc = 0x5CD567;
                continue;
            }
            0x5CD567 => {
                ecx = self.m.r32(0x6B1D0C);
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x5CD592; continue; }
                pc = 0x5CD571;
                continue;
            }
            0x5CD571 => {
                ecx = 0x6B1D10;
                self.m.w32(ebp.wrapping_sub(0x10), (ecx));
                { let v = (self.m.r32(ebp.wrapping_sub(4)) & 0); self.m.w32(ebp.wrapping_sub(4), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CD582);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5cd268(&mut r) { self.gen_bt.push(0x5CD582); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CD543, 0x5CD582);
                { let v = (self.m.r32(ebp.wrapping_sub(4)) | 0xFFFFFFFF); self.m.w32(ebp.wrapping_sub(4), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                ecx = eax;
                self.m.w32(0x6B1D0C, (ecx));
                if fl_a == 0 { pc = 0x5CD55D; continue; }
                pc = 0x5CD592;
                continue;
            }
            0x5CD592 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CD597);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5cd158(&mut r) { self.gen_bt.push(0x5CD597); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CD543, 0x5CD597);
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(esi, (eax));
                if fl_a == 0 { pc = 0x5CD55D; continue; }
                pc = 0x5CD59D;
                continue;
            }
            0x5CD59D => {
                { let v = self.m.r32(esi); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(0x6B1D0C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CD5AA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ccfe5(&mut r) { self.gen_bt.push(0x5CD5AA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CD543, 0x5CD5AA);
                edi = eax;
                fl_a = edi & edi; fl_b = 0;
                if fl_a != 0 { pc = 0x5CD5C3; continue; }
                pc = 0x5CD5B0;
                continue;
            }
            0x5CD5B0 => {
                let tgt = self.m.r32(ebp.wrapping_add(8));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CD5B3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CD5B3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CD543, 0x5CD5B3);
                ecx = self.m.r32(0x6B1D0C);
                edi = eax;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esi); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CD5C3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5cd30a(&mut r) { self.gen_bt.push(0x5CD5C3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CD543, 0x5CD5C3);
                pc = 0x5CD5C3;
                continue;
            }
            0x5CD5C3 => {
                eax = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CD5CA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9619(&mut r) { self.gen_bt.push(0x5CD5CA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CD543, 0x5CD5CA);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5cdb34 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5cdb34(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5CDB34, 0);
        let mut pc = 0x5CDB34u32;
        loop {
            match pc {
            0x5C0BAD => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x680018; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(4);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_sub(4), (0x695180));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C0BC6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d8c87(&mut r) { self.gen_bt.push(0x5C0BC6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CDB34, 0x5C0BC6);
                return Err(Gap::Insn(0x5C0BC6));
            }
            0x5CDB34 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CDB3A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c7eb0(&mut r) { self.gen_bt.push(0x5CDB3A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CDB34, 0x5CDB3A);
                esi = eax;
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x5CDB7C; continue; }
                pc = 0x5CDB40;
                continue;
            }
            0x5CDB40 => {
                eax = self.m.r32(esi.wrapping_add(0xC));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5CDB7C; continue; }
                pc = 0x5CDB47;
                continue;
            }
            0x5CDB47 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CDB4D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db4b3(&mut r) { self.gen_bt.push(0x5CDB4D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CDB34, 0x5CDB4D);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp.wrapping_add(8));
                edx = ecx.wrapping_add(4);
                fl_a = eax; fl_b = edx;
                if fl_a > fl_b { pc = 0x5CDB67; continue; }
                pc = 0x5CDB59;
                continue;
            }
            0x5CDB59 => {
                { let v = self.m.r32(esi.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CDB61);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5CDB61); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CDB34, 0x5CDB61);
                { let v = (self.m.r32(esi.wrapping_add(0xC)) & 0); self.m.w32(esi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = 0;
                pc = 0x5CDB76;
                continue;
            }
            0x5CDB67 => {
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                fl_a = eax; fl_b = 4;
                eax = eax.wrapping_sub(4);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esi.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CDB75);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db3b5(&mut r) { self.gen_bt.push(0x5CDB75); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CDB34, 0x5CDB75);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5CDB76;
                continue;
            }
            0x5CDB76 => {
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5CDB7C => {
                pc = 0x5C0BAD;
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5cdb81 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5cdb81(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5CDB81, 0);
        let mut pc = 0x5CDB81u32;
        loop {
            match pc {
            0x5CDB81 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                fl_a = esp; fl_b = 0x24;
                esp = esp.wrapping_sub(0x24);
                eax = self.m.r32(0x696330);
                eax = eax ^ ebp;
                fl_a = eax; fl_b = 0;
                self.m.w32(ebp.wrapping_sub(4), (eax));
                eax = self.m.r32(ebp.wrapping_add(8));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ebp.wrapping_add(0xC));
                { let v = 0x20; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp.wrapping_sub(0x24);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A450);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CDBA5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CDBA5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CDB81, 0x5CDBA5);
                eax = ebp.wrapping_sub(0x24);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CDBAF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c21a0(&mut r) { self.gen_bt.push(0x5CDBAF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CDB81, 0x5CDBAF);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(ebp.wrapping_sub(4));
                eax = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                ecx = ecx ^ ebp;
                fl_a = ecx; fl_b = 0;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CDBC1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d956b(&mut r) { self.gen_bt.push(0x5CDBC1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CDB81, 0x5CDBC1);
                esp = ebp; ebp = self.m.r32(esp); esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5cdbc5 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5cdbc5(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5CDBC5, 0);
        let mut pc = 0x5CDBC5u32;
        loop {
            match pc {
            0x5CDBC5 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                fl_a = esp; fl_b = 0x10;
                esp = esp.wrapping_sub(0x10);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_add(0xC);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A60C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CDBDA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CDBDA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CDBC5, 0x5CDBDA);
                edi = self.m.r32(0x61A48C);
                { let v = 5; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5CDC25;
                continue;
            }
            0x5CDBE7 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A494);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CDBEE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CDBEE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CDBC5, 0x5CDBEE);
                fl_a = (((eax & 0xFFFF) & (eax & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5CDC22; continue; }
                pc = 0x5CDBF3;
                continue;
            }
            0x5CDBF3 => {
                { let v = 0xFFFFFFF0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A650);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CDBFC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CDBFC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CDBC5, 0x5CDBFC);
                fl_a = eax & 0x10000000; fl_b = 0;
                if fl_a == 0 { pc = 0x5CDC22; continue; }
                pc = 0x5CDC03;
                continue;
            }
            0x5CDC03 => {
                eax = ebp.wrapping_sub(0x10);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A620);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CDC0E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CDC0E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CDBC5, 0x5CDC0E);
                { let v = self.m.r32(ebp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(0x10);
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A610);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CDC1E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CDC1E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CDBC5, 0x5CDC1E);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5CDC33; continue; }
                pc = 0x5CDC22;
                continue;
            }
            0x5CDC22 => {
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5CDC25;
                continue;
            }
            0x5CDC25 => {
                let tgt = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CDC27);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CDC27); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CDBC5, 0x5CDC27);
                esi = eax;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5CDBE7; continue; }
                pc = 0x5CDC2D;
                continue;
            }
            0x5CDC2D => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp; ebp = self.m.r32(esp); esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5CDC33 => {
                eax = esi;
                pc = 0x5CDC2D;
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5cdc57 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5cdc57(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5CDC57, 0);
        let mut pc = 0x5CDC57u32;
        loop {
            match pc {
            0x5CDC57 => {
                eax = self.m.r32(esp.wrapping_add(4));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5CDC69; continue; }
                pc = 0x5CDC5F;
                continue;
            }
            0x5CDC5F => {
                { let v = (self.m.r32(eax.wrapping_add(4)) & 0); self.m.w32(eax.wrapping_add(4), v); }
                fl_a = self.m.r32(eax.wrapping_add(4)); fl_b = 0;
                self.m.w32(eax, (0x61E2F0));
                pc = 0x5CDC69;
                continue;
            }
            0x5CDC69 => {
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5cdc6c (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5cdc6c(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5CDC6C, 0);
        let mut pc = 0x5CDC6Cu32;
        loop {
            match pc {
            0x5CDC6C => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x609834;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CDC78);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d957a(&mut r) { self.gen_bt.push(0x5CDC78); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CDC6C, 0x5CDC78);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CDC7D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c8424(&mut r) { self.gen_bt.push(0x5CDC7D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CDC6C, 0x5CDC7D);
                esi = eax;
                fl_a = self.m.r32(esi.wrapping_add(0x18)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5CDCD5; continue; }
                pc = 0x5CDC85;
                continue;
            }
            0x5CDC85 => {
                fl_a = self.m.r32(ebp.wrapping_add(8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5CDCD5; continue; }
                pc = 0x5CDC8B;
                continue;
            }
            0x5CDC8B => {
                { let v = 0x5CDB34; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CDC95);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0aa6(&mut r) { self.gen_bt.push(0x5CDC95); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CDC6C, 0x5CDC95);
                { let v = 0x60; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CDC9E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ab8(&mut r) { self.gen_bt.push(0x5CDC9E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CDC6C, 0x5CDC9E);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = eax;
                self.m.w32(ebp.wrapping_add(8), (ecx));
                { let v = (self.m.r32(ebp.wrapping_sub(4)) & 0); self.m.w32(ebp.wrapping_sub(4), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x5CDCC6; continue; }
                pc = 0x5CDCAC;
                continue;
            }
            0x5CDCAC => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x5CA19B; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x5CDC57; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x61E2D0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CDCC4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ce168(&mut r) { self.gen_bt.push(0x5CDCC4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CDC6C, 0x5CDCC4);
                pc = 0x5CDCC8;
                continue;
            }
            0x5CDCC6 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5CDCC8;
                continue;
            }
            0x5CDCC8 => {
                { let v = (self.m.r32(ebp.wrapping_sub(4)) | 0xFFFFFFFF); self.m.w32(ebp.wrapping_sub(4), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x18), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CDCD5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0aa6(&mut r) { self.gen_bt.push(0x5CDCD5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CDC6C, 0x5CDCD5);
                pc = 0x5CDCD5;
                continue;
            }
            0x5CDCD5 => {
                eax = self.m.r32(esi.wrapping_add(0x18));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CDCDD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9619(&mut r) { self.gen_bt.push(0x5CDCDD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CDC6C, 0x5CDCDD);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5cdce0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5cdce0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5CDCE0, 0);
        let mut pc = 0x5CDCE0u32;
        loop {
            match pc {
            0x5CDCE0 => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CDCE7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5cdc6c(&mut r) { self.gen_bt.push(0x5CDCE7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CDCE0, 0x5CDCE7);
                ecx = eax;
                pc = 0x5CE1F1;
                continue;
            }
            0x5CE1F1 => {
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x609AF1;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CE1FD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d95ad(&mut r) { self.gen_bt.push(0x5CE1FD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CDCE0, 0x5CE1FD);
                esi = ecx;
                edi = self.m.r32(ebp.wrapping_add(8));
                fl_a = edi & edi; fl_b = 0;
                if fl_a != 0 { pc = 0x5CE210; continue; }
                pc = 0x5CE206;
                continue;
            }
            0x5CE206 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5CE208;
                continue;
            }
            0x5CE208 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CE20D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9619(&mut r) { self.gen_bt.push(0x5CE20D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CDCE0, 0x5CE20D);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5CE210 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi.wrapping_add(0x1C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CE219);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5cdf36(&mut r) { self.gen_bt.push(0x5CE219); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CDCE0, 0x5CE219);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5CE208; continue; }
                pc = 0x5CE21D;
                continue;
            }
            0x5CE21D => {
                ecx = esi.wrapping_add(0x38);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CE226);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5cdf36(&mut r) { self.gen_bt.push(0x5CE226); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CDCE0, 0x5CE226);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5CE23C; continue; }
                pc = 0x5CE22A;
                continue;
            }
            0x5CE22A => {
                ecx = self.m.r32(esi.wrapping_add(0x58));
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                self.m.w32(ecx, (edi));
                fl_a = self.m.r32(esi.wrapping_add(0x5C)); fl_b = 2;
                if fl_a != fl_b { pc = 0x5CE208; continue; }
                pc = 0x5CE237;
                continue;
            }
            0x5CE237 => {
                self.m.w32(ecx.wrapping_add(4), (edi));
                pc = 0x5CE208;
                continue;
            }
            0x5CE23C => {
                { let v = 0x5CDB34; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CE246);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0aa6(&mut r) { self.gen_bt.push(0x5CE246); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CDCE0, 0x5CE246);
                { let v = (self.m.r32(ebp.wrapping_sub(4)) & 0); self.m.w32(ebp.wrapping_sub(4), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                ecx = esi.wrapping_add(4);
                self.m.w32(ebp.wrapping_add(8), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CE255);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0387(&mut r) { self.gen_bt.push(0x5CE255); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CDCE0, 0x5CE255);
                ebx = eax;
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a != 0 { pc = 0x5CE260; continue; }
                pc = 0x5CE25B;
                continue;
            }
            0x5CE25B => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CE260);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0bad(&mut r) { self.gen_bt.push(0x5CE260); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CDCE0, 0x5CE260);
                pc = 0x5CE260;
                continue;
            }
            0x5CE260 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(esi.wrapping_add(0x14));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CE264);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CE264); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CDCE0, 0x5CE264);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi.wrapping_add(0x38);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CE26D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ce0e8(&mut r) { self.gen_bt.push(0x5CE26D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CDCE0, 0x5CE26D);
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = (self.m.r32(ebp.wrapping_sub(4)) | 0xFFFFFFFF); self.m.w32(ebp.wrapping_sub(4), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                self.m.w32(eax, (ebx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CE27B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0aa6(&mut r) { self.gen_bt.push(0x5CE27B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CDCE0, 0x5CE27B);
                eax = self.m.r32(esi.wrapping_add(0x58));
                let addo = ebx;
                eax = eax.wrapping_add(ebx);
                fl_a = eax; fl_b = addo;
                self.m.w32(eax, (edi));
                fl_a = self.m.r32(esi.wrapping_add(0x5C)); fl_b = 2;
                if fl_a != fl_b { pc = 0x5CE28B; continue; }
                pc = 0x5CE288;
                continue;
            }
            0x5CE288 => {
                self.m.w32(eax.wrapping_add(4), (edi));
                pc = 0x5CE28B;
                continue;
            }
            0x5CE28B => {
                eax = ebx;
                pc = 0x5CE208;
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5cdd6a (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5cdd6a(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5CDD6A, 0);
        let mut pc = 0x5CDD6Au32;
        loop {
            match pc {
            0x5CDD6A => {
                fl_a = self.m.r32(0x6B1DA0); fl_b = 0;
                if fl_a != fl_b { pc = 0x5CDD88; continue; }
                pc = 0x5CDD73;
                continue;
            }
            0x5CDD73 => {
                { let v = 0x6B1F40; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(0x6B1DA0, (1));
                let tgt = self.m.r32(0x61A1E0);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CDD88);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CDD88); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CDD6A, 0x5CDD88);
                pc = 0x5CDD88;
                continue;
            }
            0x5CDD88 => {
                eax = self.m.r32(0x6B1DA0);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5cddd3 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5cddd3(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5CDDD3, 0);
        let mut pc = 0x5CDDD3u32;
        loop {
            match pc {
            0x5CDDD3 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(8));
                fl_a = edi; fl_b = 0x11;
                if fl_a < fl_b { pc = 0x5CDDE2; continue; }
                pc = 0x5CDDDD;
                continue;
            }
            0x5CDDDD => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CDDE2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0be1(&mut r) { self.gen_bt.push(0x5CDDE2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CDDD3, 0x5CDDE2);
                pc = 0x5CDDE2;
                continue;
            }
            0x5CDDE2 => {
                fl_a = self.m.r32(0x6B1DA0); fl_b = 0;
                if fl_a != fl_b { pc = 0x5CDDF0; continue; }
                pc = 0x5CDDEB;
                continue;
            }
            0x5CDDEB => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CDDF0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5cdd6a(&mut r) { self.gen_bt.push(0x5CDDF0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CDDD3, 0x5CDDF0);
                pc = 0x5CDDF0;
                continue;
            }
            0x5CDDF0 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(0x61A1D4);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = edi.wrapping_mul(4).wrapping_add(0x6B1F58);
                fl_a = self.m.r32(esi); fl_b = 0;
                ebp = 0x6B1DA8;
                if fl_a != fl_b { pc = 0x5CDE31; continue; }
                pc = 0x5CDE0A;
                continue;
            }
            0x5CDE0A => {
                { let v = 0x6B1F40; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CDE11);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CDE11); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CDDD3, 0x5CDE11);
                fl_a = self.m.r32(esi); fl_b = 0;
                if fl_a != fl_b { pc = 0x5CDE26; continue; }
                pc = 0x5CDE16;
                continue;
            }
            0x5CDE16 => {
                eax = edi;
                eax = eax.wrapping_mul(0x18);
                let addo = ebp;
                eax = eax.wrapping_add(ebp);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A1E0);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CDE24);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CDE24); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CDDD3, 0x5CDE24);
                { let v = (self.m.r32(esi).wrapping_add(1)); self.m.w32(esi, v); }
                fl_a = self.m.r32(esi); fl_b = 0;
                pc = 0x5CDE26;
                continue;
            }
            0x5CDE26 => {
                { let v = 0x6B1F40; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A1CC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CDE31);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CDE31); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CDDD3, 0x5CDE31);
                pc = 0x5CDE31;
                continue;
            }
            0x5CDE31 => {
                edi = edi.wrapping_mul(0x18);
                let addo = ebp;
                edi = edi.wrapping_add(ebp);
                fl_a = edi; fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CDE39);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CDE39); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CDDD3, 0x5CDE39);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5cde40 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5cde40(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5CDE40, 0);
        let mut pc = 0x5CDE40u32;
        loop {
            match pc {
            0x5CDE40 => {
                eax = self.m.r32(esp.wrapping_add(4));
                fl_a = eax; fl_b = 0x11;
                if fl_a < fl_b { pc = 0x5CDE4E; continue; }
                pc = 0x5CDE49;
                continue;
            }
            0x5CDE49 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CDE4E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0be1(&mut r) { self.gen_bt.push(0x5CDE4E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CDE40, 0x5CDE4E);
                pc = 0x5CDE4E;
                continue;
            }
            0x5CDE4E => {
                eax = eax.wrapping_mul(0x18);
                let addo = 0x6B1DA8;
                eax = eax.wrapping_add(0x6B1DA8);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A1CC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CDE5D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CDE5D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CDE40, 0x5CDE5D);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5cde60 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5cde60(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5CDE60, 0);
        let mut pc = 0x5CDE60u32;
        loop {
            match pc {
            0x5CDE60 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0xC));
                fl_a = edi & edi; fl_b = 0;
                esi = ecx;
                if fl_a != 0 { pc = 0x5CDE6F; continue; }
                pc = 0x5CDE6C;
                continue;
            }
            0x5CDE6C => {
                { let v = 0x11; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5CDE6F;
                continue;
            }
            0x5CDE6F => {
                eax = self.m.r32(esi.wrapping_add(4));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5CDE81; continue; }
                pc = 0x5CDE76;
                continue;
            }
            0x5CDE76 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CDE7C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x5CDE7C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CDE60, 0x5CDE7C);
                { let v = (self.m.r32(esi.wrapping_add(4)) & 0); self.m.w32(esi.wrapping_add(4), v); }
                fl_a = self.m.r32(esi.wrapping_add(4)); fl_b = 0;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5CDE81;
                continue;
            }
            0x5CDE81 => {
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5CDEB2; continue; }
                pc = 0x5CDE88;
                continue;
            }
            0x5CDE88 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = edi;
                { let p = (eax as u64) * (edx as u64); eax = p as u32; edx = (p >> 32) as u32; fl_a = (edx != 0) as u32; fl_b = 0; }
                ecx = (ecx & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = ecx;
                ecx = 0u32.wrapping_sub(ecx);
                ecx = ecx | eax;
                fl_a = ecx; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CDE9E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ab8(&mut r) { self.gen_bt.push(0x5CDE9E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CDE60, 0x5CDE9E);
                ecx = edi;
                fl_c = ((ecx as u64) >> (32 - 2)) as u32 & 1;
                ecx = ecx.wrapping_shl(2 & 31);
                fl_a = ecx; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(4), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CDEAF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x5CDEAF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CDE60, 0x5CDEAF);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                pc = 0x5CDEB2;
                continue;
            }
            0x5CDEB2 => {
                self.m.w32(esi.wrapping_add(8), (edi));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5cdeba (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5cdeba(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5CDEBA, 0);
        let mut pc = 0x5CDEBAu32;
        loop {
            match pc {
            0x5CDEBA => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                eax = self.m.r32(esi.wrapping_add(4));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5CDECF; continue; }
                pc = 0x5CDEC4;
                continue;
            }
            0x5CDEC4 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CDECA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x5CDECA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CDEBA, 0x5CDECA);
                { let v = (self.m.r32(esi.wrapping_add(4)) & 0); self.m.w32(esi.wrapping_add(4), v); }
                fl_a = self.m.r32(esi.wrapping_add(4)); fl_b = 0;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5CDECF;
                continue;
            }
            0x5CDECF => {
                ecx = self.m.r32(esi.wrapping_add(0x14));
                { let v = (self.m.r32(esi.wrapping_add(0xC)) & 0); self.m.w32(esi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = 0;
                { let v = (self.m.r32(esi.wrapping_add(0x10)) & 0); self.m.w32(esi.wrapping_add(0x10), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x10)); fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CDEDF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5caa5e(&mut r) { self.gen_bt.push(0x5CDEDF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CDEBA, 0x5CDEDF);
                { let v = (self.m.r32(esi.wrapping_add(0x14)) & 0); self.m.w32(esi.wrapping_add(0x14), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x14)); fl_b = 0;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5cdee5 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5cdee5(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5CDEE5, 0);
        let mut pc = 0x5CDEE5u32;
        loop {
            match pc {
            0x5CDEE5 => {
                edx = self.m.r32(ecx.wrapping_add(0x10));
                eax = self.m.r32(esp.wrapping_add(4));
                self.m.w32(eax, (edx));
                { let v = (self.m.r32(ecx.wrapping_add(0xC)).wrapping_sub(1)); self.m.w32(ecx.wrapping_add(0xC), v); }
                fl_a = self.m.r32(ecx.wrapping_add(0xC)); fl_b = 0;
                self.m.w32(ecx.wrapping_add(0x10), (eax));
                if fl_a != 0 { pc = 0x5CDEFB; continue; }
                pc = 0x5CDEF6;
                continue;
            }
            0x5CDEF6 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CDEFB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5cdeba(&mut r) { self.gen_bt.push(0x5CDEFB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CDEE5, 0x5CDEFB);
                pc = 0x5CDEFB;
                continue;
            }
            0x5CDEFB => {
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5cdefe (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5cdefe(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5CDEFE, 0);
        let mut pc = 0x5CDEFEu32;
        loop {
            match pc {
            0x5CDEFE => {
                edx = self.m.r32(esp.wrapping_add(0xC));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(8));
                eax = esi;
                fl_c = (eax >> (4 - 1)) & 1;
                eax = (eax >> (4 & 31));
                fl_a = eax; fl_b = 0;
                self.m.w32(edx, (eax));
                edx = 0;
                fl_a = 0; fl_b = 0;
                { let n = ((edx as u64) << 32) | eax as u64; let d = self.m.r32(ecx.wrapping_add(8)) as u64; if d == 0 { return Err(Gap::Insn(0x5CDF10)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                eax = self.m.r32(esp.wrapping_add(0xC));
                self.m.w32(eax, (edx));
                ecx = self.m.r32(ecx.wrapping_add(4));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x5CDF30; continue; }
                pc = 0x5CDF20;
                continue;
            }
            0x5CDF20 => {
                eax = self.m.r32(ecx.wrapping_add(edx.wrapping_mul(4)));
                pc = 0x5CDF2C;
                continue;
            }
            0x5CDF25 => {
                fl_a = self.m.r32(eax.wrapping_add(4)); fl_b = esi;
                if fl_a == fl_b { pc = 0x5CDF32; continue; }
                pc = 0x5CDF2A;
                continue;
            }
            0x5CDF2A => {
                eax = self.m.r32(eax);
                pc = 0x5CDF2C;
                continue;
            }
            0x5CDF2C => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5CDF25; continue; }
                pc = 0x5CDF30;
                continue;
            }
            0x5CDF30 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5CDF32;
                continue;
            }
            0x5CDF32 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5cdf36 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5cdf36(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5CDF36, 0);
        let mut pc = 0x5CDF36u32;
        loop {
            match pc {
            0x5CDF36 => {
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x5CDF3F; continue; }
                pc = 0x5CDF3A;
                continue;
            }
            0x5CDF3A => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CDF3F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0be1(&mut r) { self.gen_bt.push(0x5CDF3F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CDF36, 0x5CDF3F);
                pc = 0x5CDF3F;
                continue;
            }
            0x5CDF3F => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ecx.wrapping_add(4));
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5CDF4B; continue; }
                pc = 0x5CDF47;
                continue;
            }
            0x5CDF47 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5CDF6D;
                continue;
            }
            0x5CDF4B => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0xC));
                eax = edi;
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_c = (eax >> (4 - 1)) & 1;
                eax = (eax >> (4 & 31));
                fl_a = eax; fl_b = 0;
                { let n = ((edx as u64) << 32) | eax as u64; let d = self.m.r32(ecx.wrapping_add(8)) as u64; if d == 0 { return Err(Gap::Insn(0x5CDF57)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                edx = self.m.r32(esi.wrapping_add(edx.wrapping_mul(4)));
                pc = 0x5CDF66;
                continue;
            }
            0x5CDF5F => {
                fl_a = self.m.r32(edx.wrapping_add(4)); fl_b = edi;
                if fl_a == fl_b { pc = 0x5CDF71; continue; }
                pc = 0x5CDF64;
                continue;
            }
            0x5CDF64 => {
                edx = self.m.r32(edx);
                pc = 0x5CDF66;
                continue;
            }
            0x5CDF66 => {
                fl_a = edx & edx; fl_b = 0;
                if fl_a != 0 { pc = 0x5CDF5F; continue; }
                pc = 0x5CDF6A;
                continue;
            }
            0x5CDF6A => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5CDF6C;
                continue;
            }
            0x5CDF6C => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5CDF6D;
                continue;
            }
            0x5CDF6D => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5CDF71 => {
                eax = self.m.r32(edx.wrapping_add(8));
                pc = 0x5CDF6C;
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5cdf9d (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5cdf9d(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5CDF9D, 0);
        let mut pc = 0x5CDF9Du32;
        loop {
            match pc {
            0x5CDF9D => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ecx.wrapping_add(4));
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5CDFA9; continue; }
                pc = 0x5CDFA5;
                continue;
            }
            0x5CDFA5 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5CDFCD;
                continue;
            }
            0x5CDFA9 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0xC));
                eax = edi;
                fl_c = (eax >> (4 - 1)) & 1;
                eax = (eax >> (4 & 31));
                fl_a = eax; fl_b = 0;
                edx = 0;
                fl_a = 0; fl_b = 0;
                { let n = ((edx as u64) << 32) | eax as u64; let d = self.m.r32(ecx.wrapping_add(8)) as u64; if d == 0 { return Err(Gap::Insn(0x5CDFB5)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                edx = esi.wrapping_add(edx.wrapping_mul(4));
                eax = self.m.r32(edx);
                pc = 0x5CDFC8;
                continue;
            }
            0x5CDFBF => {
                fl_a = self.m.r32(eax.wrapping_add(4)); fl_b = edi;
                if fl_a == fl_b { pc = 0x5CDFD1; continue; }
                pc = 0x5CDFC4;
                continue;
            }
            0x5CDFC4 => {
                edx = eax;
                eax = self.m.r32(eax);
                pc = 0x5CDFC8;
                continue;
            }
            0x5CDFC8 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5CDFBF; continue; }
                pc = 0x5CDFCC;
                continue;
            }
            0x5CDFCC => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5CDFCD;
                continue;
            }
            0x5CDFCD => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5CDFD1 => {
                esi = self.m.r32(eax);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(edx, (esi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CDFDB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5cdee5(&mut r) { self.gen_bt.push(0x5CDFDB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CDF9D, 0x5CDFDB);
                eax = 0;
                fl_a = 0; fl_b = 0;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                pc = 0x5CDFCC;
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5ce061 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5ce061(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5CE061, 0);
        let mut pc = 0x5CE061u32;
        loop {
            match pc {
            0x5CE061 => {
                eax = ecx;
                ecx = self.m.r32(esp.wrapping_add(4));
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx; fl_b = edx;
                self.m.w32(eax, (0x61E344));
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5CE076; continue; }
                pc = 0x5CE073;
                continue;
            }
            0x5CE073 => {
                { let v = 0xA; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5CE076;
                continue;
            }
            0x5CE076 => {
                self.m.w32(eax.wrapping_add(4), (edx));
                self.m.w32(eax.wrapping_add(8), (0x11));
                self.m.w32(eax.wrapping_add(0xC), (edx));
                self.m.w32(eax.wrapping_add(0x10), (edx));
                self.m.w32(eax.wrapping_add(0x14), (edx));
                self.m.w32(eax.wrapping_add(0x18), (ecx));
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5ce09a (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5ce09a(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5CE09A, 0);
        let mut pc = 0x5CE09Au32;
        loop {
            match pc {
            0x5CE09A => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                fl_a = self.m.r32(esi.wrapping_add(0x10)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5CE0D3; continue; }
                pc = 0x5CE0A3;
                continue;
            }
            0x5CE0A3 => {
                { let v = 0xC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esi.wrapping_add(0x18)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi.wrapping_add(0x14);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CE0B1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5caa2d(&mut r) { self.gen_bt.push(0x5CE0B1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CE09A, 0x5CE0B1);
                ecx = self.m.r32(esi.wrapping_add(0x18));
                edx = ecx;
                edx = edx.wrapping_mul(0xC);
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                ecx = ecx.wrapping_sub(1);
                fl_a = ecx; fl_b = 0;
                eax = eax.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(0xC);
                if (fl_a as i32) < 0 { pc = 0x5CE0D3; continue; }
                pc = 0x5CE0C3;
                continue;
            }
            0x5CE0C3 => {
                edx = self.m.r32(esi.wrapping_add(0x10));
                self.m.w32(eax, (edx));
                self.m.w32(esi.wrapping_add(0x10), (eax));
                ecx = ecx.wrapping_sub(1);
                fl_a = ecx; fl_b = 0;
                fl_a = eax; fl_b = 0xC;
                eax = eax.wrapping_sub(0xC);
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x5CE0C3; continue; }
                pc = 0x5CE0D3;
                continue;
            }
            0x5CE0D3 => {
                eax = self.m.r32(esi.wrapping_add(0x10));
                ecx = self.m.r32(eax);
                { let v = (self.m.r32(esi.wrapping_add(0xC)).wrapping_add(1)); self.m.w32(esi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = 0;
                self.m.w32(esi.wrapping_add(0x10), (ecx));
                { let v = (self.m.r32(eax.wrapping_add(4)) & 0); self.m.w32(eax.wrapping_add(4), v); }
                fl_a = self.m.r32(eax.wrapping_add(4)); fl_b = 0;
                { let v = (self.m.r32(eax.wrapping_add(8)) & 0); self.m.w32(eax.wrapping_add(8), v); }
                fl_a = self.m.r32(eax.wrapping_add(8)); fl_b = 0;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5ce0e8 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5ce0e8(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5CE0E8, 0);
        let mut pc = 0x5CE0E8u32;
        loop {
            match pc {
            0x5CE0E8 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(ebp.wrapping_add(8));
                eax = ebp.wrapping_sub(4);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_add(8);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CE101);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5cdefe(&mut r) { self.gen_bt.push(0x5CE101); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CE0E8, 0x5CE101);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5CE134; continue; }
                pc = 0x5CE105;
                continue;
            }
            0x5CE105 => {
                fl_a = self.m.r32(esi.wrapping_add(4)); fl_b = eax;
                if fl_a != fl_b { pc = 0x5CE116; continue; }
                pc = 0x5CE10A;
                continue;
            }
            0x5CE10A => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esi.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CE116);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5cde60(&mut r) { self.gen_bt.push(0x5CE116); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CE0E8, 0x5CE116);
                pc = 0x5CE116;
                continue;
            }
            0x5CE116 => {
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CE11D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ce09a(&mut r) { self.gen_bt.push(0x5CE11D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CE0E8, 0x5CE11D);
                ecx = self.m.r32(ebp.wrapping_add(8));
                self.m.w32(eax.wrapping_add(4), (edi));
                edx = self.m.r32(esi.wrapping_add(4));
                fl_c = ((ecx as u64) >> (32 - 2)) as u32 & 1;
                ecx = ecx.wrapping_shl(2 & 31);
                fl_a = ecx; fl_b = 0;
                edx = self.m.r32(ecx.wrapping_add(edx.wrapping_mul(1)));
                self.m.w32(eax, (edx));
                edx = self.m.r32(esi.wrapping_add(4));
                self.m.w32(ecx.wrapping_add(edx.wrapping_mul(1)), (eax));
                pc = 0x5CE134;
                continue;
            }
            0x5CE134 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 8;
                eax = eax.wrapping_add(8);
                fl_a = eax; fl_b = addo;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp; ebp = self.m.r32(esp); esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5ce168 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5ce168(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5CE168, 0);
        let mut pc = 0x5CE168u32;
        loop {
            match pc {
            0x5CE168 => {
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x609B2D;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CE174);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d957a(&mut r) { self.gen_bt.push(0x5CE174); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CE168, 0x5CE174);
                esi = ecx;
                self.m.w32(ebp.wrapping_sub(0x10), (esi));
                edi = self.m.r32(ebp.wrapping_add(8));
                { let v = 0x40; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi, (0x61E354));
                { let v = self.m.r32(edi.wrapping_add(4)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi.wrapping_add(4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CE18F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0343(&mut r) { self.gen_bt.push(0x5CE18F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CE168, 0x5CE18F);
                { let v = (self.m.r32(ebp.wrapping_sub(4)) & 0); self.m.w32(ebp.wrapping_sub(4), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                { let v = 0xA; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi.wrapping_add(0x1C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CE19D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ce061(&mut r) { self.gen_bt.push(0x5CE19D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CE168, 0x5CE19D);
                ebx = esi.wrapping_add(0x38);
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                self.m.w8(ebp.wrapping_sub(4), (1) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CE1AD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ce061(&mut r) { self.gen_bt.push(0x5CE1AD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CE168, 0x5CE1AD);
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ebp.wrapping_add(0xC)); fl_b = eax;
                self.m.w8(ebp.wrapping_sub(4), (2) as u8);
                if fl_a != fl_b { pc = 0x5CE1BD; continue; }
                pc = 0x5CE1B8;
                continue;
            }
            0x5CE1B8 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CE1BD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0be1(&mut r) { self.gen_bt.push(0x5CE1BD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CE168, 0x5CE1BD);
                pc = 0x5CE1BD;
                continue;
            }
            0x5CE1BD => {
                fl_a = self.m.r32(ebp.wrapping_add(0x10)); fl_b = eax;
                if fl_a == fl_b { pc = 0x5CE1B8; continue; }
                pc = 0x5CE1C2;
                continue;
            }
            0x5CE1C2 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 7; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CE1CC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5cde60(&mut r) { self.gen_bt.push(0x5CE1CC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CE168, 0x5CE1CC);
                eax = self.m.r32(ebp.wrapping_add(0xC));
                self.m.w32(esi.wrapping_add(0x14), (eax));
                eax = self.m.r32(ebp.wrapping_add(0x10));
                self.m.w32(esi.wrapping_add(0x18), (eax));
                eax = self.m.r32(ebp.wrapping_add(0x14));
                self.m.w32(esi.wrapping_add(0x58), (eax));
                eax = self.m.r32(ebp.wrapping_add(0x18));
                self.m.w32(esi.wrapping_add(0x5C), (eax));
                self.m.w32(esi.wrapping_add(0x54), (edi));
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CE1EE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9619(&mut r) { self.gen_bt.push(0x5CE1EE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CE168, 0x5CE1EE);
                esp = esp.wrapping_add(0x18);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5ce1f1 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5ce1f1(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5CE1F1, 0);
        let mut pc = 0x5CE1F1u32;
        loop {
            match pc {
            0x5CE1F1 => {
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x609AF1;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CE1FD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d95ad(&mut r) { self.gen_bt.push(0x5CE1FD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CE1F1, 0x5CE1FD);
                esi = ecx;
                edi = self.m.r32(ebp.wrapping_add(8));
                fl_a = edi & edi; fl_b = 0;
                if fl_a != 0 { pc = 0x5CE210; continue; }
                pc = 0x5CE206;
                continue;
            }
            0x5CE206 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5CE208;
                continue;
            }
            0x5CE208 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CE20D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9619(&mut r) { self.gen_bt.push(0x5CE20D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CE1F1, 0x5CE20D);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5CE210 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi.wrapping_add(0x1C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CE219);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5cdf36(&mut r) { self.gen_bt.push(0x5CE219); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CE1F1, 0x5CE219);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5CE208; continue; }
                pc = 0x5CE21D;
                continue;
            }
            0x5CE21D => {
                ecx = esi.wrapping_add(0x38);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CE226);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5cdf36(&mut r) { self.gen_bt.push(0x5CE226); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CE1F1, 0x5CE226);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5CE23C; continue; }
                pc = 0x5CE22A;
                continue;
            }
            0x5CE22A => {
                ecx = self.m.r32(esi.wrapping_add(0x58));
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                self.m.w32(ecx, (edi));
                fl_a = self.m.r32(esi.wrapping_add(0x5C)); fl_b = 2;
                if fl_a != fl_b { pc = 0x5CE208; continue; }
                pc = 0x5CE237;
                continue;
            }
            0x5CE237 => {
                self.m.w32(ecx.wrapping_add(4), (edi));
                pc = 0x5CE208;
                continue;
            }
            0x5CE23C => {
                { let v = 0x5CDB34; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CE246);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0aa6(&mut r) { self.gen_bt.push(0x5CE246); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CE1F1, 0x5CE246);
                { let v = (self.m.r32(ebp.wrapping_sub(4)) & 0); self.m.w32(ebp.wrapping_sub(4), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                ecx = esi.wrapping_add(4);
                self.m.w32(ebp.wrapping_add(8), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CE255);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0387(&mut r) { self.gen_bt.push(0x5CE255); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CE1F1, 0x5CE255);
                ebx = eax;
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a != 0 { pc = 0x5CE260; continue; }
                pc = 0x5CE25B;
                continue;
            }
            0x5CE25B => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CE260);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0bad(&mut r) { self.gen_bt.push(0x5CE260); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CE1F1, 0x5CE260);
                pc = 0x5CE260;
                continue;
            }
            0x5CE260 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(esi.wrapping_add(0x14));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CE264);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CE264); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CE1F1, 0x5CE264);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi.wrapping_add(0x38);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CE26D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ce0e8(&mut r) { self.gen_bt.push(0x5CE26D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CE1F1, 0x5CE26D);
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = (self.m.r32(ebp.wrapping_sub(4)) | 0xFFFFFFFF); self.m.w32(ebp.wrapping_sub(4), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                self.m.w32(eax, (ebx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CE27B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0aa6(&mut r) { self.gen_bt.push(0x5CE27B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CE1F1, 0x5CE27B);
                eax = self.m.r32(esi.wrapping_add(0x58));
                let addo = ebx;
                eax = eax.wrapping_add(ebx);
                fl_a = eax; fl_b = addo;
                self.m.w32(eax, (edi));
                fl_a = self.m.r32(esi.wrapping_add(0x5C)); fl_b = 2;
                if fl_a != fl_b { pc = 0x5CE28B; continue; }
                pc = 0x5CE288;
                continue;
            }
            0x5CE288 => {
                self.m.w32(eax.wrapping_add(4), (edi));
                pc = 0x5CE28B;
                continue;
            }
            0x5CE28B => {
                eax = ebx;
                pc = 0x5CE208;
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5ce479 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5ce479(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5CE479, 0);
        let mut pc = 0x5CE479u32;
        loop {
            match pc {
            0x5CE479 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CE47E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c83f1(&mut r) { self.gen_bt.push(0x5CE47E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CE479, 0x5CE47E);
                let addo = 0x2C;
                eax = eax.wrapping_add(0x2C);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A1F8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CE488);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CE488); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CE479, 0x5CE488);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5ce53d (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5ce53d(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5CE53D, 0);
        let mut pc = 0x5CE53Du32;
        loop {
            match pc {
            0x5CE53D => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esp.wrapping_add(4)); fl_b = eax;
                eax = (eax & !0xFF) | (((fl_a != fl_b) as u32) & 0xFF);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5ce76c (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5ce76c(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5CE76C, 0);
        let mut pc = 0x5CE76Cu32;
        loop {
            match pc {
            0x5CE76C => {
                eax = self.m.r32(esp.wrapping_add(4));
                fl_a = (((self.m.r16(eax.wrapping_add(2)) as u32)) & 0xFFFF); fl_b = ((0xFFFF) & 0xFFFF);
                if fl_a != fl_b { pc = 0x5CE77D; continue; }
                pc = 0x5CE778;
                continue;
            }
            0x5CE778 => {
                eax = self.m.r32(eax.wrapping_add(0xC));
                pc = 0x5CE77F;
                continue;
            }
            0x5CE77D => {
                eax = self.m.r32(eax);
                pc = 0x5CE77F;
                continue;
            }
            0x5CE77F => {
                eax = eax & 0x40;
                fl_a = eax; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5ce783 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5ce783(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5CE783, 0);
        let mut pc = 0x5CE783u32;
        loop {
            match pc {
            0x5CE783 => {
                eax = self.m.r32(ecx);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5CE790; continue; }
                pc = 0x5CE789;
                continue;
            }
            0x5CE789 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A380);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CE790);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CE790); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CE783, 0x5CE790);
                pc = 0x5CE790;
                continue;
            }
            0x5CE790 => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5ce791 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5ce791(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5CE791, 0);
        let mut pc = 0x5CE791u32;
        loop {
            match pc {
            0x5CE791 => {
                eax = self.m.r32(ecx);
                { let v = (self.m.r32(ecx) & 0); self.m.w32(ecx, v); }
                fl_a = self.m.r32(ecx); fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5ce797 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5ce797(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5CE797, 0);
        let mut pc = 0x5CE797u32;
        loop {
            match pc {
            0x5CE797 => {
                eax = self.m.r32(esp.wrapping_add(4));
                fl_a = (((self.m.r16(eax.wrapping_add(2)) as u32)) & 0xFFFF); fl_b = ((0xFFFF) & 0xFFFF);
                if fl_a != fl_b { pc = 0x5CE7A8; continue; }
                pc = 0x5CE7A3;
                continue;
            }
            0x5CE7A3 => {
                let addo = 0x1A;
                eax = eax.wrapping_add(0x1A);
                fl_a = eax; fl_b = addo;
                pc = 0x5CE7AB;
                continue;
            }
            0x5CE7A8 => {
                let addo = 0x12;
                eax = eax.wrapping_add(0x12);
                fl_a = eax; fl_b = addo;
                pc = 0x5CE7AB;
                continue;
            }
            0x5CE7AB => {
                fl_a = (((self.m.r16(eax) as u32)) & 0xFFFF); fl_b = ((0xFFFF) & 0xFFFF);
                if fl_a != fl_b { pc = 0x5CE7B7; continue; }
                pc = 0x5CE7B2;
                continue;
            }
            0x5CE7B2 => {
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                pc = 0x5CE7C1;
                continue;
            }
            0x5CE7B7 => {
                ecx = (ecx & !0xFFFF) | (((self.m.r16(eax) as u32)) & 0xFFFF);
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                fl_a = (((ecx & 0xFFFF) & (ecx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5CE7B7; continue; }
                pc = 0x5CE7C1;
                continue;
            }
            0x5CE7C1 => {
                fl_a = (((self.m.r16(eax) as u32)) & 0xFFFF); fl_b = ((0xFFFF) & 0xFFFF);
                if fl_a != fl_b { pc = 0x5CE7CD; continue; }
                pc = 0x5CE7C8;
                continue;
            }
            0x5CE7C8 => {
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                pc = 0x5CE7D7;
                continue;
            }
            0x5CE7CD => {
                ecx = (ecx & !0xFFFF) | (((self.m.r16(eax) as u32)) & 0xFFFF);
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                fl_a = (((ecx & 0xFFFF) & (ecx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5CE7CD; continue; }
                pc = 0x5CE7D7;
                continue;
            }
            0x5CE7D7 => {
                ecx = (ecx & !0xFFFF) | (((self.m.r16(eax) as u32)) & 0xFFFF);
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                fl_a = (((ecx & 0xFFFF) & (ecx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5CE7D7; continue; }
                pc = 0x5CE7E1;
                continue;
            }
            0x5CE7E1 => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5ce7e2 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5ce7e2(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5CE7E2, 0);
        let mut pc = 0x5CE7E2u32;
        loop {
            match pc {
            0x5CE7E2 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(ebp.wrapping_add(8));
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((self.m.r16(ebx.wrapping_add(2)) as u32)) & 0xFFFF); fl_b = ((0xFFFF) & 0xFFFF);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = (eax & !0xFF) | (((fl_a == fl_b) as u32) & 0xFF);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_add(8), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CE7FF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ce797(&mut r) { self.gen_bt.push(0x5CE7FF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CE7E2, 0x5CE7FF);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CE807);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ce76c(&mut r) { self.gen_bt.push(0x5CE807); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CE7E2, 0x5CE807);
                fl_a = eax & eax; fl_b = 0;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a == 0 { pc = 0x5CE827; continue; }
                pc = 0x5CE80D;
                continue;
            }
            0x5CE80D => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ebp.wrapping_add(8)); fl_b = eax;
                eax = (eax & !0xFF) | (((fl_a != fl_b) as u32) & 0xFF);
                eax = eax.wrapping_add(eax.wrapping_mul(1)).wrapping_add(1);
                esi = esi.wrapping_add(eax.wrapping_mul(2));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CE822);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9657(&mut r) { self.gen_bt.push(0x5CE822); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CE7E2, 0x5CE822);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = esi.wrapping_add(eax.wrapping_mul(2)).wrapping_add(2);
                pc = 0x5CE827;
                continue;
            }
            0x5CE827 => {
                fl_a = self.m.r32(ebp.wrapping_add(8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5CE833; continue; }
                pc = 0x5CE82D;
                continue;
            }
            0x5CE82D => {
                edi = (self.m.r16(ebx.wrapping_add(0x10)) as u32);
                pc = 0x5CE837;
                continue;
            }
            0x5CE833 => {
                edi = (self.m.r16(ebx.wrapping_add(8)) as u32);
                pc = 0x5CE837;
                continue;
            }
            0x5CE837 => {
                fl_a = (((edi & 0xFFFF) & (edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5CE8A3; continue; }
                pc = 0x5CE83C;
                continue;
            }
            0x5CE83C => {
                edx = self.m.r32(ebp.wrapping_add(8));
                fl_a = 0; fl_b = edx;
                edx = 0u32.wrapping_sub(edx);
                edx = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                edx = edx & 6;
                fl_a = edx; fl_b = 0;
                let addo = 0x12;
                edx = edx.wrapping_add(0x12);
                fl_a = edx; fl_b = addo;
                pc = 0x5CE849;
                continue;
            }
            0x5CE849 => {
                eax = esi.wrapping_add(3);
                eax = eax & 0xFFFFFFFC;
                fl_a = eax; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_a = (((self.m.r16(eax) as u32)) & 0xFFFF); fl_b = ((0xFFFF) & 0xFFFF);
                if fl_a != fl_b { pc = 0x5CE85D; continue; }
                pc = 0x5CE858;
                continue;
            }
            0x5CE858 => {
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                pc = 0x5CE867;
                continue;
            }
            0x5CE85D => {
                ecx = (ecx & !0xFFFF) | (((self.m.r16(eax) as u32)) & 0xFFFF);
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                fl_a = (((ecx & 0xFFFF) & (ecx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5CE85D; continue; }
                pc = 0x5CE867;
                continue;
            }
            0x5CE867 => {
                fl_a = (((self.m.r16(eax) as u32)) & 0xFFFF); fl_b = ((0xFFFF) & 0xFFFF);
                if fl_a != fl_b { pc = 0x5CE873; continue; }
                pc = 0x5CE86E;
                continue;
            }
            0x5CE86E => {
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                pc = 0x5CE87D;
                continue;
            }
            0x5CE873 => {
                ecx = (ecx & !0xFFFF) | (((self.m.r16(eax) as u32)) & 0xFFFF);
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                fl_a = (((ecx & 0xFFFF) & (ecx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5CE873; continue; }
                pc = 0x5CE87D;
                continue;
            }
            0x5CE87D => {
                ecx = (self.m.r16(eax) as u32);
                fl_a = (((ecx & 0xFFFF) & (ecx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5CE891; continue; }
                pc = 0x5CE885;
                continue;
            }
            0x5CE885 => {
                fl_a = self.m.r32(ebp.wrapping_add(8)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5CE891; continue; }
                pc = 0x5CE88B;
                continue;
            }
            0x5CE88B => {
                let addo = 0xFFFE;
                ecx = ecx.wrapping_add(0xFFFE);
                fl_a = ecx; fl_b = addo;
                pc = 0x5CE891;
                continue;
            }
            0x5CE891 => {
                ecx = (ecx & 0xFFFF);
                let addo = 0xFFFF;
                edi = edi.wrapping_add(0xFFFF);
                fl_a = edi; fl_b = addo;
                fl_a = (((edi & 0xFFFF) & (edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2);
                if fl_a != 0 { pc = 0x5CE849; continue; }
                pc = 0x5CE8A3;
                continue;
            }
            0x5CE8A3 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = esi;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                fl_a = eax; fl_b = ebx;
                eax = eax.wrapping_sub(ebx);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5ce8ac (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5ce8ac(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5CE8AC, 0);
        let mut pc = 0x5CE8ACu32;
        loop {
            match pc {
            0x5CE8AC => {
                eax = self.m.r32(esp.wrapping_add(8));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                ecx = eax.wrapping_add(0x40);
                fl_a = ecx; fl_b = eax;
                self.m.w32(esi.wrapping_add(4), (eax));
                if fl_a >= fl_b { pc = 0x5CE8C1; continue; }
                pc = 0x5CE8BD;
                continue;
            }
            0x5CE8BD => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5CE906;
                continue;
            }
            0x5CE8C1 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x40; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A3A4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CE8CA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CE8CA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CE8AC, 0x5CE8CA);
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(esi, (eax));
                if fl_a == 0 { pc = 0x5CE8BD; continue; }
                pc = 0x5CE8D0;
                continue;
            }
            0x5CE8D0 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A398);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CE8D8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CE8D8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CE8AC, 0x5CE8D8);
                edi = eax;
                eax = self.m.r32(esi.wrapping_add(4));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CE8E9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4012d0(&mut r) { self.gen_bt.push(0x5CE8E9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CE8AC, 0x5CE8E9);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CE8EF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ce76c(&mut r) { self.gen_bt.push(0x5CE8EF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CE8AC, 0x5CE8EF);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                { let v = self.m.r32(esi); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                eax = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                self.m.w32(esi.wrapping_add(8), (eax));
                let tgt = self.m.r32(0x61A3A0);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CE902);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CE902); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CE8AC, 0x5CE902);
                eax = 0;
                fl_a = 0; fl_b = 0;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5CE906;
                continue;
            }
            0x5CE906 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5ce90a (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5ce90a(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5CE90A, 0);
        let mut pc = 0x5CE90Au32;
        loop {
            match pc {
            0x5CE90A => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                fl_a = esp; fl_b = 0x58;
                esp = esp.wrapping_sub(0x58);
                eax = self.m.r32(0x696330);
                eax = eax ^ ebp;
                fl_a = eax; fl_b = 0;
                self.m.w32(ebp.wrapping_sub(4), (eax));
                eax = self.m.r32(ebp.wrapping_add(8));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                fl_a = self.m.r32(edi.wrapping_add(4)); fl_b = 0;
                self.m.w32(ebp.wrapping_sub(0x48), (eax));
                if fl_a != fl_b { pc = 0x5CE930; continue; }
                pc = 0x5CE929;
                continue;
            }
            0x5CE929 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5CEA4A;
                continue;
            }
            0x5CE930 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(edi); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A398);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CE93A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CE93A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CE90A, 0x5CE93A);
                ebx = eax;
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((self.m.r16(ebx.wrapping_add(2)) as u32)) & 0xFFFF); fl_b = ((0xFFFF) & 0xFFFF);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = (eax & !0xFF) | (((fl_a == fl_b) as u32) & 0xFF);
                self.m.w32(ebp.wrapping_sub(0x50), (ebx));
                self.m.w32(ebp.wrapping_sub(0x54), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CE953);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ce76c(&mut r) { self.gen_bt.push(0x5CE953); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CE90A, 0x5CE953);
                self.m.w32(ebp.wrapping_sub(0x4C), (eax));
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ebp.wrapping_sub(0x54)); fl_b = eax;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = (eax & !0xFF) | (((fl_a != fl_b) as u32) & 0xFF);
                eax = eax.wrapping_add(eax.wrapping_mul(1)).wrapping_add(1);
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                fl_a = self.m.r32(ebp.wrapping_sub(0x54)); fl_b = 0;
                esi = eax;
                self.m.w32(ebp.wrapping_sub(0x58), (esi));
                if fl_a == fl_b { pc = 0x5CE976; continue; }
                pc = 0x5CE970;
                continue;
            }
            0x5CE970 => {
                { let v = (self.m.r32(ebx.wrapping_add(0xC)) | 0x40); self.m.w32(ebx.wrapping_add(0xC), v); }
                fl_a = self.m.r32(ebx.wrapping_add(0xC)); fl_b = 0;
                pc = 0x5CE979;
                continue;
            }
            0x5CE976 => {
                { let v = (self.m.r32(ebx) | 0x40); self.m.w32(ebx, v); }
                fl_a = self.m.r32(ebx); fl_b = 0;
                pc = 0x5CE979;
                continue;
            }
            0x5CE979 => {
                { let v = self.m.r32(ebp.wrapping_sub(0x48)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A3C8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CE982);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CE982); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CE90A, 0x5CE982);
                fl_a = eax; fl_b = 0x20;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5CEA03; continue; }
                pc = 0x5CE987;
                continue;
            }
            0x5CE987 => {
                { let v = 0x20; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(0x44);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_sub(0x48)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A3CC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CE99C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CE99C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CE90A, 0x5CE99C);
                edx = esi.wrapping_add(eax.wrapping_mul(2));
                fl_a = edx; fl_b = esi;
                self.m.w32(ebp.wrapping_sub(0x48), (edx));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5CEA03; continue; }
                pc = 0x5CE9A6;
                continue;
            }
            0x5CE9A6 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CE9AC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ce797(&mut r) { self.gen_bt.push(0x5CE9AC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CE90A, 0x5CE9AC);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ebp.wrapping_sub(0x4C)); fl_b = ecx;
                ebx = eax;
                if fl_a == fl_b { pc = 0x5CE9C7; continue; }
                pc = 0x5CE9B6;
                continue;
            }
            0x5CE9B6 => {
                eax = ebx.wrapping_add(esi.wrapping_mul(1));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CE9BF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9657(&mut r) { self.gen_bt.push(0x5CE9BF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CE90A, 0x5CE9BF);
                edx = self.m.r32(ebp.wrapping_sub(0x48));
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = esi.wrapping_add(eax.wrapping_mul(2)).wrapping_add(2);
                pc = 0x5CE9C7;
                continue;
            }
            0x5CE9C7 => {
                esi = ebx.wrapping_add(edx.wrapping_mul(1)).wrapping_add(3);
                edx = self.m.r32(ebp.wrapping_sub(0x50));
                eax = ecx.wrapping_add(ebx.wrapping_mul(1)).wrapping_add(3);
                eax = eax & 0xFFFFFFFC;
                fl_a = eax; fl_b = 0;
                esi = esi & 0xFFFFFFFC;
                fl_a = esi; fl_b = 0;
                fl_a = self.m.r32(ebp.wrapping_sub(0x54)); fl_b = 0;
                self.m.w32(ebp.wrapping_sub(0x4C), (eax));
                if fl_a == fl_b { pc = 0x5CE9E7; continue; }
                pc = 0x5CE9E1;
                continue;
            }
            0x5CE9E1 => {
                edx = (self.m.r16(edx.wrapping_add(0x10)) as u32);
                pc = 0x5CE9EB;
                continue;
            }
            0x5CE9E7 => {
                edx = (self.m.r16(edx.wrapping_add(8)) as u32);
                pc = 0x5CE9EB;
                continue;
            }
            0x5CE9EB => {
                fl_a = self.m.r32(ebp.wrapping_sub(0x48)); fl_b = ecx;
                if fl_a == fl_b { pc = 0x5CEA13; continue; }
                pc = 0x5CE9F0;
                continue;
            }
            0x5CE9F0 => {
                fl_a = (((edx & 0xFFFF) & (edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5CEA13; continue; }
                pc = 0x5CE9F5;
                continue;
            }
            0x5CE9F5 => {
                edx = self.m.r32(edi.wrapping_add(4));
                ecx = edx;
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                let addo = self.m.r32(ebp.wrapping_sub(0x50));
                ecx = ecx.wrapping_add(self.m.r32(ebp.wrapping_sub(0x50)));
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = edx;
                if fl_a <= fl_b { pc = 0x5CEA07; continue; }
                pc = 0x5CEA03;
                continue;
            }
            0x5CEA03 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5CEA48;
                continue;
            }
            0x5CEA07 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CEA10);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_40d3c0(&mut r) { self.gen_bt.push(0x5CEA10); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CE90A, 0x5CEA10);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                pc = 0x5CEA13;
                continue;
            }
            0x5CEA13 => {
                eax = (eax & !0xFFFF) | (((self.m.r16(ebp.wrapping_add(0xC)) as u32)) & 0xFFFF);
                ecx = self.m.r32(ebp.wrapping_sub(0x58));
                self.m.w16(ebx, ((eax & 0xFFFF)) as u16);
                eax = self.m.r32(ebp.wrapping_sub(0x48));
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ebp.wrapping_sub(0x44);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = ecx;
                ebx = ebx.wrapping_add(ecx);
                fl_a = ebx; fl_b = addo;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CEA30);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_40d3c0(&mut r) { self.gen_bt.push(0x5CEA30); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CE90A, 0x5CEA30);
                fl_a = esi; fl_b = self.m.r32(ebp.wrapping_sub(0x4C));
                esi = esi.wrapping_sub(self.m.r32(ebp.wrapping_sub(0x4C)));
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                { let v = self.m.r32(edi); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = esi;
                { let v = (self.m.r32(edi.wrapping_add(4)).wrapping_add(esi)); self.m.w32(edi.wrapping_add(4), v); }
                fl_a = self.m.r32(edi.wrapping_add(4)); fl_b = addo;
                let tgt = self.m.r32(0x61A3A0);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CEA41);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CEA41); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CE90A, 0x5CEA41);
                { let v = (self.m.r32(edi.wrapping_add(8)) & 0); self.m.w32(edi.wrapping_add(8), v); }
                fl_a = self.m.r32(edi.wrapping_add(8)); fl_b = 0;
                eax = 0;
                fl_a = 0; fl_b = 0;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                pc = 0x5CEA48;
                continue;
            }
            0x5CEA48 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5CEA4A;
                continue;
            }
            0x5CEA4A => {
                ecx = self.m.r32(ebp.wrapping_sub(4));
                ecx = ecx ^ ebp;
                fl_a = ecx; fl_b = 0;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CEA55);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d956b(&mut r) { self.gen_bt.push(0x5CEA55); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CE90A, 0x5CEA55);
                esp = ebp; ebp = self.m.r32(esp); esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5cea59 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5cea59(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5CEA59, 0);
        let mut pc = 0x5CEA59u32;
        loop {
            match pc {
            0x5CEA59 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                fl_a = esp; fl_b = 0x44;
                esp = esp.wrapping_sub(0x44);
                eax = self.m.r32(0x696330);
                eax = eax ^ ebp;
                fl_a = eax; fl_b = 0;
                self.m.w32(ebp.wrapping_sub(4), (eax));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(0x61A094);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xA; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                { let v = 0x11; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_sub(0x44), (ecx));
                ebx = 0x61E358;
                let tgt = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CEA81);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CEA81); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CEA59, 0x5CEA81);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5CEA8D; continue; }
                pc = 0x5CEA85;
                continue;
            }
            0x5CEA85 => {
                { let v = 0xD; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CEA89);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CEA89); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CEA59, 0x5CEA89);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5CEAD5; continue; }
                pc = 0x5CEA8D;
                continue;
            }
            0x5CEA8D => {
                ecx = ebp.wrapping_sub(0x40);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x3C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A070);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CEA9A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CEA9A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CEA59, 0x5CEA9A);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5CEAD5; continue; }
                pc = 0x5CEA9E;
                continue;
            }
            0x5CEA9E => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = ebp.wrapping_sub(0x24);
                let tgt = self.m.r32(0x61A5FC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CEAA9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CEAA9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CEA59, 0x5CEAA9);
                fl_a = self.m.r32(ebp.wrapping_sub(0x40)); fl_b = 0;
                esi = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5CEAB4; continue; }
                pc = 0x5CEAB1;
                continue;
            }
            0x5CEAB1 => {
                fl_a = 0; fl_b = self.m.r32(ebp.wrapping_sub(0x40));
                { let v = (0u32.wrapping_sub(self.m.r32(ebp.wrapping_sub(0x40)))); self.m.w32(ebp.wrapping_sub(0x40), v); }
                pc = 0x5CEAB4;
                continue;
            }
            0x5CEAB4 => {
                { let v = 0x5A; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A0C8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CEABD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CEABD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CEA59, 0x5CEABD);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x48; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_sub(0x40)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A178);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CEAC9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CEAC9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CEA59, 0x5CEAC9);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = (eax & 0xFFFF);
                let tgt = self.m.r32(0x61A5E4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CEAD5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CEAD5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CEA59, 0x5CEAD5);
                pc = 0x5CEAD5;
                continue;
            }
            0x5CEAD5 => {
                eax = self.m.r32(ebp.wrapping_add(8));
                fl_a = (((eax & 0xFFFF) & (eax & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5CEAE0; continue; }
                pc = 0x5CEADD;
                continue;
            }
            0x5CEADD => {
                eax = (edi & 0xFFFF);
                pc = 0x5CEAE0;
                continue;
            }
            0x5CEAE0 => {
                ecx = self.m.r32(ebp.wrapping_sub(0x44));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CEAEA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ce90a(&mut r) { self.gen_bt.push(0x5CEAEA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CEA59, 0x5CEAEA);
                ecx = self.m.r32(ebp.wrapping_sub(4));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = ecx ^ ebp;
                fl_a = ecx; fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CEAF7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d956b(&mut r) { self.gen_bt.push(0x5CEAF7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CEA59, 0x5CEAF7);
                esp = ebp; ebp = self.m.r32(esp); esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5ceafb (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5ceafb(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5CEAFB, 0);
        let mut pc = 0x5CEAFBu32;
        loop {
            match pc {
            0x5CEAFB => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0xC));
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edi; fl_b = eax;
                esi = ecx;
                if fl_a != fl_b { pc = 0x5CEB18; continue; }
                pc = 0x5CEB09;
                continue;
            }
            0x5CEB09 => {
                self.m.w32(esi, (eax));
                self.m.w32(esi.wrapping_add(4), (eax));
                self.m.w32(esi.wrapping_add(8), (eax));
                pc = 0x5CEB11;
                continue;
            }
            0x5CEB11 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = esi;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5CEB18 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CEB1E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ce7e2(&mut r) { self.gen_bt.push(0x5CEB1E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CEAFB, 0x5CEB1E);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CEB28);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ce8ac(&mut r) { self.gen_bt.push(0x5CEB28); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CEAFB, 0x5CEB28);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5CEB11; continue; }
                pc = 0x5CEB2C;
                continue;
            }
            0x5CEB2C => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CEB31);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0bad(&mut r) { self.gen_bt.push(0x5CEB31); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CEAFB, 0x5CEB31);
                return Err(Gap::Insn(0x5CEB31));
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5ceb32 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5ceb32(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5CEB32, 0);
        let mut pc = 0x5CEB32u32;
        loop {
            match pc {
            0x5CEB32 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(8));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CEB3D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ce76c(&mut r) { self.gen_bt.push(0x5CEB3D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CEB32, 0x5CEB3D);
                fl_a = eax & eax; fl_b = 0;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a != 0 { pc = 0x5CEB44; continue; }
                pc = 0x5CEB42;
                continue;
            }
            0x5CEB42 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5CEB44 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CEB4A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ce797(&mut r) { self.gen_bt.push(0x5CEB4A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CEB32, 0x5CEB4A);
                edx = self.m.r32(esp.wrapping_add(0x14));
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = (ecx & !0xFFFF) | (((self.m.r16(eax) as u32)) & 0xFFFF);
                self.m.w16(edx, ((ecx & 0xFFFF)) as u16);
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((self.m.r16(esi.wrapping_add(2)) as u32)) & 0xFFFF); fl_b = ((0xFFFF) & 0xFFFF);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = (ecx & !0xFF) | (((fl_a == fl_b) as u32) & 0xFF);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x20; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x20; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ecx.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(1);
                esi = eax.wrapping_add(ecx.wrapping_mul(2));
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CEB78);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_470680(&mut r) { self.gen_bt.push(0x5CEB78); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CEB32, 0x5CEB78);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A3D8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CEB86);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CEB86); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CEB32, 0x5CEB86);
                ecx = self.m.r32(esp.wrapping_add(0xC));
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CEB91);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4943d0(&mut r) { self.gen_bt.push(0x5CEB91); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CEB32, 0x5CEB91);
                eax = 0;
                fl_a = 0; fl_b = 0;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

}
