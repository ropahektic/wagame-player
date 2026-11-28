//! Part of wagen.rs (generated: do not edit).

use crate::wa::call::Regs;
use crate::wa::{Gap, Wa};

impl Wa {
    /// WA 0x5d0343 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d0343(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D0343, 0);
        let mut pc = 0x5D0343u32;
        loop {
            match pc {
            0x5D0343 => {
                eax = ecx;
                ecx = self.m.r32(esp.wrapping_add(4));
                fl_a = ecx; fl_b = 4;
                if fl_a >= fl_b { pc = 0x5D0351; continue; }
                pc = 0x5D034E;
                continue;
            }
            0x5D034E => {
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5D0351;
                continue;
            }
            0x5D0351 => {
                edx = self.m.r32(esp.wrapping_add(8));
                fl_a = edx; fl_b = 1;
                if fl_a > fl_b { pc = 0x5D035D; continue; }
                pc = 0x5D035A;
                continue;
            }
            0x5D035A => {
                { let v = 0x40; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5D035D;
                continue;
            }
            0x5D035D => {
                { let v = (self.m.r32(eax.wrapping_add(0xC)) & 0); self.m.w32(eax.wrapping_add(0xC), v); }
                fl_a = self.m.r32(eax.wrapping_add(0xC)); fl_b = 0;
                { let v = (self.m.r32(eax.wrapping_add(8)) & 0); self.m.w32(eax.wrapping_add(8), v); }
                fl_a = self.m.r32(eax.wrapping_add(8)); fl_b = 0;
                self.m.w32(eax, (ecx));
                self.m.w32(eax.wrapping_add(4), (edx));
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5d0387 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d0387(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D0387, 0);
        let mut pc = 0x5D0387u32;
        loop {
            match pc {
            0x5D0387 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5D03BD; continue; }
                pc = 0x5D0390;
                continue;
            }
            0x5D0390 => {
                { let v = self.m.r32(esi); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi.wrapping_add(8);
                { let v = self.m.r32(esi.wrapping_add(4)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D039E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5caa2d(&mut r) { self.gen_bt.push(0x5D039E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D0387, 0x5D039E);
                ecx = self.m.r32(esi.wrapping_add(4));
                edx = self.m.r32(esi);
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                ecx = ecx.wrapping_sub(1);
                fl_a = ecx; fl_b = 0;
                edx = edx.wrapping_mul(ecx);
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                pc = 0x5D03B9;
                continue;
            }
            0x5D03AE => {
                edx = self.m.r32(esi.wrapping_add(0xC));
                self.m.w32(eax, (edx));
                self.m.w32(esi.wrapping_add(0xC), (eax));
                ecx = ecx.wrapping_sub(1);
                fl_a = ecx; fl_b = 0;
                fl_a = eax; fl_b = self.m.r32(esi);
                eax = eax.wrapping_sub(self.m.r32(esi));
                pc = 0x5D03B9;
                continue;
            }
            0x5D03B9 => {
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x5D03AE; continue; }
                pc = 0x5D03BD;
                continue;
            }
            0x5D03BD => {
                eax = self.m.r32(esi.wrapping_add(0xC));
                ecx = self.m.r32(eax);
                self.m.w32(esi.wrapping_add(0xC), (ecx));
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

    /// WA 0x5d0a97 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d0a97(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D0A97, 0);
        let mut pc = 0x5D0A97u32;
        loop {
            match pc {
            0x5D0A97 => {
                { let v = 0x10; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x681230; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D0AA3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d99ac(&mut r) { self.gen_bt.push(0x5D0AA3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D0A97, 0x5D0AA3);
                ebx = self.m.r32(ebp.wrapping_add(8));
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a != 0 { pc = 0x5D0AB8; continue; }
                pc = 0x5D0AAA;
                continue;
            }
            0x5D0AAA => {
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D0AB2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0f65(&mut r) { self.gen_bt.push(0x5D0AB2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D0A97, 0x5D0AB2);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5D0C84;
                continue;
            }
            0x5D0AB8 => {
                esi = self.m.r32(ebp.wrapping_add(0xC));
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D0ACB; continue; }
                pc = 0x5D0ABF;
                continue;
            }
            0x5D0ABF => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D0AC5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5D0AC5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D0A97, 0x5D0AC5);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5D0C82;
                continue;
            }
            0x5D0ACB => {
                fl_a = self.m.r32(0x8C3128); fl_b = 3;
                if fl_a != fl_b { pc = 0x5D0C6B; continue; }
                pc = 0x5D0AD8;
                continue;
            }
            0x5D0AD8 => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(ebp.wrapping_sub(0x1C), (edi));
                fl_a = esi; fl_b = 0xFFFFFFE0;
                if fl_a > fl_b { pc = 0x5D0C70; continue; }
                pc = 0x5D0AE6;
                continue;
            }
            0x5D0AE6 => {
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D0AED);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db946(&mut r) { self.gen_bt.push(0x5D0AED); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D0A97, 0x5D0AED);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ebp.wrapping_sub(4), (edi));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D0AF7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dba74(&mut r) { self.gen_bt.push(0x5D0AF7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D0A97, 0x5D0AF7);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ebp.wrapping_sub(0x20), (eax));
                fl_a = eax; fl_b = edi;
                if fl_a == fl_b { pc = 0x5D0BA1; continue; }
                pc = 0x5D0B03;
                continue;
            }
            0x5D0B03 => {
                fl_a = esi; fl_b = self.m.r32(0x8C3118);
                if fl_a > fl_b { pc = 0x5D0B54; continue; }
                pc = 0x5D0B0B;
                continue;
            }
            0x5D0B0B => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D0B13);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dbf69(&mut r) { self.gen_bt.push(0x5D0B13); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D0A97, 0x5D0B13);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5D0B1F; continue; }
                pc = 0x5D0B1A;
                continue;
            }
            0x5D0B1A => {
                self.m.w32(ebp.wrapping_sub(0x1C), (ebx));
                pc = 0x5D0B54;
                continue;
            }
            0x5D0B1F => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D0B25);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc248(&mut r) { self.gen_bt.push(0x5D0B25); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D0A97, 0x5D0B25);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ebp.wrapping_sub(0x1C), (eax));
                fl_a = eax; fl_b = edi;
                if fl_a == fl_b { pc = 0x5D0B54; continue; }
                pc = 0x5D0B2D;
                continue;
            }
            0x5D0B2D => {
                eax = self.m.r32(ebx.wrapping_sub(4));
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = esi;
                if fl_a < fl_b { pc = 0x5D0B37; continue; }
                pc = 0x5D0B35;
                continue;
            }
            0x5D0B35 => {
                eax = esi;
                pc = 0x5D0B37;
                continue;
            }
            0x5D0B37 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_sub(0x1C)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D0B41);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x5D0B41); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D0A97, 0x5D0B41);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D0B47);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dba74(&mut r) { self.gen_bt.push(0x5D0B47); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D0A97, 0x5D0B47);
                self.m.w32(ebp.wrapping_sub(0x20), (eax));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D0B51);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dba9f(&mut r) { self.gen_bt.push(0x5D0B51); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D0A97, 0x5D0B51);
                let addo = 0x18;
                esp = esp.wrapping_add(0x18);
                fl_a = esp; fl_b = addo;
                pc = 0x5D0B54;
                continue;
            }
            0x5D0B54 => {
                fl_a = self.m.r32(ebp.wrapping_sub(0x1C)); fl_b = edi;
                if fl_a != fl_b { pc = 0x5D0BA1; continue; }
                pc = 0x5D0B59;
                continue;
            }
            0x5D0B59 => {
                fl_a = esi; fl_b = edi;
                if fl_a != fl_b { pc = 0x5D0B63; continue; }
                pc = 0x5D0B5D;
                continue;
            }
            0x5D0B5D => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = 0;
                self.m.w32(ebp.wrapping_add(0xC), (esi));
                pc = 0x5D0B63;
                continue;
            }
            0x5D0B63 => {
                let addo = 0xF;
                esi = esi.wrapping_add(0xF);
                fl_a = esi; fl_b = addo;
                esi = esi & 0xFFFFFFF0;
                fl_a = esi; fl_b = 0;
                self.m.w32(ebp.wrapping_add(0xC), (esi));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(0x6B2198); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A218);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D0B7A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5D0B7A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D0A97, 0x5D0B7A);
                self.m.w32(ebp.wrapping_sub(0x1C), (eax));
                fl_a = eax; fl_b = edi;
                if fl_a == fl_b { pc = 0x5D0BA1; continue; }
                pc = 0x5D0B81;
                continue;
            }
            0x5D0B81 => {
                eax = self.m.r32(ebx.wrapping_sub(4));
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = esi;
                if fl_a < fl_b { pc = 0x5D0B8B; continue; }
                pc = 0x5D0B89;
                continue;
            }
            0x5D0B89 => {
                eax = esi;
                pc = 0x5D0B8B;
                continue;
            }
            0x5D0B8B => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_sub(0x1C)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D0B95);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x5D0B95); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D0A97, 0x5D0B95);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_sub(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D0B9E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dba9f(&mut r) { self.gen_bt.push(0x5D0B9E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D0A97, 0x5D0B9E);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                pc = 0x5D0BA1;
                continue;
            }
            0x5D0BA1 => {
                self.m.w32(ebp.wrapping_sub(4), (0xFFFFFFFE));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D0BAD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0bdb(&mut r) { self.gen_bt.push(0x5D0BAD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D0A97, 0x5D0BAD);
                fl_a = self.m.r32(ebp.wrapping_sub(0x20)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5D0BE4; continue; }
                pc = 0x5D0BB3;
                continue;
            }
            0x5D0BB3 => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D0BB8; continue; }
                pc = 0x5D0BB7;
                continue;
            }
            0x5D0BB7 => {
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = 0;
                pc = 0x5D0BB8;
                continue;
            }
            0x5D0BB8 => {
                let addo = 0xF;
                esi = esi.wrapping_add(0xF);
                fl_a = esi; fl_b = addo;
                esi = esi & 0xFFFFFFF0;
                fl_a = esi; fl_b = 0;
                self.m.w32(ebp.wrapping_add(0xC), (esi));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(0x6B2198); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A214);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D0BD1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5D0BD1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D0A97, 0x5D0BD1);
                edi = eax;
                pc = 0x5D0BE7;
                continue;
            }
            0x5D0BE4 => {
                edi = self.m.r32(ebp.wrapping_sub(0x1C));
                pc = 0x5D0BE7;
                continue;
            }
            0x5D0BE7 => {
                fl_a = edi & edi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D0CAE; continue; }
                pc = 0x5D0BEF;
                continue;
            }
            0x5D0BEF => {
                fl_a = self.m.r32(0x6B2044); fl_b = edi;
                if fl_a == fl_b { pc = 0x5D0C23; continue; }
                pc = 0x5D0BF7;
                continue;
            }
            0x5D0BF7 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D0BFD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db7ae(&mut r) { self.gen_bt.push(0x5D0BFD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D0A97, 0x5D0BFD);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5D0AD8; continue; }
                pc = 0x5D0C06;
                continue;
            }
            0x5D0C06 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D0C0B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5D0C0B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D0A97, 0x5D0C0B);
                fl_a = self.m.r32(ebp.wrapping_sub(0x20)); fl_b = edi;
                if fl_a != fl_b { pc = 0x5D0C7C; continue; }
                pc = 0x5D0C10;
                continue;
            }
            0x5D0C10 => {
                esi = eax;
                let tgt = self.m.r32(0x61A3DC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D0C18);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5D0C18); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D0A97, 0x5D0C18);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D0C1E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6ae4(&mut r) { self.gen_bt.push(0x5D0C1E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D0A97, 0x5D0C1E);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(esi, (eax));
                pc = 0x5D0C82;
                continue;
            }
            0x5D0C23 => {
                fl_a = edi & edi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D0CAE; continue; }
                pc = 0x5D0C2B;
                continue;
            }
            0x5D0C2B => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D0C30);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5D0C30); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D0A97, 0x5D0C30);
                fl_a = self.m.r32(ebp.wrapping_sub(0x20)); fl_b = edi;
                if fl_a == fl_b { pc = 0x5D0C9D; continue; }
                pc = 0x5D0C35;
                continue;
            }
            0x5D0C35 => {
                self.m.w32(eax, (0xC));
                pc = 0x5D0CAE;
                continue;
            }
            0x5D0C3D => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D0C42; continue; }
                pc = 0x5D0C41;
                continue;
            }
            0x5D0C41 => {
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = 0;
                pc = 0x5D0C42;
                continue;
            }
            0x5D0C42 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(0x6B2198); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A214);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D0C52);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5D0C52); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D0A97, 0x5D0C52);
                edi = eax;
                fl_a = edi & edi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D0CAE; continue; }
                pc = 0x5D0C58;
                continue;
            }
            0x5D0C58 => {
                fl_a = self.m.r32(0x6B2044); fl_b = eax;
                if fl_a == fl_b { pc = 0x5D0C94; continue; }
                pc = 0x5D0C60;
                continue;
            }
            0x5D0C60 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D0C66);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db7ae(&mut r) { self.gen_bt.push(0x5D0C66); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D0A97, 0x5D0C66);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5D0C8A; continue; }
                pc = 0x5D0C6B;
                continue;
            }
            0x5D0C6B => {
                fl_a = esi; fl_b = 0xFFFFFFE0;
                if fl_a <= fl_b { pc = 0x5D0C3D; continue; }
                pc = 0x5D0C70;
                continue;
            }
            0x5D0C70 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D0C76);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db7ae(&mut r) { self.gen_bt.push(0x5D0C76); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D0A97, 0x5D0C76);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D0C7C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5D0C7C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D0A97, 0x5D0C7C);
                pc = 0x5D0C7C;
                continue;
            }
            0x5D0C7C => {
                self.m.w32(eax, (0xC));
                pc = 0x5D0C82;
                continue;
            }
            0x5D0C82 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5D0C84;
                continue;
            }
            0x5D0C84 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D0C89);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d99f1(&mut r) { self.gen_bt.push(0x5D0C89); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D0A97, 0x5D0C89);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5D0C8A => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D0C8F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5D0C8F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D0A97, 0x5D0C8F);
                pc = 0x5D0C10;
                continue;
            }
            0x5D0C94 => {
                fl_a = edi & edi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D0CAE; continue; }
                pc = 0x5D0C98;
                continue;
            }
            0x5D0C98 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D0C9D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5D0C9D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D0A97, 0x5D0C9D);
                pc = 0x5D0C9D;
                continue;
            }
            0x5D0C9D => {
                esi = eax;
                let tgt = self.m.r32(0x61A3DC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D0CA5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5D0CA5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D0A97, 0x5D0CA5);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D0CAB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6ae4(&mut r) { self.gen_bt.push(0x5D0CAB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D0A97, 0x5D0CAB);
                self.m.w32(esi, (eax));
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5D0CAE;
                continue;
            }
            0x5D0CAE => {
                eax = edi;
                pc = 0x5D0C84;
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5d0bdb (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d0bdb(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D0BDB, 0);
        let mut pc = 0x5D0BDBu32;
        loop {
            match pc {
            0x5D0BDB => {
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D0BE2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db86e(&mut r) { self.gen_bt.push(0x5D0BE2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D0BDB, 0x5D0BE2);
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

    /// WA 0x5d0cb2 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d0cb2(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D0CB2, 0);
        let mut pc = 0x5D0CB2u32;
        loop {
            match pc {
            0x5D0CB2 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                ecx = self.m.r32(ebp.wrapping_add(0xC));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx; fl_b = ebx;
                if fl_a <= fl_b { pc = 0x5D0CE7; continue; }
                pc = 0x5D0CBF;
                continue;
            }
            0x5D0CBF => {
                { let v = 0xFFFFFFE0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = 0;
                fl_a = 0; fl_b = 0;
                eax = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                { let n = ((edx as u64) << 32) | eax as u64; let d = ecx as u64; if d == 0 { return Err(Gap::Insn(0x5D0CC4)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                fl_a = eax; fl_b = self.m.r32(ebp.wrapping_add(0x10));
                if fl_a >= fl_b { pc = 0x5D0CE7; continue; }
                pc = 0x5D0CCB;
                continue;
            }
            0x5D0CCB => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D0CD0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5D0CD0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D0CB2, 0x5D0CD0);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(eax, (0xC));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D0CE0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1150(&mut r) { self.gen_bt.push(0x5D0CE0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D0CB2, 0x5D0CE0);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5D0D28;
                continue;
            }
            0x5D0CE7 => {
                ecx = ecx.wrapping_mul(self.m.r32(ebp.wrapping_add(0x10)));
                fl_a = self.m.r32(ebp.wrapping_add(8)); fl_b = ebx;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                if fl_a == fl_b { pc = 0x5D0CFF; continue; }
                pc = 0x5D0CF4;
                continue;
            }
            0x5D0CF4 => {
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D0CFC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db4b3(&mut r) { self.gen_bt.push(0x5D0CFC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D0CB2, 0x5D0CFC);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = eax;
                pc = 0x5D0CFF;
                continue;
            }
            0x5D0CFF => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D0D08);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0a97(&mut r) { self.gen_bt.push(0x5D0D08); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D0CB2, 0x5D0D08);
                edi = eax;
                fl_a = edi & edi; fl_b = 0;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a == 0 { pc = 0x5D0D24; continue; }
                pc = 0x5D0D10;
                continue;
            }
            0x5D0D10 => {
                fl_a = ebx; fl_b = esi;
                if fl_a >= fl_b { pc = 0x5D0D24; continue; }
                pc = 0x5D0D14;
                continue;
            }
            0x5D0D14 => {
                fl_a = esi; fl_b = ebx;
                esi = esi.wrapping_sub(ebx);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = edi;
                ebx = ebx.wrapping_add(edi);
                fl_a = ebx; fl_b = addo;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D0D21);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x5D0D21); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D0CB2, 0x5D0D21);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x5D0D24;
                continue;
            }
            0x5D0D24 => {
                eax = edi;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5D0D28;
                continue;
            }
            0x5D0D28 => {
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

    /// WA 0x5d0db9 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d0db9(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D0DB9, 0);
        let mut pc = 0x5D0DB9u32;
        loop {
            match pc {
            0x5D0DB9 => {
                { let v = 0xC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x681270; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D0DC5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d99ac(&mut r) { self.gen_bt.push(0x5D0DC5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D0DB9, 0x5D0DC5);
                ecx = self.m.r32(ebp.wrapping_add(8));
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx; fl_b = edi;
                if fl_a <= fl_b { pc = 0x5D0DFC; continue; }
                pc = 0x5D0DCE;
                continue;
            }
            0x5D0DCE => {
                { let v = 0xFFFFFFE0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                edx = 0;
                fl_a = 0; fl_b = 0;
                { let n = ((edx as u64) << 32) | eax as u64; let d = ecx as u64; if d == 0 { return Err(Gap::Insn(0x5D0DD3)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                fl_a = eax; fl_b = self.m.r32(ebp.wrapping_add(0xC));
                eax = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5D0DFC; continue; }
                pc = 0x5D0DDD;
                continue;
            }
            0x5D0DDD => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D0DE2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5D0DE2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D0DB9, 0x5D0DE2);
                self.m.w32(eax, (0xC));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D0DF2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1150(&mut r) { self.gen_bt.push(0x5D0DF2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D0DB9, 0x5D0DF2);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                pc = 0x5D0DF5;
                continue;
            }
            0x5D0DF5 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5D0ED1;
                continue;
            }
            0x5D0DFC => {
                ecx = ecx.wrapping_mul(self.m.r32(ebp.wrapping_add(0xC)));
                esi = ecx;
                self.m.w32(ebp.wrapping_add(8), (esi));
                fl_a = esi; fl_b = edi;
                if fl_a != fl_b { pc = 0x5D0E0C; continue; }
                pc = 0x5D0E09;
                continue;
            }
            0x5D0E09 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = 0;
                pc = 0x5D0E0C;
                continue;
            }
            0x5D0E0C => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(ebp.wrapping_sub(0x1C), (ebx));
                fl_a = esi; fl_b = 0xFFFFFFE0;
                if fl_a > fl_b { pc = 0x5D0E7F; continue; }
                pc = 0x5D0E16;
                continue;
            }
            0x5D0E16 => {
                fl_a = self.m.r32(0x8C3128); fl_b = 3;
                if fl_a != fl_b { pc = 0x5D0E6A; continue; }
                pc = 0x5D0E1F;
                continue;
            }
            0x5D0E1F => {
                let addo = 0xF;
                esi = esi.wrapping_add(0xF);
                fl_a = esi; fl_b = addo;
                esi = esi & 0xFFFFFFF0;
                fl_a = esi; fl_b = 0;
                self.m.w32(ebp.wrapping_add(0xC), (esi));
                eax = self.m.r32(ebp.wrapping_add(8));
                fl_a = eax; fl_b = self.m.r32(0x8C3118);
                if fl_a > fl_b { pc = 0x5D0E6A; continue; }
                pc = 0x5D0E33;
                continue;
            }
            0x5D0E33 => {
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D0E3A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db946(&mut r) { self.gen_bt.push(0x5D0E3A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D0DB9, 0x5D0E3A);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ebp.wrapping_sub(4), (edi));
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D0E46);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc248(&mut r) { self.gen_bt.push(0x5D0E46); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D0DB9, 0x5D0E46);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ebp.wrapping_sub(0x1C), (eax));
                self.m.w32(ebp.wrapping_sub(4), (0xFFFFFFFE));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D0E56);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0eb5(&mut r) { self.gen_bt.push(0x5D0E56); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D0DB9, 0x5D0E56);
                ebx = self.m.r32(ebp.wrapping_sub(0x1C));
                fl_a = ebx; fl_b = edi;
                if fl_a == fl_b { pc = 0x5D0E6E; continue; }
                pc = 0x5D0E5D;
                continue;
            }
            0x5D0E5D => {
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D0E67);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x5D0E67); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D0DB9, 0x5D0E67);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x5D0E6A;
                continue;
            }
            0x5D0E6A => {
                fl_a = ebx; fl_b = edi;
                if fl_a != fl_b { pc = 0x5D0ECF; continue; }
                pc = 0x5D0E6E;
                continue;
            }
            0x5D0E6E => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(0x6B2198); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A218);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D0E7D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5D0E7D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D0DB9, 0x5D0E7D);
                ebx = eax;
                pc = 0x5D0E7F;
                continue;
            }
            0x5D0E7F => {
                fl_a = ebx; fl_b = edi;
                if fl_a != fl_b { pc = 0x5D0ECF; continue; }
                pc = 0x5D0E83;
                continue;
            }
            0x5D0E83 => {
                fl_a = self.m.r32(0x6B2044); fl_b = edi;
                if fl_a == fl_b { pc = 0x5D0EBE; continue; }
                pc = 0x5D0E8B;
                continue;
            }
            0x5D0E8B => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D0E91);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db7ae(&mut r) { self.gen_bt.push(0x5D0E91); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D0DB9, 0x5D0E91);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5D0E0C; continue; }
                pc = 0x5D0E9A;
                continue;
            }
            0x5D0E9A => {
                eax = self.m.r32(ebp.wrapping_add(0x10));
                fl_a = eax; fl_b = edi;
                if fl_a == fl_b { pc = 0x5D0DF5; continue; }
                pc = 0x5D0EA5;
                continue;
            }
            0x5D0EA5 => {
                self.m.w32(eax, (0xC));
                pc = 0x5D0DF5;
                continue;
            }
            0x5D0EBE => {
                fl_a = ebx; fl_b = edi;
                if fl_a != fl_b { pc = 0x5D0ECF; continue; }
                pc = 0x5D0EC2;
                continue;
            }
            0x5D0EC2 => {
                eax = self.m.r32(ebp.wrapping_add(0x10));
                fl_a = eax; fl_b = edi;
                if fl_a == fl_b { pc = 0x5D0ECF; continue; }
                pc = 0x5D0EC9;
                continue;
            }
            0x5D0EC9 => {
                self.m.w32(eax, (0xC));
                pc = 0x5D0ECF;
                continue;
            }
            0x5D0ECF => {
                eax = ebx;
                pc = 0x5D0ED1;
                continue;
            }
            0x5D0ED1 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D0ED6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d99f1(&mut r) { self.gen_bt.push(0x5D0ED6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D0DB9, 0x5D0ED6);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5d0eb5 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d0eb5(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D0EB5, 0);
        let mut pc = 0x5D0EB5u32;
        loop {
            match pc {
            0x5D0EB5 => {
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D0EBC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db86e(&mut r) { self.gen_bt.push(0x5D0EBC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D0EB5, 0x5D0EBC);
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

    /// WA 0x5d1174 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d1174(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D1174, 0);
        let mut pc = 0x5D1174u32;
        loop {
            match pc {
            0x5D1174 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D1180);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1150(&mut r) { self.gen_bt.push(0x5D1180); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D1174, 0x5D1180);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5d1184 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d1184(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D1184, 0);
        let mut pc = 0x5D1184u32;
        loop {
            match pc {
            0x5D1184 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ebp.wrapping_add(0x14));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi; fl_b = edi;
                if fl_a != fl_b { pc = 0x5D1196; continue; }
                pc = 0x5D1192;
                continue;
            }
            0x5D1192 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5D11FB;
                continue;
            }
            0x5D1196 => {
                fl_a = self.m.r32(ebp.wrapping_add(8)); fl_b = edi;
                if fl_a != fl_b { pc = 0x5D11B6; continue; }
                pc = 0x5D119B;
                continue;
            }
            0x5D119B => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D11A0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5D11A0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D1184, 0x5D11A0);
                { let v = 0x16; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(eax, (esi));
                pc = 0x5D11A5;
                continue;
            }
            0x5D11A5 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D11AF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1150(&mut r) { self.gen_bt.push(0x5D11AF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D1184, 0x5D11AF);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                eax = esi;
                pc = 0x5D11FB;
                continue;
            }
            0x5D11B6 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x10)); fl_b = edi;
                if fl_a == fl_b { pc = 0x5D11D1; continue; }
                pc = 0x5D11BB;
                continue;
            }
            0x5D11BB => {
                fl_a = self.m.r32(ebp.wrapping_add(0xC)); fl_b = esi;
                if fl_a < fl_b { pc = 0x5D11D1; continue; }
                pc = 0x5D11C0;
                continue;
            }
            0x5D11C0 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D11CC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x5D11CC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D1184, 0x5D11CC);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x5D1192;
                continue;
            }
            0x5D11D1 => {
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D11DD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x5D11DD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D1184, 0x5D11DD);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = self.m.r32(ebp.wrapping_add(0x10)); fl_b = edi;
                if fl_a == fl_b { pc = 0x5D119B; continue; }
                pc = 0x5D11E5;
                continue;
            }
            0x5D11E5 => {
                fl_a = self.m.r32(ebp.wrapping_add(0xC)); fl_b = esi;
                if fl_a >= fl_b { pc = 0x5D11F8; continue; }
                pc = 0x5D11EA;
                continue;
            }
            0x5D11EA => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D11EF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5D11EF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D1184, 0x5D11EF);
                { let v = 0x22; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(eax, (ecx));
                esi = ecx;
                pc = 0x5D11A5;
                continue;
            }
            0x5D11F8 => {
                { let v = 0x16; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5D11FB;
                continue;
            }
            0x5D11FB => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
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

    /// WA 0x5d11ff (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d11ff(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D11FF, 0);
        let mut pc = 0x5D11FFu32;
        loop {
            match pc {
            0x5D11FF => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                eax = self.m.r32(ebp.wrapping_add(0x14));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = edi;
                if fl_a == fl_b { pc = 0x5D1254; continue; }
                pc = 0x5D120D;
                continue;
            }
            0x5D120D => {
                fl_a = self.m.r32(ebp.wrapping_add(8)); fl_b = edi;
                if fl_a != fl_b { pc = 0x5D122D; continue; }
                pc = 0x5D1212;
                continue;
            }
            0x5D1212 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D1217);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5D1217); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D11FF, 0x5D1217);
                { let v = 0x16; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(eax, (esi));
                pc = 0x5D121C;
                continue;
            }
            0x5D121C => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D1226);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1150(&mut r) { self.gen_bt.push(0x5D1226); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D11FF, 0x5D1226);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                eax = esi;
                pc = 0x5D1256;
                continue;
            }
            0x5D122D => {
                fl_a = self.m.r32(ebp.wrapping_add(0x10)); fl_b = edi;
                if fl_a == fl_b { pc = 0x5D1212; continue; }
                pc = 0x5D1232;
                continue;
            }
            0x5D1232 => {
                fl_a = self.m.r32(ebp.wrapping_add(0xC)); fl_b = eax;
                if fl_a >= fl_b { pc = 0x5D1245; continue; }
                pc = 0x5D1237;
                continue;
            }
            0x5D1237 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D123C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5D123C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D11FF, 0x5D123C);
                { let v = 0x22; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(eax, (ecx));
                esi = ecx;
                pc = 0x5D121C;
                continue;
            }
            0x5D1245 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D1251);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d3f30(&mut r) { self.gen_bt.push(0x5D1251); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D11FF, 0x5D1251);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x5D1254;
                continue;
            }
            0x5D1254 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5D1256;
                continue;
            }
            0x5D1256 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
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

    /// WA 0x5d12f1 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d12f1(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D12F1, 0);
        let mut pc = 0x5D12F1u32;
        loop {
            match pc {
            0x5D12F1 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                eax = ebp.wrapping_add(0x18);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D130B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1691(&mut r) { self.gen_bt.push(0x5D130B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D12F1, 0x5D130B);
                let addo = 0x18;
                esp = esp.wrapping_add(0x18);
                fl_a = esp; fl_b = addo;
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

    /// WA 0x5d1310 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d1310(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D1310, 0);
        let mut pc = 0x5D1310u32;
        loop {
            match pc {
            0x5D1310 => {
                eax = ecx;
                { let v = (self.m.r32(eax.wrapping_add(4)) & 0); self.m.w32(eax.wrapping_add(4), v); }
                fl_a = self.m.r32(eax.wrapping_add(4)); fl_b = 0;
                { let v = (self.m.r32(eax.wrapping_add(8)) & 0); self.m.w32(eax.wrapping_add(8), v); }
                fl_a = self.m.r32(eax.wrapping_add(8)); fl_b = 0;
                self.m.w32(eax, (0x61EAD0));
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5d1321 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d1321(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D1321, 0);
        let mut pc = 0x5D1321u32;
        loop {
            match pc {
            0x5D1321 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(8));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                self.m.w32(edi, (0x61EAD0));
                eax = self.m.r32(ebx);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5D135C; continue; }
                pc = 0x5D1336;
                continue;
            }
            0x5D1336 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D133C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9670(&mut r) { self.gen_bt.push(0x5D133C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D1321, 0x5D133C);
                esi = eax;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D1345);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0f65(&mut r) { self.gen_bt.push(0x5D1345); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D1321, 0x5D1345);
                fl_a = eax & eax; fl_b = 0;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(edi.wrapping_add(4), (eax));
                if fl_a == 0 { pc = 0x5D1360; continue; }
                pc = 0x5D134E;
                continue;
            }
            0x5D134E => {
                { let v = self.m.r32(ebx); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D1357);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d147c(&mut r) { self.gen_bt.push(0x5D1357); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D1321, 0x5D1357);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x5D1360;
                continue;
            }
            0x5D135C => {
                { let v = (self.m.r32(edi.wrapping_add(4)) & 0); self.m.w32(edi.wrapping_add(4), v); }
                fl_a = self.m.r32(edi.wrapping_add(4)); fl_b = 0;
                pc = 0x5D1360;
                continue;
            }
            0x5D1360 => {
                self.m.w32(edi.wrapping_add(8), (1));
                eax = edi;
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

    /// WA 0x5d147c (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d147c(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D147C, 0);
        let mut pc = 0x5D147Cu32;
        loop {
            match pc {
            0x5D147C => {
                ecx = self.m.r32(esp.wrapping_add(4));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx; fl_b = ebx;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == fl_b { pc = 0x5D1491; continue; }
                pc = 0x5D1489;
                continue;
            }
            0x5D1489 => {
                edi = self.m.r32(esp.wrapping_add(0x14));
                fl_a = edi; fl_b = ebx;
                if fl_a > fl_b { pc = 0x5D14AC; continue; }
                pc = 0x5D1491;
                continue;
            }
            0x5D1491 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D1496);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5D1496); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D147C, 0x5D1496);
                { let v = 0x16; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(eax, (esi));
                pc = 0x5D149B;
                continue;
            }
            0x5D149B => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D14A5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1150(&mut r) { self.gen_bt.push(0x5D14A5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D147C, 0x5D14A5);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                eax = esi;
                pc = 0x5D14DD;
                continue;
            }
            0x5D14AC => {
                esi = self.m.r32(esp.wrapping_add(0x18));
                fl_a = esi; fl_b = ebx;
                if fl_a != fl_b { pc = 0x5D14B8; continue; }
                pc = 0x5D14B4;
                continue;
            }
            0x5D14B4 => {
                self.m.w8(ecx, ((ebx & 0xFF)) as u8);
                pc = 0x5D1491;
                continue;
            }
            0x5D14B8 => {
                edx = ecx;
                pc = 0x5D14BA;
                continue;
            }
            0x5D14BA => {
                eax = (eax & !0xFF) | (((self.m.r8(esi) as u32)) & 0xFF);
                self.m.w8(edx, ((eax & 0xFF)) as u8);
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = 0;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = 0;
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x5D14C7; continue; }
                pc = 0x5D14C4;
                continue;
            }
            0x5D14C4 => {
                edi = edi.wrapping_sub(1);
                fl_a = edi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D14BA; continue; }
                pc = 0x5D14C7;
                continue;
            }
            0x5D14C7 => {
                fl_a = edi; fl_b = ebx;
                if fl_a != fl_b { pc = 0x5D14DB; continue; }
                pc = 0x5D14CB;
                continue;
            }
            0x5D14CB => {
                self.m.w8(ecx, ((ebx & 0xFF)) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D14D2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5D14D2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D147C, 0x5D14D2);
                { let v = 0x22; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(eax, (ecx));
                esi = ecx;
                pc = 0x5D149B;
                continue;
            }
            0x5D14DB => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5D14DD;
                continue;
            }
            0x5D14DD => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5d150b (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d150b(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D150B, 0);
        let mut pc = 0x5D150Bu32;
        loop {
            match pc {
            0x5D150B => {
                eax = self.m.r32(esp.wrapping_add(4));
                let addo = 9;
                ecx = ecx.wrapping_add(9);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 9;
                eax = eax.wrapping_add(9);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D151C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ddbf0(&mut r) { self.gen_bt.push(0x5D151C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D150B, 0x5D151C);
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5d1526 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d1526(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D1526, 0);
        let mut pc = 0x5D1526u32;
        loop {
            match pc {
            0x5D1526 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                fl_a = esp; fl_b = 0x20;
                esp = esp.wrapping_sub(0x20);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ebp.wrapping_add(0x14)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x5D1554; continue; }
                pc = 0x5D1534;
                continue;
            }
            0x5D1534 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D1539);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5D1539); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D1526, 0x5D1539);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(eax, (0x16));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D1549);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1150(&mut r) { self.gen_bt.push(0x5D1549); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D1526, 0x5D1549);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x5D15ED;
                continue;
            }
            0x5D1554 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ebp.wrapping_add(0xC));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(ebp.wrapping_add(0x10));
                fl_a = edi; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5D1581; continue; }
                pc = 0x5D1560;
                continue;
            }
            0x5D1560 => {
                fl_a = esi; fl_b = ebx;
                if fl_a != fl_b { pc = 0x5D1581; continue; }
                pc = 0x5D1564;
                continue;
            }
            0x5D1564 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D1569);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5D1569); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D1526, 0x5D1569);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(eax, (0x16));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D1579);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1150(&mut r) { self.gen_bt.push(0x5D1579); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D1526, 0x5D1579);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x5D15EB;
                continue;
            }
            0x5D1581 => {
                eax = 0x7FFFFFFF;
                fl_a = edi; fl_b = eax;
                self.m.w32(ebp.wrapping_sub(0x1C), (eax));
                if fl_a > fl_b { pc = 0x5D1590; continue; }
                pc = 0x5D158D;
                continue;
            }
            0x5D158D => {
                self.m.w32(ebp.wrapping_sub(0x1C), (edi));
                pc = 0x5D1590;
                continue;
            }
            0x5D1590 => {
                { let v = self.m.r32(ebp.wrapping_add(0x1C)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(0x20);
                { let v = self.m.r32(ebp.wrapping_add(0x18)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_sub(0x14), (0x42));
                { let v = self.m.r32(ebp.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_sub(0x18), (esi));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_sub(0x20), (esi));
                let tgt = self.m.r32(ebp.wrapping_add(8));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D15AD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5D15AD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D1526, 0x5D15AD);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                fl_a = esi; fl_b = ebx;
                self.m.w32(ebp.wrapping_add(0x14), (eax));
                if fl_a == fl_b { pc = 0x5D15EB; continue; }
                pc = 0x5D15B7;
                continue;
            }
            0x5D15B7 => {
                fl_a = eax; fl_b = ebx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5D15DD; continue; }
                pc = 0x5D15BB;
                continue;
            }
            0x5D15BB => {
                { let v = (self.m.r32(ebp.wrapping_sub(0x1C)).wrapping_sub(1)); self.m.w32(ebp.wrapping_sub(0x1C), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x1C)); fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x5D15C7; continue; }
                pc = 0x5D15C0;
                continue;
            }
            0x5D15C0 => {
                eax = self.m.r32(ebp.wrapping_sub(0x20));
                self.m.w8(eax, ((ebx & 0xFF)) as u8);
                pc = 0x5D15D8;
                continue;
            }
            0x5D15C7 => {
                eax = ebp.wrapping_sub(0x20);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D15D1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dd035(&mut r) { self.gen_bt.push(0x5D15D1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D1526, 0x5D15D1);
                fl_a = eax; fl_b = 0xFFFFFFFF;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a == fl_b { pc = 0x5D15DD; continue; }
                pc = 0x5D15D8;
                continue;
            }
            0x5D15D8 => {
                eax = self.m.r32(ebp.wrapping_add(0x14));
                pc = 0x5D15EB;
                continue;
            }
            0x5D15DD => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ebp.wrapping_sub(0x1C)); fl_b = ebx;
                self.m.w8(esi.wrapping_add(edi.wrapping_mul(1)).wrapping_sub(1), ((ebx & 0xFF)) as u8);
                eax = (eax & !0xFF) | ((((fl_a as i32) >= (fl_b as i32)) as u32) & 0xFF);
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                pc = 0x5D15EB;
                continue;
            }
            0x5D15EB => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5D15ED;
                continue;
            }
            0x5D15ED => {
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp; ebp = self.m.r32(esp); esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5d15f0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d15f0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D15F0, 0);
        let mut pc = 0x5D15F0u32;
        loop {
            match pc {
            0x5D15F0 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ebp.wrapping_add(0x10)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x5D1618; continue; }
                pc = 0x5D15FB;
                continue;
            }
            0x5D15FB => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D1600);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5D1600); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D15F0, 0x5D1600);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(eax, (0x16));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D1610);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1150(&mut r) { self.gen_bt.push(0x5D1610); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D15F0, 0x5D1610);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x5D1673;
                continue;
            }
            0x5D1618 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ebp.wrapping_add(8));
                fl_a = esi; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5D1625; continue; }
                pc = 0x5D1620;
                continue;
            }
            0x5D1620 => {
                fl_a = self.m.r32(ebp.wrapping_add(0xC)); fl_b = ebx;
                if fl_a > fl_b { pc = 0x5D1632; continue; }
                pc = 0x5D1625;
                continue;
            }
            0x5D1625 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D162A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5D162A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D15F0, 0x5D162A);
                self.m.w32(eax, (0x16));
                pc = 0x5D1662;
                continue;
            }
            0x5D1632 => {
                { let v = self.m.r32(ebp.wrapping_add(0x18)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x5DDCCF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D1649);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1526(&mut r) { self.gen_bt.push(0x5D1649); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D15F0, 0x5D1649);
                let addo = 0x18;
                esp = esp.wrapping_add(0x18);
                fl_a = esp; fl_b = addo;
                fl_a = eax; fl_b = ebx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5D1652; continue; }
                pc = 0x5D1650;
                continue;
            }
            0x5D1650 => {
                self.m.w8(esi, ((ebx & 0xFF)) as u8);
                pc = 0x5D1652;
                continue;
            }
            0x5D1652 => {
                fl_a = eax; fl_b = 0xFFFFFFFE;
                if fl_a != fl_b { pc = 0x5D1672; continue; }
                pc = 0x5D1657;
                continue;
            }
            0x5D1657 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D165C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5D165C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D15F0, 0x5D165C);
                self.m.w32(eax, (0x22));
                pc = 0x5D1662;
                continue;
            }
            0x5D1662 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D166C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1150(&mut r) { self.gen_bt.push(0x5D166C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D15F0, 0x5D166C);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x5D1672;
                continue;
            }
            0x5D1672 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5D1673;
                continue;
            }
            0x5D1673 => {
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

    /// WA 0x5d1676 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d1676(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D1676, 0);
        let mut pc = 0x5D1676u32;
        loop {
            match pc {
            0x5D1676 => {
                { let v = self.m.r32(esp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esp.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esp.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esp.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D168D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d15f0(&mut r) { self.gen_bt.push(0x5D168D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D1676, 0x5D168D);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5d1691 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d1691(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D1691, 0);
        let mut pc = 0x5D1691u32;
        loop {
            match pc {
            0x5D1691 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ebp.wrapping_add(0x14)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x5D16BD; continue; }
                pc = 0x5D169D;
                continue;
            }
            0x5D169D => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D16A2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5D16A2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D1691, 0x5D16A2);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(eax, (0x16));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D16B2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1150(&mut r) { self.gen_bt.push(0x5D16B2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D1691, 0x5D16B2);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x5D1793;
                continue;
            }
            0x5D16BD => {
                fl_a = self.m.r32(ebp.wrapping_add(0x10)); fl_b = ebx;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ebp.wrapping_add(8));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a != fl_b { pc = 0x5D16D7; continue; }
                pc = 0x5D16C7;
                continue;
            }
            0x5D16C7 => {
                fl_a = esi; fl_b = ebx;
                if fl_a != fl_b { pc = 0x5D16DB; continue; }
                pc = 0x5D16CB;
                continue;
            }
            0x5D16CB => {
                fl_a = self.m.r32(ebp.wrapping_add(0xC)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x5D16E2; continue; }
                pc = 0x5D16D0;
                continue;
            }
            0x5D16D0 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5D1791;
                continue;
            }
            0x5D16D7 => {
                fl_a = esi; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5D16E2; continue; }
                pc = 0x5D16DB;
                continue;
            }
            0x5D16DB => {
                edi = self.m.r32(ebp.wrapping_add(0xC));
                fl_a = edi; fl_b = ebx;
                if fl_a > fl_b { pc = 0x5D16F2; continue; }
                pc = 0x5D16E2;
                continue;
            }
            0x5D16E2 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D16E7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5D16E7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D1691, 0x5D16E7);
                self.m.w32(eax, (0x16));
                pc = 0x5D1781;
                continue;
            }
            0x5D16F2 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D16F7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5D16F7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D1691, 0x5D16F7);
                fl_a = edi; fl_b = self.m.r32(ebp.wrapping_add(0x10));
                { let v = self.m.r32(ebp.wrapping_add(0x1C)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x18)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a <= fl_b { pc = 0x5D1732; continue; }
                pc = 0x5D1705;
                continue;
            }
            0x5D1705 => {
                edi = self.m.r32(eax);
                eax = self.m.r32(ebp.wrapping_add(0x10));
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x5DDCCF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D1717);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1526(&mut r) { self.gen_bt.push(0x5D1717); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D1691, 0x5D1717);
                let addo = 0x18;
                esp = esp.wrapping_add(0x18);
                fl_a = esp; fl_b = addo;
                fl_a = eax; fl_b = 0xFFFFFFFE;
                if fl_a != fl_b { pc = 0x5D176B; continue; }
                pc = 0x5D171F;
                continue;
            }
            0x5D171F => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D1724);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5D1724); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D1691, 0x5D1724);
                fl_a = self.m.r32(eax); fl_b = 0x22;
                if fl_a != fl_b { pc = 0x5D178E; continue; }
                pc = 0x5D1729;
                continue;
            }
            0x5D1729 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D172E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5D172E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D1691, 0x5D172E);
                self.m.w32(eax, (edi));
                pc = 0x5D178E;
                continue;
            }
            0x5D1732 => {
                eax = self.m.r32(eax);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x5DDCCF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_sub(4), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D1743);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1526(&mut r) { self.gen_bt.push(0x5D1743); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D1691, 0x5D1743);
                let addo = 0x18;
                esp = esp.wrapping_add(0x18);
                fl_a = esp; fl_b = addo;
                fl_a = eax; fl_b = 0xFFFFFFFE;
                self.m.w8(esi.wrapping_add(edi.wrapping_mul(1)).wrapping_sub(1), ((ebx & 0xFF)) as u8);
                if fl_a != fl_b { pc = 0x5D176B; continue; }
                pc = 0x5D174F;
                continue;
            }
            0x5D174F => {
                fl_a = self.m.r32(ebp.wrapping_add(0x10)); fl_b = 0xFFFFFFFF;
                if fl_a != fl_b { pc = 0x5D176F; continue; }
                pc = 0x5D1755;
                continue;
            }
            0x5D1755 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D175A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5D175A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D1691, 0x5D175A);
                fl_a = self.m.r32(eax); fl_b = 0x22;
                if fl_a != fl_b { pc = 0x5D178E; continue; }
                pc = 0x5D175F;
                continue;
            }
            0x5D175F => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D1764);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5D1764); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D1691, 0x5D1764);
                ecx = self.m.r32(ebp.wrapping_sub(4));
                self.m.w32(eax, (ecx));
                pc = 0x5D178E;
                continue;
            }
            0x5D176B => {
                fl_a = eax; fl_b = ebx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5D1791; continue; }
                pc = 0x5D176F;
                continue;
            }
            0x5D176F => {
                fl_a = eax; fl_b = 0xFFFFFFFE;
                self.m.w8(esi, ((ebx & 0xFF)) as u8);
                if fl_a != fl_b { pc = 0x5D178E; continue; }
                pc = 0x5D1776;
                continue;
            }
            0x5D1776 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D177B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5D177B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D1691, 0x5D177B);
                self.m.w32(eax, (0x22));
                pc = 0x5D1781;
                continue;
            }
            0x5D1781 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D178B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1150(&mut r) { self.gen_bt.push(0x5D178B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D1691, 0x5D178B);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                pc = 0x5D178E;
                continue;
            }
            0x5D178E => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x5D1791;
                continue;
            }
            0x5D1791 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5D1793;
                continue;
            }
            0x5D1793 => {
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp; ebp = self.m.r32(esp); esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5d1796 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d1796(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D1796, 0);
        let mut pc = 0x5D1796u32;
        loop {
            match pc {
            0x5D1796 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                fl_a = esp; fl_b = 0x20;
                esp = esp.wrapping_sub(0x20);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ebp.wrapping_add(0xC)); fl_b = esi;
                if fl_a != fl_b { pc = 0x5D17C1; continue; }
                pc = 0x5D17A4;
                continue;
            }
            0x5D17A4 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D17A9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5D17A9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D1796, 0x5D17A9);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(eax, (0x16));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D17B9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1150(&mut r) { self.gen_bt.push(0x5D17B9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D1796, 0x5D17B9);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x5D17E8;
                continue;
            }
            0x5D17C1 => {
                { let v = self.m.r32(ebp.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(0x20);
                { let v = self.m.r32(ebp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_sub(0x1C), (0x7FFFFFFF));
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_sub(0x14), (0x42));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_sub(0x18), (esi));
                self.m.w32(ebp.wrapping_sub(0x20), (esi));
                let tgt = self.m.r32(ebp.wrapping_add(8));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D17E5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5D17E5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D1796, 0x5D17E5);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                pc = 0x5D17E8;
                continue;
            }
            0x5D17E8 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp; ebp = self.m.r32(esp); esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5d17eb (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d17eb(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D17EB, 0);
        let mut pc = 0x5D17EBu32;
        loop {
            match pc {
            0x5D17EB => {
                { let v = self.m.r32(esp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x5DD1DF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D17FF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1796(&mut r) { self.gen_bt.push(0x5D17FF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D17EB, 0x5D17FF);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5d1803 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d1803(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D1803, 0);
        let mut pc = 0x5D1803u32;
        loop {
            match pc {
            0x5D1803 => {
                eax = self.m.r32(esp.wrapping_add(4));
                fl_a = eax & eax; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                self.m.w8(esi.wrapping_add(0xC), (0) as u8);
                if fl_a != 0 { pc = 0x5D1875; continue; }
                pc = 0x5D1812;
                continue;
            }
            0x5D1812 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D1817);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dcd75(&mut r) { self.gen_bt.push(0x5D1817); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D1803, 0x5D1817);
                self.m.w32(esi.wrapping_add(8), (eax));
                ecx = self.m.r32(eax.wrapping_add(0x6C));
                self.m.w32(esi, (ecx));
                ecx = self.m.r32(eax.wrapping_add(0x68));
                self.m.w32(esi.wrapping_add(4), (ecx));
                ecx = self.m.r32(esi);
                fl_a = ecx; fl_b = self.m.r32(0x696B48);
                if fl_a == fl_b { pc = 0x5D1841; continue; }
                pc = 0x5D182F;
                continue;
            }
            0x5D182F => {
                ecx = self.m.r32(0x696A64);
                fl_a = self.m.r32(eax.wrapping_add(0x70)) & ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x5D1841; continue; }
                pc = 0x5D183A;
                continue;
            }
            0x5D183A => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D183F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5deff0(&mut r) { self.gen_bt.push(0x5D183F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D1803, 0x5D183F);
                self.m.w32(esi, (eax));
                pc = 0x5D1841;
                continue;
            }
            0x5D1841 => {
                eax = self.m.r32(esi.wrapping_add(4));
                fl_a = eax; fl_b = self.m.r32(0x696968);
                if fl_a == fl_b { pc = 0x5D1862; continue; }
                pc = 0x5D184C;
                continue;
            }
            0x5D184C => {
                eax = self.m.r32(esi.wrapping_add(8));
                ecx = self.m.r32(0x696A64);
                fl_a = self.m.r32(eax.wrapping_add(0x70)) & ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x5D1862; continue; }
                pc = 0x5D185A;
                continue;
            }
            0x5D185A => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D185F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5de88d(&mut r) { self.gen_bt.push(0x5D185F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D1803, 0x5D185F);
                self.m.w32(esi.wrapping_add(4), (eax));
                pc = 0x5D1862;
                continue;
            }
            0x5D1862 => {
                eax = self.m.r32(esi.wrapping_add(8));
                fl_a = (((self.m.r8(eax.wrapping_add(0x70)) as u32) & 2) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5D187F; continue; }
                pc = 0x5D186B;
                continue;
            }
            0x5D186B => {
                { let v = (self.m.r32(eax.wrapping_add(0x70)) | 2); self.m.w32(eax.wrapping_add(0x70), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x70)); fl_b = 0;
                self.m.w8(esi.wrapping_add(0xC), (1) as u8);
                pc = 0x5D187F;
                continue;
            }
            0x5D1875 => {
                ecx = self.m.r32(eax);
                self.m.w32(esi, (ecx));
                eax = self.m.r32(eax.wrapping_add(4));
                self.m.w32(esi.wrapping_add(4), (eax));
                pc = 0x5D187F;
                continue;
            }
            0x5D187F => {
                eax = esi;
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

    /// WA 0x5d1885 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d1885(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D1885, 0);
        let mut pc = 0x5D1885u32;
        loop {
            match pc {
            0x5D1885 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                fl_a = esp; fl_b = 0x14;
                esp = esp.wrapping_sub(0x14);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp.wrapping_sub(0x14);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D1897);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1803(&mut r) { self.gen_bt.push(0x5D1897); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D1885, 0x5D1897);
                edx = self.m.r32(ebp.wrapping_add(8));
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edx; fl_b = esi;
                if fl_a != fl_b { pc = 0x5D18CF; continue; }
                pc = 0x5D18A0;
                continue;
            }
            0x5D18A0 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D18A5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5D18A5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D1885, 0x5D18A5);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(eax, (0x16));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D18B5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1150(&mut r) { self.gen_bt.push(0x5D18B5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D1885, 0x5D18B5);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                fl_a = (((self.m.r8(ebp.wrapping_sub(8)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x5D18C5; continue; }
                pc = 0x5D18BE;
                continue;
            }
            0x5D18BE => {
                eax = self.m.r32(ebp.wrapping_sub(0xC));
                { let v = (self.m.r32(eax.wrapping_add(0x70)) & 0xFFFFFFFD); self.m.w32(eax.wrapping_add(0x70), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x70)); fl_b = 0;
                pc = 0x5D18C5;
                continue;
            }
            0x5D18C5 => {
                eax = 0x7FFFFFFF;
                pc = 0x5D1A9C;
                continue;
            }
            0x5D18CF => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(ebp.wrapping_add(0xC));
                fl_a = ebx; fl_b = esi;
                if fl_a != fl_b { pc = 0x5D1906; continue; }
                pc = 0x5D18D7;
                continue;
            }
            0x5D18D7 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D18DC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5D18DC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D1885, 0x5D18DC);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(eax, (0x16));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D18EC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1150(&mut r) { self.gen_bt.push(0x5D18EC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D1885, 0x5D18EC);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                fl_a = (((self.m.r8(ebp.wrapping_sub(8)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x5D18FC; continue; }
                pc = 0x5D18F5;
                continue;
            }
            0x5D18F5 => {
                eax = self.m.r32(ebp.wrapping_sub(0xC));
                { let v = (self.m.r32(eax.wrapping_add(0x70)) & 0xFFFFFFFD); self.m.w32(eax.wrapping_add(0x70), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x70)); fl_b = 0;
                pc = 0x5D18FC;
                continue;
            }
            0x5D18FC => {
                eax = 0x7FFFFFFF;
                pc = 0x5D1A9B;
                continue;
            }
            0x5D1906 => {
                eax = self.m.r32(ebp.wrapping_sub(0x10));
                fl_a = self.m.r32(eax.wrapping_add(8)); fl_b = esi;
                if fl_a != fl_b { pc = 0x5D1932; continue; }
                pc = 0x5D190E;
                continue;
            }
            0x5D190E => {
                eax = ebp.wrapping_sub(0x14);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D1919);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d2e50(&mut r) { self.gen_bt.push(0x5D1919); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D1885, 0x5D1919);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = (((self.m.r8(ebp.wrapping_sub(8)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x5D1A9B; continue; }
                pc = 0x5D1926;
                continue;
            }
            0x5D1926 => {
                ecx = self.m.r32(ebp.wrapping_sub(0xC));
                { let v = (self.m.r32(ecx.wrapping_add(0x70)) & 0xFFFFFFFD); self.m.w32(ecx.wrapping_add(0x70), v); }
                fl_a = self.m.r32(ecx.wrapping_add(0x70)); fl_b = 0;
                pc = 0x5D1A9B;
                continue;
            }
            0x5D1932 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0x200;
                pc = 0x5D1938;
                continue;
            }
            0x5D1938 => {
                ecx = (ecx & !0xFFFF) | (((self.m.r8(edx) as u32)) & 0xFFFF);
                ecx = (ecx & 0xFFFF);
                esi = (ecx & 0xFF);
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = 0;
                fl_a = (((self.m.r8(esi.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x1D)) as u32) & 4) & 0xFF); fl_b = 0;
                self.m.w32(ebp.wrapping_add(8), (edx));
                if fl_a == 0 { pc = 0x5D19A6; continue; }
                pc = 0x5D194D;
                continue;
            }
            0x5D194D => {
                fl_a = (((self.m.r8(edx) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x5D1956; continue; }
                pc = 0x5D1952;
                continue;
            }
            0x5D1952 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5D19C2;
                continue;
            }
            0x5D1956 => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(eax.wrapping_add(4)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp.wrapping_sub(4);
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edx.wrapping_sub(1);
                fl_a = edx; fl_b = 0;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(eax.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(0x14);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D1972);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e003c(&mut r) { self.gen_bt.push(0x5D1972); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D1885, 0x5D1972);
                let addo = 0x24;
                esp = esp.wrapping_add(0x24);
                fl_a = esp; fl_b = addo;
                fl_a = eax; fl_b = 1;
                if fl_a != fl_b { pc = 0x5D1981; continue; }
                pc = 0x5D197A;
                continue;
            }
            0x5D197A => {
                eax = (eax & !0xFFFF) | (((self.m.r8(ebp.wrapping_sub(4)) as u32)) & 0xFFFF);
                pc = 0x5D199B;
                continue;
            }
            0x5D1981 => {
                fl_a = eax; fl_b = 2;
                if fl_a != fl_b { pc = 0x5D1A57; continue; }
                pc = 0x5D198A;
                continue;
            }
            0x5D198A => {
                eax = (eax & !0xFFFF) | (((self.m.r8(ebp.wrapping_sub(4)) as u32)) & 0xFFFF);
                ecx = (ecx & !0xFFFF) | (((self.m.r8(ebp.wrapping_sub(3)) as u32)) & 0xFFFF);
                fl_c = (((((eax & 0xFFFF)) & 0xFFFF) as u64) >> (16 - 8)) as u32 & 1;
                eax = (eax & !0xFFFF) | (((eax & 0xFFFF).wrapping_shl(8 & 31)) & 0xFFFF);
                fl_a = (((eax & 0xFFFF)) & 0xFFFF); fl_b = 0;
                let addo = (((ecx & 0xFFFF)) & 0xFFFF);
                eax = (eax & !0xFFFF) | (((eax & 0xFFFF).wrapping_add((ecx & 0xFFFF))) & 0xFFFF);
                fl_a = (((eax & 0xFFFF)) & 0xFFFF); fl_b = addo;
                pc = 0x5D199B;
                continue;
            }
            0x5D199B => {
                { let v = (self.m.r32(ebp.wrapping_add(8)).wrapping_add(1)); self.m.w32(ebp.wrapping_add(8), v); }
                fl_a = self.m.r32(ebp.wrapping_add(8)); fl_b = 0;
                esi = (eax & 0xFFFF);
                eax = self.m.r32(ebp.wrapping_sub(0x10));
                pc = 0x5D19C2;
                continue;
            }
            0x5D19A6 => {
                edx = (ecx & 0xFFFF);
                ecx = edx.wrapping_add(eax.wrapping_mul(1));
                fl_a = (((self.m.r8(ecx.wrapping_add(0x1D)) as u32) & 0x10) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5D19BF; continue; }
                pc = 0x5D19B2;
                continue;
            }
            0x5D19B2 => {
                ecx = (ecx & !0xFFFF) | (((self.m.r8(ecx.wrapping_add(0x11D)) as u32)) & 0xFFFF);
                esi = (ecx & 0xFFFF);
                pc = 0x5D19C2;
                continue;
            }
            0x5D19BF => {
                esi = (edx & 0xFFFF);
                pc = 0x5D19C2;
                continue;
            }
            0x5D19C2 => {
                ecx = (ecx & !0xFFFF) | (((self.m.r8(ebx) as u32)) & 0xFFFF);
                ecx = (ecx & 0xFFFF);
                edx = (ecx & 0xFF);
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = 0;
                fl_a = (((self.m.r8(edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x1D)) as u32) & 4) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5D1A29; continue; }
                pc = 0x5D19D4;
                continue;
            }
            0x5D19D4 => {
                fl_a = (((self.m.r8(ebx) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x5D19DD; continue; }
                pc = 0x5D19D9;
                continue;
            }
            0x5D19D9 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5D1A45;
                continue;
            }
            0x5D19DD => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(eax.wrapping_add(4)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp.wrapping_sub(4);
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx.wrapping_sub(1);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(eax.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(0x14);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D19FB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e003c(&mut r) { self.gen_bt.push(0x5D19FB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D1885, 0x5D19FB);
                let addo = 0x24;
                esp = esp.wrapping_add(0x24);
                fl_a = esp; fl_b = addo;
                fl_a = eax; fl_b = 1;
                if fl_a != fl_b { pc = 0x5D1A0A; continue; }
                pc = 0x5D1A03;
                continue;
            }
            0x5D1A03 => {
                eax = (eax & !0xFFFF) | (((self.m.r8(ebp.wrapping_sub(4)) as u32)) & 0xFFFF);
                pc = 0x5D1A20;
                continue;
            }
            0x5D1A0A => {
                fl_a = eax; fl_b = 2;
                if fl_a != fl_b { pc = 0x5D1A57; continue; }
                pc = 0x5D1A0F;
                continue;
            }
            0x5D1A0F => {
                eax = (eax & !0xFFFF) | (((self.m.r8(ebp.wrapping_sub(4)) as u32)) & 0xFFFF);
                ecx = (ecx & !0xFFFF) | (((self.m.r8(ebp.wrapping_sub(3)) as u32)) & 0xFFFF);
                fl_c = (((((eax & 0xFFFF)) & 0xFFFF) as u64) >> (16 - 8)) as u32 & 1;
                eax = (eax & !0xFFFF) | (((eax & 0xFFFF).wrapping_shl(8 & 31)) & 0xFFFF);
                fl_a = (((eax & 0xFFFF)) & 0xFFFF); fl_b = 0;
                let addo = (((ecx & 0xFFFF)) & 0xFFFF);
                eax = (eax & !0xFFFF) | (((eax & 0xFFFF).wrapping_add((ecx & 0xFFFF))) & 0xFFFF);
                fl_a = (((eax & 0xFFFF)) & 0xFFFF); fl_b = addo;
                pc = 0x5D1A20;
                continue;
            }
            0x5D1A20 => {
                ecx = (eax & 0xFFFF);
                eax = self.m.r32(ebp.wrapping_sub(0x10));
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = 0;
                pc = 0x5D1A45;
                continue;
            }
            0x5D1A29 => {
                edx = (ecx & 0xFFFF);
                ecx = edx.wrapping_add(eax.wrapping_mul(1));
                fl_a = (((self.m.r8(ecx.wrapping_add(0x1D)) as u32) & 0x10) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5D1A42; continue; }
                pc = 0x5D1A35;
                continue;
            }
            0x5D1A35 => {
                ecx = (ecx & !0xFFFF) | (((self.m.r8(ecx.wrapping_add(0x11D)) as u32)) & 0xFFFF);
                ecx = (ecx & 0xFFFF);
                pc = 0x5D1A45;
                continue;
            }
            0x5D1A42 => {
                ecx = (edx & 0xFFFF);
                pc = 0x5D1A45;
                continue;
            }
            0x5D1A45 => {
                fl_a = (((ecx & 0xFFFF)) & 0xFFFF); fl_b = (((esi & 0xFFFF)) & 0xFFFF);
                if fl_a != fl_b { pc = 0x5D1A76; continue; }
                pc = 0x5D1A4A;
                continue;
            }
            0x5D1A4A => {
                fl_a = (((esi & 0xFFFF) & (esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5D1A8B; continue; }
                pc = 0x5D1A4F;
                continue;
            }
            0x5D1A4F => {
                edx = self.m.r32(ebp.wrapping_add(8));
                pc = 0x5D1938;
                continue;
            }
            0x5D1A57 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D1A5C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5D1A5C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D1885, 0x5D1A5C);
                self.m.w32(eax, (0x16));
                fl_a = (((self.m.r8(ebp.wrapping_sub(8)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x5D1A6F; continue; }
                pc = 0x5D1A68;
                continue;
            }
            0x5D1A68 => {
                eax = self.m.r32(ebp.wrapping_sub(0xC));
                { let v = (self.m.r32(eax.wrapping_add(0x70)) & 0xFFFFFFFD); self.m.w32(eax.wrapping_add(0x70), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x70)); fl_b = 0;
                pc = 0x5D1A6F;
                continue;
            }
            0x5D1A6F => {
                eax = 0x7FFFFFFF;
                pc = 0x5D1A9A;
                continue;
            }
            0x5D1A76 => {
                eax = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                eax = eax & 2;
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                fl_a = (((self.m.r8(ebp.wrapping_sub(8)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x5D1A9A; continue; }
                pc = 0x5D1A82;
                continue;
            }
            0x5D1A82 => {
                ecx = self.m.r32(ebp.wrapping_sub(0xC));
                { let v = (self.m.r32(ecx.wrapping_add(0x70)) & 0xFFFFFFFD); self.m.w32(ecx.wrapping_add(0x70), v); }
                fl_a = self.m.r32(ecx.wrapping_add(0x70)); fl_b = 0;
                pc = 0x5D1A9A;
                continue;
            }
            0x5D1A8B => {
                fl_a = (((self.m.r8(ebp.wrapping_sub(8)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x5D1A98; continue; }
                pc = 0x5D1A91;
                continue;
            }
            0x5D1A91 => {
                eax = self.m.r32(ebp.wrapping_sub(0xC));
                { let v = (self.m.r32(eax.wrapping_add(0x70)) & 0xFFFFFFFD); self.m.w32(eax.wrapping_add(0x70), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x70)); fl_b = 0;
                pc = 0x5D1A98;
                continue;
            }
            0x5D1A98 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5D1A9A;
                continue;
            }
            0x5D1A9A => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5D1A9B;
                continue;
            }
            0x5D1A9B => {
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5D1A9C;
                continue;
            }
            0x5D1A9C => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp; ebp = self.m.r32(esp); esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5d1a9f (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d1a9f(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D1A9F, 0);
        let mut pc = 0x5D1A9Fu32;
        loop {
            match pc {
            0x5D1A9F => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D1AAE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1885(&mut r) { self.gen_bt.push(0x5D1AAE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D1A9F, 0x5D1AAE);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5d1ab2 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d1ab2(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D1AB2, 0);
        let mut pc = 0x5D1AB2u32;
        loop {
            match pc {
            0x5D1AB2 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                fl_a = esp; fl_b = 0x14;
                esp = esp.wrapping_sub(0x14);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp.wrapping_sub(0x14);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D1AC4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1803(&mut r) { self.gen_bt.push(0x5D1AC4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D1AB2, 0x5D1AC4);
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ebp.wrapping_add(8)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x5D1AF9; continue; }
                pc = 0x5D1ACB;
                continue;
            }
            0x5D1ACB => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D1AD0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5D1AD0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D1AB2, 0x5D1AD0);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(eax, (0x16));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D1AE0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1150(&mut r) { self.gen_bt.push(0x5D1AE0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D1AB2, 0x5D1AE0);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                fl_a = (((self.m.r8(ebp.wrapping_sub(8)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x5D1AEF; continue; }
                pc = 0x5D1AE8;
                continue;
            }
            0x5D1AE8 => {
                eax = self.m.r32(ebp.wrapping_sub(0xC));
                { let v = (self.m.r32(eax.wrapping_add(0x70)) & 0xFFFFFFFD); self.m.w32(eax.wrapping_add(0x70), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x70)); fl_b = 0;
                pc = 0x5D1AEF;
                continue;
            }
            0x5D1AEF => {
                eax = 0x7FFFFFFF;
                pc = 0x5D1BB7;
                continue;
            }
            0x5D1AF9 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ebp.wrapping_add(0xC));
                fl_a = esi; fl_b = ebx;
                if fl_a != fl_b { pc = 0x5D1B2F; continue; }
                pc = 0x5D1B01;
                continue;
            }
            0x5D1B01 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D1B06);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5D1B06); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D1AB2, 0x5D1B06);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(eax, (0x16));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D1B16);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1150(&mut r) { self.gen_bt.push(0x5D1B16); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D1AB2, 0x5D1B16);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                fl_a = (((self.m.r8(ebp.wrapping_sub(8)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x5D1B25; continue; }
                pc = 0x5D1B1E;
                continue;
            }
            0x5D1B1E => {
                eax = self.m.r32(ebp.wrapping_sub(0xC));
                { let v = (self.m.r32(eax.wrapping_add(0x70)) & 0xFFFFFFFD); self.m.w32(eax.wrapping_add(0x70), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x70)); fl_b = 0;
                pc = 0x5D1B25;
                continue;
            }
            0x5D1B25 => {
                eax = 0x7FFFFFFF;
                pc = 0x5D1BB6;
                continue;
            }
            0x5D1B2F => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(ebp.wrapping_sub(0x10));
                fl_a = self.m.r32(edi.wrapping_add(8)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x5D1B45; continue; }
                pc = 0x5D1B38;
                continue;
            }
            0x5D1B38 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D1B41);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ddbf0(&mut r) { self.gen_bt.push(0x5D1B41); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D1AB2, 0x5D1B41);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5D1BC0;
                continue;
            }
            0x5D1B45 => {
                eax = self.m.r32(ebp.wrapping_add(8));
                ecx = (ecx & !0xFFFF) | (((self.m.r8(eax) as u32)) & 0xFFFF);
                ecx = (ecx & 0xFFFF);
                edx = (ecx & 0xFF);
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                fl_a = (((self.m.r8(edx.wrapping_add(edi.wrapping_mul(1)).wrapping_add(0x1D)) as u32) & 4) & 0xFF); fl_b = 0;
                self.m.w32(ebp.wrapping_add(8), (eax));
                if fl_a == 0 { pc = 0x5D1B73; continue; }
                pc = 0x5D1B5D;
                continue;
            }
            0x5D1B5D => {
                eax = (eax & !0xFF) | (((self.m.r8(eax) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a != fl_b { pc = 0x5D1B67; continue; }
                pc = 0x5D1B63;
                continue;
            }
            0x5D1B63 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5D1B73;
                continue;
            }
            0x5D1B67 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                { let v = (self.m.r32(ebp.wrapping_add(8)).wrapping_add(1)); self.m.w32(ebp.wrapping_add(8), v); }
                fl_a = self.m.r32(ebp.wrapping_add(8)); fl_b = 0;
                edx = (edx & !0xFF00) | ((((ecx & 0xFF)) & 0xFF) << 8);
                edx = (edx & !0xFF) | (((eax & 0xFF)) & 0xFF);
                ecx = (edx & 0xFFFF);
                pc = 0x5D1B73;
                continue;
            }
            0x5D1B73 => {
                eax = (eax & !0xFFFF) | (((self.m.r8(esi) as u32)) & 0xFFFF);
                eax = (eax & 0xFFFF);
                edx = (eax & 0xFF);
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = 0;
                fl_a = (((self.m.r8(edx.wrapping_add(edi.wrapping_mul(1)).wrapping_add(0x1D)) as u32) & 4) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5D1B9D; continue; }
                pc = 0x5D1B85;
                continue;
            }
            0x5D1B85 => {
                edx = (edx & !0xFF) | (((self.m.r8(esi) as u32)) & 0xFF);
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                self.m.w8(ebp.wrapping_sub(1), ((edx & 0xFF)) as u8);
                if fl_a != fl_b { pc = 0x5D1B92; continue; }
                pc = 0x5D1B8E;
                continue;
            }
            0x5D1B8E => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5D1B9D;
                continue;
            }
            0x5D1B92 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                edx = (edx & !0xFF00) | ((((eax & 0xFF)) & 0xFF) << 8);
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = 0;
                edx = (edx & !0xFF) | (((self.m.r8(ebp.wrapping_sub(1)) as u32)) & 0xFF);
                eax = (edx & 0xFFFF);
                pc = 0x5D1B9D;
                continue;
            }
            0x5D1B9D => {
                fl_a = (((eax & 0xFFFF)) & 0xFFFF); fl_b = (((ecx & 0xFFFF)) & 0xFFFF);
                if fl_a != fl_b { pc = 0x5D1BBA; continue; }
                pc = 0x5D1BA2;
                continue;
            }
            0x5D1BA2 => {
                fl_a = (((ecx & 0xFFFF)) & 0xFFFF); fl_b = (((ebx & 0xFFFF)) & 0xFFFF);
                if fl_a != fl_b { pc = 0x5D1B45; continue; }
                pc = 0x5D1BA7;
                continue;
            }
            0x5D1BA7 => {
                fl_a = (((self.m.r8(ebp.wrapping_sub(8)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x5D1BB3; continue; }
                pc = 0x5D1BAC;
                continue;
            }
            0x5D1BAC => {
                eax = self.m.r32(ebp.wrapping_sub(0xC));
                { let v = (self.m.r32(eax.wrapping_add(0x70)) & 0xFFFFFFFD); self.m.w32(eax.wrapping_add(0x70), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x70)); fl_b = 0;
                pc = 0x5D1BB3;
                continue;
            }
            0x5D1BB3 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5D1BB5;
                continue;
            }
            0x5D1BB5 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5D1BB6;
                continue;
            }
            0x5D1BB6 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5D1BB7;
                continue;
            }
            0x5D1BB7 => {
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp; ebp = self.m.r32(esp); esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5D1BBA => {
                eax = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                eax = eax & 2;
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                pc = 0x5D1BC0;
                continue;
            }
            0x5D1BC0 => {
                fl_a = (((self.m.r8(ebp.wrapping_sub(8)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x5D1BB5; continue; }
                pc = 0x5D1BC5;
                continue;
            }
            0x5D1BC5 => {
                ecx = self.m.r32(ebp.wrapping_sub(0xC));
                { let v = (self.m.r32(ecx.wrapping_add(0x70)) & 0xFFFFFFFD); self.m.w32(ecx.wrapping_add(0x70), v); }
                fl_a = self.m.r32(ecx.wrapping_add(0x70)); fl_b = 0;
                pc = 0x5D1BB5;
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5d1bce (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d1bce(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D1BCE, 0);
        let mut pc = 0x5D1BCEu32;
        loop {
            match pc {
            0x5D1BCE => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D1BDD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1ab2(&mut r) { self.gen_bt.push(0x5D1BDD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D1BCE, 0x5D1BDD);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5d1e28 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d1e28(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D1E28, 0);
        let mut pc = 0x5D1E28u32;
        loop {
            match pc {
            0x5D1E28 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                fl_a = esp; fl_b = 0x10;
                esp = esp.wrapping_sub(0x10);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp.wrapping_sub(0x10);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D1E3A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1803(&mut r) { self.gen_bt.push(0x5D1E3A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D1E28, 0x5D1E3A);
                eax = self.m.r32(ebp.wrapping_add(8));
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = ebx;
                if fl_a != fl_b { pc = 0x5D1E6B; continue; }
                pc = 0x5D1E43;
                continue;
            }
            0x5D1E43 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D1E48);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5D1E48); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D1E28, 0x5D1E48);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(eax, (0x16));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D1E58);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1150(&mut r) { self.gen_bt.push(0x5D1E58); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D1E28, 0x5D1E58);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                fl_a = (((self.m.r8(ebp.wrapping_sub(4)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x5D1E67; continue; }
                pc = 0x5D1E60;
                continue;
            }
            0x5D1E60 => {
                eax = self.m.r32(ebp.wrapping_sub(8));
                { let v = (self.m.r32(eax.wrapping_add(0x70)) & 0xFFFFFFFD); self.m.w32(eax.wrapping_add(0x70), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x70)); fl_b = 0;
                pc = 0x5D1E67;
                continue;
            }
            0x5D1E67 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5D1EDF;
                continue;
            }
            0x5D1E6B => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ebp.wrapping_sub(0xC));
                fl_a = self.m.r32(esi.wrapping_add(8)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x5D1EAE; continue; }
                pc = 0x5D1E74;
                continue;
            }
            0x5D1E74 => {
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D1E7D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d47b0(&mut r) { self.gen_bt.push(0x5D1E7D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D1E28, 0x5D1E7D);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5D1EC2;
                continue;
            }
            0x5D1E81 => {
                edx = (ecx & 0xFF);
                fl_a = (((self.m.r8(edx.wrapping_add(esi.wrapping_mul(1)).wrapping_add(0x1D)) as u32) & 4) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5D1EA5; continue; }
                pc = 0x5D1E8B;
                continue;
            }
            0x5D1E8B => {
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                edx = (edx & !0xFF) | (((self.m.r8(eax) as u32)) & 0xFF);
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x5D1ED0; continue; }
                pc = 0x5D1E92;
                continue;
            }
            0x5D1E92 => {
                ecx = (ecx & 0xFFFF);
                edx = (edx & 0xFF);
                fl_c = ((ecx as u64) >> (32 - 8)) as u32 & 1;
                ecx = ecx.wrapping_shl(8 & 31);
                fl_a = ecx; fl_b = 0;
                ecx = ecx | edx;
                fl_a = ecx; fl_b = 0;
                fl_a = self.m.r32(ebp.wrapping_add(0xC)); fl_b = ecx;
                if fl_a != fl_b { pc = 0x5D1EAD; continue; }
                pc = 0x5D1EA2;
                continue;
            }
            0x5D1EA2 => {
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                pc = 0x5D1EC2;
                continue;
            }
            0x5D1EA5 => {
                edx = (ecx & 0xFFFF);
                fl_a = self.m.r32(ebp.wrapping_add(0xC)); fl_b = edx;
                if fl_a == fl_b { pc = 0x5D1EBA; continue; }
                pc = 0x5D1EAD;
                continue;
            }
            0x5D1EAD => {
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                pc = 0x5D1EAE;
                continue;
            }
            0x5D1EAE => {
                ecx = (ecx & !0xFFFF) | (((self.m.r8(eax) as u32)) & 0xFFFF);
                ecx = (ecx & 0xFFFF);
                fl_a = (((ecx & 0xFFFF)) & 0xFFFF); fl_b = (((ebx & 0xFFFF)) & 0xFFFF);
                if fl_a != fl_b { pc = 0x5D1E81; continue; }
                pc = 0x5D1EBA;
                continue;
            }
            0x5D1EBA => {
                ecx = (ecx & 0xFFFF);
                fl_a = self.m.r32(ebp.wrapping_add(0xC)); fl_b = ecx;
                if fl_a != fl_b { pc = 0x5D1ED0; continue; }
                pc = 0x5D1EC2;
                continue;
            }
            0x5D1EC2 => {
                fl_a = (((self.m.r8(ebp.wrapping_sub(4)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x5D1EDE; continue; }
                pc = 0x5D1EC7;
                continue;
            }
            0x5D1EC7 => {
                ecx = self.m.r32(ebp.wrapping_sub(8));
                { let v = (self.m.r32(ecx.wrapping_add(0x70)) & 0xFFFFFFFD); self.m.w32(ecx.wrapping_add(0x70), v); }
                fl_a = self.m.r32(ecx.wrapping_add(0x70)); fl_b = 0;
                pc = 0x5D1EDE;
                continue;
            }
            0x5D1ED0 => {
                fl_a = (((self.m.r8(ebp.wrapping_sub(4)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x5D1EDC; continue; }
                pc = 0x5D1ED5;
                continue;
            }
            0x5D1ED5 => {
                eax = self.m.r32(ebp.wrapping_sub(8));
                { let v = (self.m.r32(eax.wrapping_add(0x70)) & 0xFFFFFFFD); self.m.w32(eax.wrapping_add(0x70), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x70)); fl_b = 0;
                pc = 0x5D1EDC;
                continue;
            }
            0x5D1EDC => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5D1EDE;
                continue;
            }
            0x5D1EDE => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5D1EDF;
                continue;
            }
            0x5D1EDF => {
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp; ebp = self.m.r32(esp); esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5d1ee2 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d1ee2(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D1EE2, 0);
        let mut pc = 0x5D1EE2u32;
        loop {
            match pc {
            0x5D1EE2 => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D1EF1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1e28(&mut r) { self.gen_bt.push(0x5D1EF1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D1EE2, 0x5D1EF1);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5d1ef5 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d1ef5(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D1EF5, 0);
        let mut pc = 0x5D1EF5u32;
        loop {
            match pc {
            0x5D1EF5 => {
                { let v = 0x14; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x6812D0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D1F01);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d99ac(&mut r) { self.gen_bt.push(0x5D1F01); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D1EF5, 0x5D1F01);
                { let v = (self.m.r32(ebp.wrapping_sub(4)) & 0); self.m.w32(ebp.wrapping_sub(4), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                pc = 0x5D1F05;
                continue;
            }
            0x5D1F05 => {
                { let v = (self.m.r32(ebp.wrapping_add(0x10)).wrapping_sub(1)); self.m.w32(ebp.wrapping_add(0x10), v); }
                fl_a = self.m.r32(ebp.wrapping_add(0x10)); fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x5D1F44; continue; }
                pc = 0x5D1F0A;
                continue;
            }
            0x5D1F0A => {
                ecx = self.m.r32(ebp.wrapping_add(8));
                fl_a = ecx; fl_b = self.m.r32(ebp.wrapping_add(0xC));
                ecx = ecx.wrapping_sub(self.m.r32(ebp.wrapping_add(0xC)));
                self.m.w32(ebp.wrapping_add(8), (ecx));
                let tgt = self.m.r32(ebp.wrapping_add(0x14));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D1F16);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5D1F16); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D1EF5, 0x5D1F16);
                pc = 0x5D1F05;
                continue;
            }
            0x5D1F44 => {
                self.m.w32(ebp.wrapping_sub(4), (0xFFFFFFFE));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D1F50);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d99f1(&mut r) { self.gen_bt.push(0x5D1F50); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D1EF5, 0x5D1F50);
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5d1f53 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d1f53(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D1F53, 0);
        let mut pc = 0x5D1F53u32;
        loop {
            match pc {
            0x5D1F53 => {
                { let v = 0xC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x6812F0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D1F5F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d99ac(&mut r) { self.gen_bt.push(0x5D1F5F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D1F53, 0x5D1F5F);
                { let v = (self.m.r32(ebp.wrapping_sub(0x1C)) & 0); self.m.w32(ebp.wrapping_sub(0x1C), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x1C)); fl_b = 0;
                esi = self.m.r32(ebp.wrapping_add(0xC));
                eax = esi;
                eax = eax.wrapping_mul(self.m.r32(ebp.wrapping_add(0x10)));
                let addo = eax;
                { let v = (self.m.r32(ebp.wrapping_add(8)).wrapping_add(eax)); self.m.w32(ebp.wrapping_add(8), v); }
                fl_a = self.m.r32(ebp.wrapping_add(8)); fl_b = addo;
                { let v = (self.m.r32(ebp.wrapping_sub(4)) & 0); self.m.w32(ebp.wrapping_sub(4), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                pc = 0x5D1F73;
                continue;
            }
            0x5D1F73 => {
                { let v = (self.m.r32(ebp.wrapping_add(0x10)).wrapping_sub(1)); self.m.w32(ebp.wrapping_add(0x10), v); }
                fl_a = self.m.r32(ebp.wrapping_add(0x10)); fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x5D1F83; continue; }
                pc = 0x5D1F78;
                continue;
            }
            0x5D1F78 => {
                fl_a = self.m.r32(ebp.wrapping_add(8)); fl_b = esi;
                { let v = (self.m.r32(ebp.wrapping_add(8)).wrapping_sub(esi)); self.m.w32(ebp.wrapping_add(8), v); }
                ecx = self.m.r32(ebp.wrapping_add(8));
                let tgt = self.m.r32(ebp.wrapping_add(0x14));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D1F81);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5D1F81); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D1F53, 0x5D1F81);
                pc = 0x5D1F73;
                continue;
            }
            0x5D1F83 => {
                self.m.w32(ebp.wrapping_sub(0x1C), (1));
                self.m.w32(ebp.wrapping_sub(4), (0xFFFFFFFE));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D1F96);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1f9e(&mut r) { self.gen_bt.push(0x5D1F96); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D1F53, 0x5D1F96);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D1F9B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d99f1(&mut r) { self.gen_bt.push(0x5D1F9B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D1F53, 0x5D1F9B);
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5d1f9e (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d1f9e(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D1F9E, 0);
        let mut pc = 0x5D1F9Eu32;
        loop {
            match pc {
            0x5D1F9E => {
                fl_a = self.m.r32(ebp.wrapping_sub(0x1C)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5D1FB5; continue; }
                pc = 0x5D1FA4;
                continue;
            }
            0x5D1FA4 => {
                { let v = self.m.r32(ebp.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D1FB5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1ef5(&mut r) { self.gen_bt.push(0x5D1FB5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D1F9E, 0x5D1FB5);
                pc = 0x5D1FB5;
                continue;
            }
            0x5D1FB5 => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5d1fb6 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d1fb6(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D1FB6, 0);
        let mut pc = 0x5D1FB6u32;
        loop {
            match pc {
            0x5D1FB6 => {
                { let v = 0x10; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x681310; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D1FC2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d99ac(&mut r) { self.gen_bt.push(0x5D1FC2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D1FB6, 0x5D1FC2);
                eax = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(ebp.wrapping_sub(0x20), (eax));
                self.m.w32(ebp.wrapping_sub(4), (eax));
                self.m.w32(ebp.wrapping_sub(0x1C), (eax));
                pc = 0x5D1FCD;
                continue;
            }
            0x5D1FCD => {
                eax = self.m.r32(ebp.wrapping_sub(0x1C));
                fl_a = eax; fl_b = self.m.r32(ebp.wrapping_add(0x10));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5D1FE8; continue; }
                pc = 0x5D1FD5;
                continue;
            }
            0x5D1FD5 => {
                esi = self.m.r32(ebp.wrapping_add(8));
                ecx = esi;
                let tgt = self.m.r32(ebp.wrapping_add(0x14));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D1FDD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5D1FDD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D1FB6, 0x5D1FDD);
                let addo = self.m.r32(ebp.wrapping_add(0xC));
                esi = esi.wrapping_add(self.m.r32(ebp.wrapping_add(0xC)));
                fl_a = esi; fl_b = addo;
                self.m.w32(ebp.wrapping_add(8), (esi));
                { let v = (self.m.r32(ebp.wrapping_sub(0x1C)).wrapping_add(1)); self.m.w32(ebp.wrapping_sub(0x1C), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x1C)); fl_b = 0;
                pc = 0x5D1FCD;
                continue;
            }
            0x5D1FE8 => {
                self.m.w32(ebp.wrapping_sub(0x20), (1));
                self.m.w32(ebp.wrapping_sub(4), (0xFFFFFFFE));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D1FFB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d2003(&mut r) { self.gen_bt.push(0x5D1FFB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D1FB6, 0x5D1FFB);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D2000);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d99f1(&mut r) { self.gen_bt.push(0x5D2000); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D1FB6, 0x5D2000);
                esp = esp.wrapping_add(0x18);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5d2003 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d2003(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D2003, 0);
        let mut pc = 0x5D2003u32;
        loop {
            match pc {
            0x5D2003 => {
                fl_a = self.m.r32(ebp.wrapping_sub(0x20)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5D201A; continue; }
                pc = 0x5D2009;
                continue;
            }
            0x5D2009 => {
                { let v = self.m.r32(ebp.wrapping_add(0x18)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_sub(0x1C)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D201A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1ef5(&mut r) { self.gen_bt.push(0x5D201A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D2003, 0x5D201A);
                pc = 0x5D201A;
                continue;
            }
            0x5D201A => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5d224a (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d224a(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D224A, 0);
        let mut pc = 0x5D224Au32;
        loop {
            match pc {
            0x5D224A => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ebp.wrapping_add(8));
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ebp.wrapping_add(0x14)); fl_b = ebx;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a != fl_b { pc = 0x5D226A; continue; }
                pc = 0x5D225A;
                continue;
            }
            0x5D225A => {
                fl_a = esi; fl_b = ebx;
                if fl_a != fl_b { pc = 0x5D226E; continue; }
                pc = 0x5D225E;
                continue;
            }
            0x5D225E => {
                fl_a = self.m.r32(ebp.wrapping_add(0xC)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x5D2275; continue; }
                pc = 0x5D2263;
                continue;
            }
            0x5D2263 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5D2265;
                continue;
            }
            0x5D2265 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5D226A => {
                fl_a = esi; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5D2275; continue; }
                pc = 0x5D226E;
                continue;
            }
            0x5D226E => {
                edi = self.m.r32(ebp.wrapping_add(0xC));
                fl_a = edi; fl_b = ebx;
                if fl_a > fl_b { pc = 0x5D2290; continue; }
                pc = 0x5D2275;
                continue;
            }
            0x5D2275 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D227A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5D227A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D224A, 0x5D227A);
                { let v = 0x16; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(eax, (esi));
                pc = 0x5D227F;
                continue;
            }
            0x5D227F => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D2289);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1150(&mut r) { self.gen_bt.push(0x5D2289); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D224A, 0x5D2289);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                eax = esi;
                pc = 0x5D2265;
                continue;
            }
            0x5D2290 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x14)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x5D2299; continue; }
                pc = 0x5D2295;
                continue;
            }
            0x5D2295 => {
                self.m.w8(esi, ((ebx & 0xFF)) as u8);
                pc = 0x5D2263;
                continue;
            }
            0x5D2299 => {
                edx = self.m.r32(ebp.wrapping_add(0x10));
                fl_a = edx; fl_b = ebx;
                if fl_a != fl_b { pc = 0x5D22A4; continue; }
                pc = 0x5D22A0;
                continue;
            }
            0x5D22A0 => {
                self.m.w8(esi, ((ebx & 0xFF)) as u8);
                pc = 0x5D2275;
                continue;
            }
            0x5D22A4 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x14)); fl_b = 0xFFFFFFFF;
                eax = esi;
                if fl_a != fl_b { pc = 0x5D22BB; continue; }
                pc = 0x5D22AC;
                continue;
            }
            0x5D22AC => {
                ecx = (ecx & !0xFF) | (((self.m.r8(edx) as u32)) & 0xFF);
                self.m.w8(eax, ((ecx & 0xFF)) as u8);
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = 0;
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x5D22D4; continue; }
                pc = 0x5D22B6;
                continue;
            }
            0x5D22B6 => {
                edi = edi.wrapping_sub(1);
                fl_a = edi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D22AC; continue; }
                pc = 0x5D22B9;
                continue;
            }
            0x5D22B9 => {
                pc = 0x5D22D4;
                continue;
            }
            0x5D22BB => {
                ecx = (ecx & !0xFF) | (((self.m.r8(edx) as u32)) & 0xFF);
                self.m.w8(eax, ((ecx & 0xFF)) as u8);
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = 0;
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x5D22CD; continue; }
                pc = 0x5D22C5;
                continue;
            }
            0x5D22C5 => {
                edi = edi.wrapping_sub(1);
                fl_a = edi; fl_b = 0;
                if fl_a == 0 { pc = 0x5D22CD; continue; }
                pc = 0x5D22C8;
                continue;
            }
            0x5D22C8 => {
                { let v = (self.m.r32(ebp.wrapping_add(0x14)).wrapping_sub(1)); self.m.w32(ebp.wrapping_add(0x14), v); }
                fl_a = self.m.r32(ebp.wrapping_add(0x14)); fl_b = 0;
                if fl_a != 0 { pc = 0x5D22BB; continue; }
                pc = 0x5D22CD;
                continue;
            }
            0x5D22CD => {
                fl_a = self.m.r32(ebp.wrapping_add(0x14)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x5D22D4; continue; }
                pc = 0x5D22D2;
                continue;
            }
            0x5D22D2 => {
                self.m.w8(eax, ((ebx & 0xFF)) as u8);
                pc = 0x5D22D4;
                continue;
            }
            0x5D22D4 => {
                fl_a = edi; fl_b = ebx;
                if fl_a != fl_b { pc = 0x5D2263; continue; }
                pc = 0x5D22D8;
                continue;
            }
            0x5D22D8 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x14)); fl_b = 0xFFFFFFFF;
                if fl_a != fl_b { pc = 0x5D22ED; continue; }
                pc = 0x5D22DE;
                continue;
            }
            0x5D22DE => {
                eax = self.m.r32(ebp.wrapping_add(0xC));
                { let v = 0x50; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w8(esi.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(1), ((ebx & 0xFF)) as u8);
                eax = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5D2265;
                continue;
            }
            0x5D22ED => {
                self.m.w8(esi, ((ebx & 0xFF)) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D22F4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5D22F4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D224A, 0x5D22F4);
                { let v = 0x22; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(eax, (ecx));
                esi = ecx;
                pc = 0x5D227F;
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5d22fd (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d22fd(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D22FD, 0);
        let mut pc = 0x5D22FDu32;
        loop {
            match pc {
            0x5D22FD => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D2302);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dca35(&mut r) { self.gen_bt.push(0x5D2302); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D22FD, 0x5D2302);
                { let v = self.m.r32(esp.wrapping_add(4)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D230B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc895(&mut r) { self.gen_bt.push(0x5D230B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D22FD, 0x5D230B);
                { let v = self.m.r32(0x695DF8); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D2316);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dcb59(&mut r) { self.gen_bt.push(0x5D2316); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D22FD, 0x5D2316);
                { let v = 0xFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D231D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5D231D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D22FD, 0x5D231D);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5d2321 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d2321(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D2321, 0);
        let mut pc = 0x5D2321u32;
        loop {
            match pc {
            0x5D2321 => {
                { let v = 0x61EB10; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A2E0);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D232C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5D232C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D2321, 0x5D232C);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5D2346; continue; }
                pc = 0x5D2330;
                continue;
            }
            0x5D2330 => {
                { let v = 0x61EB00; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A2E4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D233C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5D233C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D2321, 0x5D233C);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5D2346; continue; }
                pc = 0x5D2340;
                continue;
            }
            0x5D2340 => {
                { let v = self.m.r32(esp.wrapping_add(4)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D2346);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5D2346); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D2321, 0x5D2346);
                pc = 0x5D2346;
                continue;
            }
            0x5D2346 => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5d2347 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d2347(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D2347, 0);
        let mut pc = 0x5D2347u32;
        loop {
            match pc {
            0x5D2347 => {
                { let v = self.m.r32(esp.wrapping_add(4)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D2350);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d2321(&mut r) { self.gen_bt.push(0x5D2350); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D2347, 0x5D2350);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                { let v = self.m.r32(esp.wrapping_add(4)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A350);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D235B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5D235B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D2347, 0x5D235B);
                return Err(Gap::Insn(0x5D235B));
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5d23a6 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d23a6(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D23A6, 0);
        let mut pc = 0x5D23A6u32;
        loop {
            match pc {
            0x5D23A6 => {
                ecx = self.m.r32(esp.wrapping_add(4));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx; fl_b = esi;
                if fl_a != fl_b { pc = 0x5D23CE; continue; }
                pc = 0x5D23B1;
                continue;
            }
            0x5D23B1 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D23B6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5D23B6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D23A6, 0x5D23B6);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(eax, (0x16));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D23C6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1150(&mut r) { self.gen_bt.push(0x5D23C6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D23A6, 0x5D23C6);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                { let v = 0x16; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5D23CE => {
                eax = self.m.r32(0x6B1FD8);
                fl_a = eax; fl_b = esi;
                if fl_a == fl_b { pc = 0x5D23B1; continue; }
                pc = 0x5D23D7;
                continue;
            }
            0x5D23D7 => {
                self.m.w32(ecx, (eax));
                eax = 0;
                fl_a = 0; fl_b = 0;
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

    /// WA 0x5d23dd (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d23dd(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D23DD, 0);
        let mut pc = 0x5D23DDu32;
        loop {
            match pc {
            0x5D23DD => {
                eax = self.m.r32(esp.wrapping_add(4));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = esi;
                if fl_a != fl_b { pc = 0x5D2405; continue; }
                pc = 0x5D23E8;
                continue;
            }
            0x5D23E8 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D23ED);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5D23ED); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D23DD, 0x5D23ED);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(eax, (0x16));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D23FD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1150(&mut r) { self.gen_bt.push(0x5D23FD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D23DD, 0x5D23FD);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                { let v = 0x16; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5D2405 => {
                fl_a = self.m.r32(0x6B1FD8); fl_b = esi;
                if fl_a == fl_b { pc = 0x5D23E8; continue; }
                pc = 0x5D240D;
                continue;
            }
            0x5D240D => {
                ecx = self.m.r32(0x6B1FE4);
                self.m.w32(eax, (ecx));
                eax = 0;
                fl_a = 0; fl_b = 0;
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

    /// WA 0x5d2619 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d2619(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D2619, 0);
        let mut pc = 0x5D2619u32;
        loop {
            match pc {
            0x5D2619 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                fl_a = esp; fl_b = 0x14;
                esp = esp.wrapping_sub(0x14);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ebp.wrapping_add(8));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi; fl_b = edi;
                self.m.w32(ebp.wrapping_sub(8), (edi));
                self.m.w32(ebp.wrapping_sub(0xC), (edi));
                self.m.w32(ebp.wrapping_sub(4), (edi));
                if fl_a != fl_b { pc = 0x5D2651; continue; }
                pc = 0x5D2633;
                continue;
            }
            0x5D2633 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D2638);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5D2638); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D2619, 0x5D2638);
                { let v = 0x16; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(eax, (esi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D2647);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1150(&mut r) { self.gen_bt.push(0x5D2647); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D2619, 0x5D2647);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                eax = esi;
                pc = 0x5D289B;
                continue;
            }
            0x5D2651 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x24; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D265F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x5D265F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D2619, 0x5D265F);
                ebx = self.m.r32(ebp.wrapping_add(0xC));
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = ebx; fl_b = edi;
                if fl_a == fl_b { pc = 0x5D2693; continue; }
                pc = 0x5D2669;
                continue;
            }
            0x5D2669 => {
                eax = self.m.r32(ebx.wrapping_add(4));
                fl_a = eax; fl_b = edi;
                ecx = self.m.r32(ebx);
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5D2684; continue; }
                pc = 0x5D2672;
                continue;
            }
            0x5D2672 => {
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5D2678; continue; }
                pc = 0x5D2674;
                continue;
            }
            0x5D2674 => {
                fl_a = ecx; fl_b = edi;
                if fl_a >= fl_b { pc = 0x5D2684; continue; }
                pc = 0x5D2678;
                continue;
            }
            0x5D2678 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D267D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5D267D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D2619, 0x5D267D);
                { let v = 0x16; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(eax, (esi));
                pc = 0x5D26AA;
                continue;
            }
            0x5D2684 => {
                fl_a = eax; fl_b = 7;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5D26B1; continue; }
                pc = 0x5D2689;
                continue;
            }
            0x5D2689 => {
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5D2693; continue; }
                pc = 0x5D268B;
                continue;
            }
            0x5D268B => {
                fl_a = ecx; fl_b = 0x93406FFF;
                if fl_a <= fl_b { pc = 0x5D26B1; continue; }
                pc = 0x5D2693;
                continue;
            }
            0x5D2693 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D2698);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5D2698); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D2619, 0x5D2698);
                { let v = 0x16; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(eax, (esi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D26A7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1150(&mut r) { self.gen_bt.push(0x5D26A7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D2619, 0x5D26A7);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                pc = 0x5D26AA;
                continue;
            }
            0x5D26AA => {
                eax = esi;
                pc = 0x5D289A;
                continue;
            }
            0x5D26B1 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D26B6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e132c(&mut r) { self.gen_bt.push(0x5D26B6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D2619, 0x5D26B6);
                eax = ebp.wrapping_sub(8);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D26BF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e13bc(&mut r) { self.gen_bt.push(0x5D26BF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D2619, 0x5D26BF);
                fl_a = eax & eax; fl_b = 0;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a == 0 { pc = 0x5D26D1; continue; }
                pc = 0x5D26C4;
                continue;
            }
            0x5D26C4 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D26CE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1032(&mut r) { self.gen_bt.push(0x5D26CE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D2619, 0x5D26CE);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                pc = 0x5D26D1;
                continue;
            }
            0x5D26D1 => {
                eax = ebp.wrapping_sub(0xC);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D26DA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e13f0(&mut r) { self.gen_bt.push(0x5D26DA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D2619, 0x5D26DA);
                fl_a = eax & eax; fl_b = 0;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a == 0 { pc = 0x5D26EC; continue; }
                pc = 0x5D26DF;
                continue;
            }
            0x5D26DF => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D26E9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1032(&mut r) { self.gen_bt.push(0x5D26E9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D2619, 0x5D26E9);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                pc = 0x5D26EC;
                continue;
            }
            0x5D26EC => {
                eax = ebp.wrapping_sub(4);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D26F5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e1424(&mut r) { self.gen_bt.push(0x5D26F5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D2619, 0x5D26F5);
                fl_a = eax & eax; fl_b = 0;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a == 0 { pc = 0x5D2707; continue; }
                pc = 0x5D26FA;
                continue;
            }
            0x5D26FA => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D2704);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1032(&mut r) { self.gen_bt.push(0x5D2704); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D2619, 0x5D2704);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                pc = 0x5D2707;
                continue;
            }
            0x5D2707 => {
                eax = self.m.r32(ebp.wrapping_add(0xC));
                ecx = self.m.r32(eax.wrapping_add(4));
                fl_a = ecx; fl_b = edi;
                ebx = self.m.r32(ebx);
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5D2781; continue; }
                pc = 0x5D2713;
                continue;
            }
            0x5D2713 => {
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5D271D; continue; }
                pc = 0x5D2715;
                continue;
            }
            0x5D2715 => {
                fl_a = ebx; fl_b = 0x3F480;
                if fl_a <= fl_b { pc = 0x5D2781; continue; }
                pc = 0x5D271D;
                continue;
            }
            0x5D271D => {
                eax = self.m.r32(ebp.wrapping_sub(4));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = ebx; fl_b = eax;
                ebx = ebx.wrapping_sub(eax);
                eax = ebp.wrapping_sub(0x14);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let c = (fl_a < fl_b) as u32; let a = ecx; let b = edx; fl_a = a; fl_b = b; fl_c = c; }
                ecx = fl_a.wrapping_sub(fl_b).wrapping_sub(fl_c);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_sub(0x14), (ebx));
                self.m.w32(ebp.wrapping_sub(0x10), (ecx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D2735);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d3284(&mut r) { self.gen_bt.push(0x5D2735); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D2619, 0x5D2735);
                fl_a = eax; fl_b = edi;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a != fl_b { pc = 0x5D289A; continue; }
                pc = 0x5D273F;
                continue;
            }
            0x5D273F => {
                fl_a = self.m.r32(ebp.wrapping_sub(8)); fl_b = edi;
                if fl_a == fl_b { pc = 0x5D2898; continue; }
                pc = 0x5D2748;
                continue;
            }
            0x5D2748 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D274E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e137b(&mut r) { self.gen_bt.push(0x5D274E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D2619, 0x5D274E);
                fl_a = eax & eax; fl_b = 0;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a == 0 { pc = 0x5D2898; continue; }
                pc = 0x5D2757;
                continue;
            }
            0x5D2757 => {
                eax = self.m.r32(ebp.wrapping_sub(0xC));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = self.m.r32(ebp.wrapping_sub(0x14)); fl_b = eax;
                { let v = (self.m.r32(ebp.wrapping_sub(0x14)).wrapping_sub(eax)); self.m.w32(ebp.wrapping_sub(0x14), v); }
                eax = ebp.wrapping_sub(0x14);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let c = (fl_a < fl_b) as u32; let a = self.m.r32(ebp.wrapping_sub(0x10)); let b = edx; fl_a = a; fl_b = b; fl_c = c; }
                self.m.w32(ebp.wrapping_sub(0x10), (fl_a.wrapping_sub(fl_b).wrapping_sub(fl_c)));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D276B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d3284(&mut r) { self.gen_bt.push(0x5D276B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D2619, 0x5D276B);
                fl_a = eax; fl_b = edi;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a != fl_b { pc = 0x5D289A; continue; }
                pc = 0x5D2775;
                continue;
            }
            0x5D2775 => {
                self.m.w32(esi.wrapping_add(0x20), (1));
                pc = 0x5D2898;
                continue;
            }
            0x5D2781 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D2788);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d3284(&mut r) { self.gen_bt.push(0x5D2788); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D2619, 0x5D2788);
                fl_a = eax; fl_b = edi;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a != fl_b { pc = 0x5D289A; continue; }
                pc = 0x5D2792;
                continue;
            }
            0x5D2792 => {
                fl_a = self.m.r32(ebp.wrapping_sub(8)); fl_b = edi;
                if fl_a == fl_b { pc = 0x5D27CA; continue; }
                pc = 0x5D2797;
                continue;
            }
            0x5D2797 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D279D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e137b(&mut r) { self.gen_bt.push(0x5D279D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D2619, 0x5D279D);
                fl_a = eax & eax; fl_b = 0;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a == 0 { pc = 0x5D27CA; continue; }
                pc = 0x5D27A2;
                continue;
            }
            0x5D27A2 => {
                ecx = self.m.r32(ebp.wrapping_sub(0xC));
                eax = self.m.r32(ebp.wrapping_sub(4));
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ecx = eax;
                eax = edx;
                self.m.w32(ebp.wrapping_add(8), (eax));
                eax = self.m.r32(esi);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ebx = eax;
                fl_a = ebx; fl_b = ecx;
                ebx = ebx.wrapping_sub(ecx);
                ecx = self.m.r32(ebp.wrapping_add(8));
                { let c = (fl_a < fl_b) as u32; let a = edx; let b = ecx; fl_a = a; fl_b = b; fl_c = c; }
                edx = fl_a.wrapping_sub(fl_b).wrapping_sub(fl_c);
                self.m.w32(ebp.wrapping_sub(0x10), (edx));
                self.m.w32(esi.wrapping_add(0x20), (1));
                pc = 0x5D27DE;
                continue;
            }
            0x5D27CA => {
                eax = self.m.r32(esi);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ebx = eax;
                eax = self.m.r32(ebp.wrapping_sub(4));
                ecx = edx;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = ebx; fl_b = eax;
                ebx = ebx.wrapping_sub(eax);
                { let c = (fl_a < fl_b) as u32; let a = ecx; let b = edx; fl_a = a; fl_b = b; fl_c = c; }
                ecx = fl_a.wrapping_sub(fl_b).wrapping_sub(fl_c);
                self.m.w32(ebp.wrapping_sub(0x10), (ecx));
                edx = ecx;
                pc = 0x5D27DE;
                continue;
            }
            0x5D27DE => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x3C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D27E8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e1470(&mut r) { self.gen_bt.push(0x5D27E8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D2619, 0x5D27E8);
                fl_a = eax; fl_b = edi;
                self.m.w32(esi, (eax));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5D27FA; continue; }
                pc = 0x5D27EE;
                continue;
            }
            0x5D27EE => {
                let addo = 0x3C;
                eax = eax.wrapping_add(0x3C);
                fl_a = eax; fl_b = addo;
                let addo = 0xFFFFFFC4;
                ebx = ebx.wrapping_add(0xFFFFFFC4);
                fl_a = ebx; fl_b = addo;
                { let v = (self.m.r32(ebp.wrapping_sub(0x10)).wrapping_add(0xFFFFFFFF).wrapping_add((fl_a < fl_b) as u32)); self.m.w32(ebp.wrapping_sub(0x10), v); }
                self.m.w32(esi, (eax));
                pc = 0x5D27FA;
                continue;
            }
            0x5D27FA => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x3C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_sub(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D2806);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db650(&mut r) { self.gen_bt.push(0x5D2806); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D2619, 0x5D2806);
                ebx = eax;
                eax = self.m.r32(esi.wrapping_add(4));
                ecx = edx;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = eax;
                ebx = ebx.wrapping_add(eax);
                fl_a = ebx; fl_b = addo;
                ecx = ecx.wrapping_add(edx).wrapping_add((fl_a < fl_b) as u32);
                { let v = 0x3C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_sub(0x10), (ecx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D281F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e1470(&mut r) { self.gen_bt.push(0x5D281F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D2619, 0x5D281F);
                fl_a = eax; fl_b = edi;
                self.m.w32(esi.wrapping_add(4), (eax));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5D2833; continue; }
                pc = 0x5D2826;
                continue;
            }
            0x5D2826 => {
                let addo = 0x3C;
                eax = eax.wrapping_add(0x3C);
                fl_a = eax; fl_b = addo;
                let addo = 0xFFFFFFC4;
                ebx = ebx.wrapping_add(0xFFFFFFC4);
                fl_a = ebx; fl_b = addo;
                { let v = (self.m.r32(ebp.wrapping_sub(0x10)).wrapping_add(0xFFFFFFFF).wrapping_add((fl_a < fl_b) as u32)); self.m.w32(ebp.wrapping_sub(0x10), v); }
                self.m.w32(esi.wrapping_add(4), (eax));
                pc = 0x5D2833;
                continue;
            }
            0x5D2833 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x3C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_sub(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D283F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db650(&mut r) { self.gen_bt.push(0x5D283F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D2619, 0x5D283F);
                ebx = eax;
                eax = self.m.r32(esi.wrapping_add(8));
                ecx = edx;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = eax;
                ebx = ebx.wrapping_add(eax);
                fl_a = ebx; fl_b = addo;
                ecx = ecx.wrapping_add(edx).wrapping_add((fl_a < fl_b) as u32);
                { let v = 0x18; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_sub(0x10), (ecx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D2858);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e1470(&mut r) { self.gen_bt.push(0x5D2858); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D2619, 0x5D2858);
                fl_a = eax; fl_b = edi;
                self.m.w32(esi.wrapping_add(8), (eax));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5D286C; continue; }
                pc = 0x5D285F;
                continue;
            }
            0x5D285F => {
                let addo = 0x18;
                eax = eax.wrapping_add(0x18);
                fl_a = eax; fl_b = addo;
                let addo = 0xFFFFFFE8;
                ebx = ebx.wrapping_add(0xFFFFFFE8);
                fl_a = ebx; fl_b = addo;
                { let v = (self.m.r32(ebp.wrapping_sub(0x10)).wrapping_add(0xFFFFFFFF).wrapping_add((fl_a < fl_b) as u32)); self.m.w32(ebp.wrapping_sub(0x10), v); }
                self.m.w32(esi.wrapping_add(8), (eax));
                pc = 0x5D286C;
                continue;
            }
            0x5D286C => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x18; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_sub(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D2878);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db650(&mut r) { self.gen_bt.push(0x5D2878); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D2619, 0x5D2878);
                fl_a = edx; fl_b = edi;
                ecx = eax;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5D28A9; continue; }
                pc = 0x5D287E;
                continue;
            }
            0x5D287E => {
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5D2884; continue; }
                pc = 0x5D2880;
                continue;
            }
            0x5D2880 => {
                fl_a = ecx; fl_b = edi;
                if fl_a <= fl_b { pc = 0x5D289F; continue; }
                pc = 0x5D2884;
                continue;
            }
            0x5D2884 => {
                eax = self.m.r32(esi.wrapping_add(0x18));
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                { let v = 7; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = edi as i32 as i64; if d == 0 { return Err(Gap::Insn(0x5D288D)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                let addo = ecx;
                { let v = (self.m.r32(esi.wrapping_add(0xC)).wrapping_add(ecx)); self.m.w32(esi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = addo;
                self.m.w32(esi.wrapping_add(0x18), (edx));
                pc = 0x5D2895;
                continue;
            }
            0x5D2895 => {
                let addo = ecx;
                { let v = (self.m.r32(esi.wrapping_add(0x1C)).wrapping_add(ecx)); self.m.w32(esi.wrapping_add(0x1C), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x1C)); fl_b = addo;
                pc = 0x5D2898;
                continue;
            }
            0x5D2898 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5D289A;
                continue;
            }
            0x5D289A => {
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5D289B;
                continue;
            }
            0x5D289B => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp; ebp = self.m.r32(esp); esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5D289F => {
                fl_a = edx; fl_b = edi;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5D2898; continue; }
                pc = 0x5D28A3;
                continue;
            }
            0x5D28A3 => {
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5D28A9; continue; }
                pc = 0x5D28A5;
                continue;
            }
            0x5D28A5 => {
                fl_a = ecx; fl_b = edi;
                if fl_a >= fl_b { pc = 0x5D2898; continue; }
                pc = 0x5D28A9;
                continue;
            }
            0x5D28A9 => {
                eax = self.m.r32(esi.wrapping_add(0x18));
                eax = eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(7);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let v = 7; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ebx as i32 as i64; if d == 0 { return Err(Gap::Insn(0x5D28B4)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                let addo = ecx;
                { let v = (self.m.r32(esi.wrapping_add(0xC)).wrapping_add(ecx)); self.m.w32(esi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0xC));
                fl_a = eax; fl_b = edi;
                self.m.w32(esi.wrapping_add(0x18), (edx));
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5D2895; continue; }
                pc = 0x5D28C3;
                continue;
            }
            0x5D28C3 => {
                let addo = 0x16D;
                ecx = ecx.wrapping_add(0x16D);
                fl_a = ecx; fl_b = addo;
                let addo = ecx;
                { let v = (self.m.r32(esi.wrapping_add(0x1C)).wrapping_add(ecx)); self.m.w32(esi.wrapping_add(0x1C), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x1C)); fl_b = addo;
                let addo = 0x1F;
                eax = eax.wrapping_add(0x1F);
                fl_a = eax; fl_b = addo;
                { let v = (self.m.r32(esi.wrapping_add(0x14)).wrapping_sub(1)); self.m.w32(esi.wrapping_add(0x14), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x14)); fl_b = 0;
                self.m.w32(esi.wrapping_add(0xC), (eax));
                self.m.w32(esi.wrapping_add(0x10), (0xB));
                pc = 0x5D2898;
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5d28de (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d28de(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D28DE, 0);
        let mut pc = 0x5D28DEu32;
        loop {
            match pc {
            0x5D28DE => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D28E4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d7e3c(&mut r) { self.gen_bt.push(0x5D28E4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D28DE, 0x5D28E4);
                esi = eax;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D28EC; continue; }
                pc = 0x5D28EA;
                continue;
            }
            0x5D28EA => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5D28EC => {
                { let v = self.m.r32(esp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D28F6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d2619(&mut r) { self.gen_bt.push(0x5D28F6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D28DE, 0x5D28F6);
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                eax = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = !eax;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = eax & esi;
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

    /// WA 0x5d2902 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d2902(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D2902, 0);
        let mut pc = 0x5D2902u32;
        loop {
            match pc {
            0x5D2902 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(8);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A11C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D2911);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5D2911); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D2902, 0x5D2911);
                eax = self.m.r32(ebp.wrapping_sub(8));
                ecx = self.m.r32(ebp.wrapping_sub(4));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x2AC18000;
                eax = eax.wrapping_add(0x2AC18000);
                fl_a = eax; fl_b = addo;
                { let v = 0x989680; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ecx.wrapping_add(0xFE624E21).wrapping_add((fl_a < fl_b) as u32);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D2930);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e1530(&mut r) { self.gen_bt.push(0x5D2930); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D2902, 0x5D2930);
                ecx = self.m.r32(ebp.wrapping_add(8));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x5D293C; continue; }
                pc = 0x5D2937;
                continue;
            }
            0x5D2937 => {
                self.m.w32(ecx, (eax));
                self.m.w32(ecx.wrapping_add(4), (edx));
                pc = 0x5D293C;
                continue;
            }
            0x5D293C => {
                esp = ebp; ebp = self.m.r32(esp); esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5d294b (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d294b(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D294B, 0);
        let mut pc = 0x5D294Bu32;
        loop {
            match pc {
            0x5D294B => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D2950);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dcd75(&mut r) { self.gen_bt.push(0x5D2950); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D294B, 0x5D2950);
                ecx = self.m.r32(eax.wrapping_add(0x14));
                ecx = ecx.wrapping_mul(0x343FD);
                let addo = 0x269EC3;
                ecx = ecx.wrapping_add(0x269EC3);
                fl_a = ecx; fl_b = addo;
                self.m.w32(eax.wrapping_add(0x14), (ecx));
                eax = ecx;
                fl_c = (eax >> (16 - 1)) & 1;
                eax = (eax >> (0x10 & 31));
                fl_a = eax; fl_b = 0;
                eax = eax & 0x7FFF;
                fl_a = eax; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5d2e1b (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d2e1b(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D2E1B, 0);
        let mut pc = 0x5D2E1Bu32;
        loop {
            match pc {
            0x5D2E1B => {
                edx = self.m.r32(esp.wrapping_add(8));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(8));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5D2E25;
                continue;
            }
            0x5D2E25 => {
                eax = (self.m.r8(esi) as u32);
                ecx = eax.wrapping_sub(0x41);
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = 0;
                fl_a = ecx; fl_b = 0x19;
                if fl_a > fl_b { pc = 0x5D2E34; continue; }
                pc = 0x5D2E31;
                continue;
            }
            0x5D2E31 => {
                let addo = 0x20;
                eax = eax.wrapping_add(0x20);
                fl_a = eax; fl_b = addo;
                pc = 0x5D2E34;
                continue;
            }
            0x5D2E34 => {
                ecx = (self.m.r8(edx) as u32);
                edi = ecx.wrapping_sub(0x41);
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = 0;
                fl_a = edi; fl_b = 0x19;
                if fl_a > fl_b { pc = 0x5D2E43; continue; }
                pc = 0x5D2E40;
                continue;
            }
            0x5D2E40 => {
                let addo = 0x20;
                ecx = ecx.wrapping_add(0x20);
                fl_a = ecx; fl_b = addo;
                pc = 0x5D2E43;
                continue;
            }
            0x5D2E43 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5D2E4B; continue; }
                pc = 0x5D2E47;
                continue;
            }
            0x5D2E47 => {
                fl_a = eax; fl_b = ecx;
                if fl_a == fl_b { pc = 0x5D2E25; continue; }
                pc = 0x5D2E4B;
                continue;
            }
            0x5D2E4B => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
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

    /// WA 0x5d2e50 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d2e50(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D2E50, 0);
        let mut pc = 0x5D2E50u32;
        loop {
            match pc {
            0x5D2E50 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                fl_a = esp; fl_b = 0x10;
                esp = esp.wrapping_sub(0x10);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp.wrapping_sub(0x10);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D2E62);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1803(&mut r) { self.gen_bt.push(0x5D2E62); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D2E50, 0x5D2E62);
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ebp.wrapping_add(8)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x5D2E97; continue; }
                pc = 0x5D2E69;
                continue;
            }
            0x5D2E69 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D2E6E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5D2E6E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D2E50, 0x5D2E6E);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(eax, (0x16));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D2E7E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1150(&mut r) { self.gen_bt.push(0x5D2E7E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D2E50, 0x5D2E7E);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                fl_a = (((self.m.r8(ebp.wrapping_sub(4)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x5D2E8D; continue; }
                pc = 0x5D2E86;
                continue;
            }
            0x5D2E86 => {
                eax = self.m.r32(ebp.wrapping_sub(8));
                { let v = (self.m.r32(eax.wrapping_add(0x70)) & 0xFFFFFFFD); self.m.w32(eax.wrapping_add(0x70), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x70)); fl_b = 0;
                pc = 0x5D2E8D;
                continue;
            }
            0x5D2E8D => {
                eax = 0x7FFFFFFF;
                pc = 0x5D2F20;
                continue;
            }
            0x5D2E97 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(ebp.wrapping_add(0xC));
                fl_a = edi; fl_b = ebx;
                if fl_a != fl_b { pc = 0x5D2ECA; continue; }
                pc = 0x5D2E9F;
                continue;
            }
            0x5D2E9F => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D2EA4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5D2EA4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D2E50, 0x5D2EA4);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(eax, (0x16));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D2EB4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1150(&mut r) { self.gen_bt.push(0x5D2EB4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D2E50, 0x5D2EB4);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                fl_a = (((self.m.r8(ebp.wrapping_sub(4)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x5D2EC3; continue; }
                pc = 0x5D2EBC;
                continue;
            }
            0x5D2EBC => {
                eax = self.m.r32(ebp.wrapping_sub(8));
                { let v = (self.m.r32(eax.wrapping_add(0x70)) & 0xFFFFFFFD); self.m.w32(eax.wrapping_add(0x70), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x70)); fl_b = 0;
                pc = 0x5D2EC3;
                continue;
            }
            0x5D2EC3 => {
                eax = 0x7FFFFFFF;
                pc = 0x5D2F1F;
                continue;
            }
            0x5D2ECA => {
                eax = self.m.r32(ebp.wrapping_sub(0x10));
                fl_a = self.m.r32(eax.wrapping_add(0x14)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x5D2EDF; continue; }
                pc = 0x5D2ED2;
                continue;
            }
            0x5D2ED2 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D2EDB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d2e1b(&mut r) { self.gen_bt.push(0x5D2EDB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D2E50, 0x5D2EDB);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5D2F13;
                continue;
            }
            0x5D2EDF => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5D2EE0;
                continue;
            }
            0x5D2EE0 => {
                eax = self.m.r32(ebp.wrapping_add(8));
                eax = (self.m.r8(eax) as u32);
                ecx = ebp.wrapping_sub(0x10);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D2EF0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d8129(&mut r) { self.gen_bt.push(0x5D2EF0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D2E50, 0x5D2EF0);
                { let v = (self.m.r32(ebp.wrapping_add(8)).wrapping_add(1)); self.m.w32(ebp.wrapping_add(8), v); }
                fl_a = self.m.r32(ebp.wrapping_add(8)); fl_b = 0;
                esi = eax;
                eax = (self.m.r8(edi) as u32);
                ecx = ebp.wrapping_sub(0x10);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D2F02);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d8129(&mut r) { self.gen_bt.push(0x5D2F02); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D2E50, 0x5D2F02);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = 0;
                fl_a = esi; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5D2F0E; continue; }
                pc = 0x5D2F0A;
                continue;
            }
            0x5D2F0A => {
                fl_a = esi; fl_b = eax;
                if fl_a == fl_b { pc = 0x5D2EE0; continue; }
                pc = 0x5D2F0E;
                continue;
            }
            0x5D2F0E => {
                fl_a = esi; fl_b = eax;
                esi = esi.wrapping_sub(eax);
                eax = esi;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5D2F13;
                continue;
            }
            0x5D2F13 => {
                fl_a = (((self.m.r8(ebp.wrapping_sub(4)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x5D2F1F; continue; }
                pc = 0x5D2F18;
                continue;
            }
            0x5D2F18 => {
                ecx = self.m.r32(ebp.wrapping_sub(8));
                { let v = (self.m.r32(ecx.wrapping_add(0x70)) & 0xFFFFFFFD); self.m.w32(ecx.wrapping_add(0x70), v); }
                fl_a = self.m.r32(ecx.wrapping_add(0x70)); fl_b = 0;
                pc = 0x5D2F1F;
                continue;
            }
            0x5D2F1F => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5D2F20;
                continue;
            }
            0x5D2F20 => {
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp; ebp = self.m.r32(esp); esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5d2f23 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d2f23(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D2F23, 0);
        let mut pc = 0x5D2F23u32;
        loop {
            match pc {
            0x5D2E1B => {
                edx = self.m.r32(esp.wrapping_add(8));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(8));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5D2E25;
                continue;
            }
            0x5D2E25 => {
                eax = (self.m.r8(esi) as u32);
                ecx = eax.wrapping_sub(0x41);
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = 0;
                fl_a = ecx; fl_b = 0x19;
                if fl_a > fl_b { pc = 0x5D2E34; continue; }
                pc = 0x5D2E31;
                continue;
            }
            0x5D2E31 => {
                let addo = 0x20;
                eax = eax.wrapping_add(0x20);
                fl_a = eax; fl_b = addo;
                pc = 0x5D2E34;
                continue;
            }
            0x5D2E34 => {
                ecx = (self.m.r8(edx) as u32);
                edi = ecx.wrapping_sub(0x41);
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = 0;
                fl_a = edi; fl_b = 0x19;
                if fl_a > fl_b { pc = 0x5D2E43; continue; }
                pc = 0x5D2E40;
                continue;
            }
            0x5D2E40 => {
                let addo = 0x20;
                ecx = ecx.wrapping_add(0x20);
                fl_a = ecx; fl_b = addo;
                pc = 0x5D2E43;
                continue;
            }
            0x5D2E43 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5D2E4B; continue; }
                pc = 0x5D2E47;
                continue;
            }
            0x5D2E47 => {
                fl_a = eax; fl_b = ecx;
                if fl_a == fl_b { pc = 0x5D2E25; continue; }
                pc = 0x5D2E4B;
                continue;
            }
            0x5D2E4B => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5D2F23 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(0x6B24E8); fl_b = esi;
                if fl_a != fl_b { pc = 0x5D2F61; continue; }
                pc = 0x5D2F31;
                continue;
            }
            0x5D2F31 => {
                fl_a = self.m.r32(ebp.wrapping_add(8)); fl_b = esi;
                if fl_a != fl_b { pc = 0x5D2F55; continue; }
                pc = 0x5D2F36;
                continue;
            }
            0x5D2F36 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D2F3B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5D2F3B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D2F23, 0x5D2F3B);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(eax, (0x16));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D2F4B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1150(&mut r) { self.gen_bt.push(0x5D2F4B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D2F23, 0x5D2F4B);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                eax = 0x7FFFFFFF;
                pc = 0x5D2F70;
                continue;
            }
            0x5D2F55 => {
                fl_a = self.m.r32(ebp.wrapping_add(0xC)); fl_b = esi;
                if fl_a == fl_b { pc = 0x5D2F36; continue; }
                pc = 0x5D2F5A;
                continue;
            }
            0x5D2F5A => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5D2E1B;
                continue;
            }
            0x5D2F61 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D2F6D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d2e50(&mut r) { self.gen_bt.push(0x5D2F6D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D2F23, 0x5D2F6D);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x5D2F70;
                continue;
            }
            0x5D2F70 => {
                esi = self.m.r32(esp);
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

    /// WA 0x5d31ad (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d31ad(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D31AD, 0);
        let mut pc = 0x5D31ADu32;
        loop {
            match pc {
            0x5D31AD => {
                { let v = 0xC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x681350; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D31B9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d99ac(&mut r) { self.gen_bt.push(0x5D31B9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D31AD, 0x5D31B9);
                ebx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(ebp.wrapping_sub(0x1C), (ebx));
                eax = 0;
                fl_a = 0; fl_b = 0;
                edi = self.m.r32(ebp.wrapping_add(8));
                fl_a = edi; fl_b = ebx;
                eax = (eax & !0xFF) | (((fl_a != fl_b) as u32) & 0xFF);
                fl_a = eax; fl_b = ebx;
                if fl_a != fl_b { pc = 0x5D31E8; continue; }
                pc = 0x5D31CC;
                continue;
            }
            0x5D31CC => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D31D1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5D31D1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D31AD, 0x5D31D1);
                self.m.w32(eax, (0x16));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D31E1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1150(&mut r) { self.gen_bt.push(0x5D31E1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D31AD, 0x5D31E1);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                pc = 0x5D31E4;
                continue;
            }
            0x5D31E4 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5D3261;
                continue;
            }
            0x5D31E8 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                esi = self.m.r32(ebp.wrapping_add(0xC));
                fl_a = esi; fl_b = ebx;
                eax = (eax & !0xFF) | (((fl_a != fl_b) as u32) & 0xFF);
                fl_a = eax; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5D31CC; continue; }
                pc = 0x5D31F6;
                continue;
            }
            0x5D31F6 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((self.m.r8(esi) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | (((fl_a != fl_b) as u32) & 0xFF);
                fl_a = eax; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5D31CC; continue; }
                pc = 0x5D3201;
                continue;
            }
            0x5D3201 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D3206);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e355a(&mut r) { self.gen_bt.push(0x5D3206); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D31AD, 0x5D3206);
                self.m.w32(ebp.wrapping_add(8), (eax));
                fl_a = eax; fl_b = ebx;
                if fl_a != fl_b { pc = 0x5D321A; continue; }
                pc = 0x5D320D;
                continue;
            }
            0x5D320D => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D3212);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5D3212); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D31AD, 0x5D3212);
                self.m.w32(eax, (0x18));
                pc = 0x5D31E4;
                continue;
            }
            0x5D321A => {
                self.m.w32(ebp.wrapping_sub(4), (ebx));
                fl_a = (((self.m.r8(edi) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a != fl_b { pc = 0x5D3241; continue; }
                pc = 0x5D3221;
                continue;
            }
            0x5D3221 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D3226);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5D3226); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D31AD, 0x5D3226);
                self.m.w32(eax, (0x16));
                { let v = 0xFFFFFFFE; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(0x10);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x696330; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D323C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e368c(&mut r) { self.gen_bt.push(0x5D323C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D31AD, 0x5D323C);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x5D31E4;
                continue;
            }
            0x5D3241 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D324C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e32ba(&mut r) { self.gen_bt.push(0x5D324C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D31AD, 0x5D324C);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                self.m.w32(ebp.wrapping_sub(0x1C), (eax));
                self.m.w32(ebp.wrapping_sub(4), (0xFFFFFFFE));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D325E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d3267(&mut r) { self.gen_bt.push(0x5D325E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D31AD, 0x5D325E);
                eax = self.m.r32(ebp.wrapping_sub(0x1C));
                pc = 0x5D3261;
                continue;
            }
            0x5D3261 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D3266);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d99f1(&mut r) { self.gen_bt.push(0x5D3266); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D31AD, 0x5D3266);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5d3267 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d3267(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D3267, 0);
        let mut pc = 0x5D3267u32;
        loop {
            match pc {
            0x5D3267 => {
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D326F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d4f81(&mut r) { self.gen_bt.push(0x5D326F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D3267, 0x5D326F);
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

    /// WA 0x5d3284 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d3284(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D3284, 0);
        let mut pc = 0x5D3284u32;
        loop {
            match pc {
            0x5D3284 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                fl_a = esp; fl_b = 0x10;
                esp = esp.wrapping_sub(0x10);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ebp.wrapping_add(8));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi; fl_b = edi;
                self.m.w32(ebp.wrapping_sub(4), (edi));
                if fl_a != fl_b { pc = 0x5D32B6; continue; }
                pc = 0x5D3298;
                continue;
            }
            0x5D3298 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D329D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5D329D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D3284, 0x5D329D);
                { let v = 0x16; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(eax, (esi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D32AC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1150(&mut r) { self.gen_bt.push(0x5D32AC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D3284, 0x5D32AC);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                pc = 0x5D32AF;
                continue;
            }
            0x5D32AF => {
                eax = esi;
                pc = 0x5D34BC;
                continue;
            }
            0x5D32B6 => {
                { let v = 0x24; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D32C3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x5D32C3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D3284, 0x5D32C3);
                eax = self.m.r32(ebp.wrapping_add(0xC));
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = eax; fl_b = edi;
                if fl_a == fl_b { pc = 0x5D3298; continue; }
                pc = 0x5D32CD;
                continue;
            }
            0x5D32CD => {
                ecx = self.m.r32(eax);
                eax = self.m.r32(eax.wrapping_add(4));
                fl_a = eax; fl_b = edi;
                self.m.w32(ebp.wrapping_sub(0x10), (ecx));
                self.m.w32(ebp.wrapping_sub(0xC), (eax));
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5D32EE; continue; }
                pc = 0x5D32DC;
                continue;
            }
            0x5D32DC => {
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5D32E2; continue; }
                pc = 0x5D32DE;
                continue;
            }
            0x5D32DE => {
                fl_a = ecx; fl_b = edi;
                if fl_a >= fl_b { pc = 0x5D32EE; continue; }
                pc = 0x5D32E2;
                continue;
            }
            0x5D32E2 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D32E7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5D32E7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D3284, 0x5D32E7);
                { let v = 0x16; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(eax, (esi));
                pc = 0x5D32AF;
                continue;
            }
            0x5D32EE => {
                fl_a = eax; fl_b = 7;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5D32FD; continue; }
                pc = 0x5D32F3;
                continue;
            }
            0x5D32F3 => {
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5D3298; continue; }
                pc = 0x5D32F5;
                continue;
            }
            0x5D32F5 => {
                fl_a = ecx; fl_b = 0x93406FFF;
                if fl_a > fl_b { pc = 0x5D3298; continue; }
                pc = 0x5D32FD;
                continue;
            }
            0x5D32FD => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x1E13380; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D330B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db650(&mut r) { self.gen_bt.push(0x5D330B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D3284, 0x5D330B);
                ecx = eax;
                let addo = 0x46;
                ecx = ecx.wrapping_add(0x46);
                fl_a = ecx; fl_b = addo;
                eax = ecx.wrapping_add(0x12B);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ebx = 0x190;
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ebx as i32 as i64; if d == 0 { return Err(Gap::Insn(0x5D331C)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                edi = ecx.wrapping_sub(1);
                { let v = 0x64; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_sub(8), (edi));
                self.m.w32(ebp.wrapping_add(8), (ecx));
                ebx = eax;
                eax = edi;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = edi as i32 as i64; if d == 0 { return Err(Gap::Insn(0x5D332F)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xFFFFFE93; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = ebx; fl_b = eax;
                ebx = ebx.wrapping_sub(eax);
                eax = self.m.r32(ebp.wrapping_sub(8));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 3;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_c = (((eax as i32) >> (2 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (2 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                eax = ebx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x11);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edi = eax;
                eax = ecx.wrapping_sub(0x46);
                ebx = edx;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D335A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db610(&mut r) { self.gen_bt.push(0x5D335A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D3284, 0x5D335A);
                fl_a = eax; fl_b = edi;
                eax = eax.wrapping_sub(edi);
                { let c = (fl_a < fl_b) as u32; let a = edx; let b = ebx; fl_a = a; fl_b = b; fl_c = c; }
                edx = fl_a.wrapping_sub(fl_b).wrapping_sub(fl_c);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = 0x15180;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D336D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db610(&mut r) { self.gen_bt.push(0x5D336D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D3284, 0x5D336D);
                edi = self.m.r32(ebp.wrapping_sub(0x10));
                let addo = eax;
                edi = edi.wrapping_add(eax);
                fl_a = edi; fl_b = addo;
                { let v = (self.m.r32(ebp.wrapping_sub(0xC)).wrapping_add(edx).wrapping_add((fl_a < fl_b) as u32)); self.m.w32(ebp.wrapping_sub(0xC), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0xC)); fl_b = 0;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5D33C8; continue; }
                pc = 0x5D337B;
                continue;
            }
            0x5D337B => {
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5D3381; continue; }
                pc = 0x5D337D;
                continue;
            }
            0x5D337D => {
                fl_a = edi & edi; fl_b = 0;
                if true { pc = 0x5D33C8; continue; }
                pc = 0x5D3381;
                continue;
            }
            0x5D3381 => {
                eax = self.m.r32(ebp.wrapping_sub(8));
                let addo = 0x1E13380;
                edi = edi.wrapping_add(0x1E13380);
                fl_a = edi; fl_b = addo;
                { let v = (self.m.r32(ebp.wrapping_sub(0xC)).wrapping_add(0).wrapping_add((fl_a < fl_b) as u32)); self.m.w32(ebp.wrapping_sub(0xC), v); }
                ecx = eax;
                ecx = ecx & 0x80000003;
                fl_a = ecx; fl_b = 0;
                self.m.w32(ebp.wrapping_add(8), (eax));
                if (fl_a as i32) >= 0 { pc = 0x5D33A0; continue; }
                pc = 0x5D339B;
                continue;
            }
            0x5D339B => {
                ecx = ecx.wrapping_sub(1);
                fl_a = ecx; fl_b = 0;
                ecx = ecx | 0xFFFFFFFC;
                fl_a = ecx; fl_b = 0;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = 0;
                pc = 0x5D33A0;
                continue;
            }
            0x5D33A0 => {
                if (fl_a.wrapping_sub(fl_b) as u32) != 0 { pc = 0x5D33AF; continue; }
                pc = 0x5D33A2;
                continue;
            }
            0x5D33A2 => {
                { let v = 0x64; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ecx as i32 as i64; if d == 0 { return Err(Gap::Insn(0x5D33A6)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                fl_a = edx & edx; fl_b = 0;
                if fl_a != 0 { pc = 0x5D33C0; continue; }
                pc = 0x5D33AC;
                continue;
            }
            0x5D33AC => {
                eax = self.m.r32(ebp.wrapping_add(8));
                pc = 0x5D33AF;
                continue;
            }
            0x5D33AF => {
                let addo = 0x76C;
                eax = eax.wrapping_add(0x76C);
                fl_a = eax; fl_b = addo;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ecx = 0x190;
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ecx as i32 as i64; if d == 0 { return Err(Gap::Insn(0x5D33BA)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                fl_a = edx & edx; fl_b = 0;
                if fl_a != 0 { pc = 0x5D3401; continue; }
                pc = 0x5D33C0;
                continue;
            }
            0x5D33C0 => {
                let addo = ebx;
                edi = edi.wrapping_add(ebx);
                fl_a = edi; fl_b = addo;
                { let v = (self.m.r32(ebp.wrapping_sub(0xC)).wrapping_add(0).wrapping_add((fl_a < fl_b) as u32)); self.m.w32(ebp.wrapping_sub(0xC), v); }
                pc = 0x5D33FA;
                continue;
            }
            0x5D33C8 => {
                eax = self.m.r32(ebp.wrapping_add(8));
                ecx = eax;
                ecx = ecx & 0x80000003;
                fl_a = ecx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x5D33DA; continue; }
                pc = 0x5D33D5;
                continue;
            }
            0x5D33D5 => {
                ecx = ecx.wrapping_sub(1);
                fl_a = ecx; fl_b = 0;
                ecx = ecx | 0xFFFFFFFC;
                fl_a = ecx; fl_b = 0;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = 0;
                pc = 0x5D33DA;
                continue;
            }
            0x5D33DA => {
                if (fl_a.wrapping_sub(fl_b) as u32) != 0 { pc = 0x5D33E6; continue; }
                pc = 0x5D33DC;
                continue;
            }
            0x5D33DC => {
                { let v = 0x64; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ecx as i32 as i64; if d == 0 { return Err(Gap::Insn(0x5D33E0)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                fl_a = edx & edx; fl_b = 0;
                if fl_a != 0 { pc = 0x5D33FA; continue; }
                pc = 0x5D33E6;
                continue;
            }
            0x5D33E6 => {
                eax = self.m.r32(ebp.wrapping_add(8));
                let addo = 0x76C;
                eax = eax.wrapping_add(0x76C);
                fl_a = eax; fl_b = addo;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ecx = 0x190;
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ecx as i32 as i64; if d == 0 { return Err(Gap::Insn(0x5D33F4)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                fl_a = edx & edx; fl_b = 0;
                if fl_a != 0 { pc = 0x5D3401; continue; }
                pc = 0x5D33FA;
                continue;
            }
            0x5D33FA => {
                self.m.w32(ebp.wrapping_sub(4), (1));
                pc = 0x5D3401;
                continue;
            }
            0x5D3401 => {
                eax = self.m.r32(ebp.wrapping_add(8));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_sub(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x14), (eax));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D3413);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db650(&mut r) { self.gen_bt.push(0x5D3413); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D3284, 0x5D3413);
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x1C), (eax));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let v = 0xFFFEAE80; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D3425);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db610(&mut r) { self.gen_bt.push(0x5D3425); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D3284, 0x5D3425);
                let addo = eax;
                edi = edi.wrapping_add(eax);
                fl_a = edi; fl_b = addo;
                { let v = (self.m.r32(ebp.wrapping_sub(0xC)).wrapping_add(edx).wrapping_add((fl_a < fl_b) as u32)); self.m.w32(ebp.wrapping_sub(0xC), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                edx = 0x696CC0;
                if fl_a != fl_b { pc = 0x5D343A; continue; }
                pc = 0x5D3435;
                continue;
            }
            0x5D3435 => {
                edx = 0x696CF4;
                pc = 0x5D343A;
                continue;
            }
            0x5D343A => {
                eax = self.m.r32(esi.wrapping_add(0x1C));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = 0;
                fl_a = self.m.r32(edx.wrapping_add(4)); fl_b = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5D3452; continue; }
                pc = 0x5D3445;
                continue;
            }
            0x5D3445 => {
                ebx = eax;
                pc = 0x5D3447;
                continue;
            }
            0x5D3447 => {
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = 0;
                fl_a = self.m.r32(edx.wrapping_add(ecx.wrapping_mul(4))); fl_b = ebx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5D3447; continue; }
                pc = 0x5D344D;
                continue;
            }
            0x5D344D => {
                ebx = 0x15180;
                pc = 0x5D3452;
                continue;
            }
            0x5D3452 => {
                ecx = ecx.wrapping_sub(1);
                fl_a = ecx; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x10), (ecx));
                fl_a = eax; fl_b = self.m.r32(edx.wrapping_add(ecx.wrapping_mul(4)));
                eax = eax.wrapping_sub(self.m.r32(edx.wrapping_add(ecx.wrapping_mul(4))));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0xC), (eax));
                eax = self.m.r32(ebp.wrapping_add(0xC));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(eax.wrapping_add(4)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(eax); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D346C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db650(&mut r) { self.gen_bt.push(0x5D346C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D3284, 0x5D346C);
                { let v = 7; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ecx as i32 as i64; if d == 0 { return Err(Gap::Insn(0x5D3473)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                ebx = 0;
                fl_a = 0; fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xE10; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_sub(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x18), (edx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D3489);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db650(&mut r) { self.gen_bt.push(0x5D3489); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D3284, 0x5D3489);
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(8), (eax));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let v = 0xFFFFF1F0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D349B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db610(&mut r) { self.gen_bt.push(0x5D349B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D3284, 0x5D349B);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = eax;
                edi = edi.wrapping_add(eax);
                fl_a = edi; fl_b = addo;
                { let v = (self.m.r32(ebp.wrapping_sub(0xC)).wrapping_add(edx).wrapping_add((fl_a < fl_b) as u32)); self.m.w32(ebp.wrapping_sub(0xC), v); }
                { let v = 0x3C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_sub(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D34AC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db650(&mut r) { self.gen_bt.push(0x5D34AC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D3284, 0x5D34AC);
                self.m.w32(esi.wrapping_add(4), (eax));
                eax = eax.wrapping_mul(0x3C);
                fl_a = edi; fl_b = eax;
                edi = edi.wrapping_sub(eax);
                self.m.w32(esi.wrapping_add(0x20), (ebx));
                self.m.w32(esi, (edi));
                eax = 0;
                fl_a = 0; fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5D34BC;
                continue;
            }
            0x5D34BC => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp; ebp = self.m.r32(esp); esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5d34c0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d34c0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D34C0, 0);
        let mut pc = 0x5D34C0u32;
        loop {
            match pc {
            0x5D34C0 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D34C6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d7e3c(&mut r) { self.gen_bt.push(0x5D34C6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D34C0, 0x5D34C6);
                esi = eax;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D34CE; continue; }
                pc = 0x5D34CC;
                continue;
            }
            0x5D34CC => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5D34CE => {
                { let v = self.m.r32(esp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D34D8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d3284(&mut r) { self.gen_bt.push(0x5D34D8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D34C0, 0x5D34D8);
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                eax = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = !eax;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = eax & esi;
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

    /// WA 0x5d0d2b: the hand-written shim `sh_free`, below the caller's stack (it may enter
    /// transliterated code again)
    pub(in crate::wa) fn f_5d0d2b(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let sp_save = self.gen_sp;
        self.gen_sp = r.esp;
        let res = self.sh_free(r);
        self.gen_sp = sp_save;
        res
    }

    /// WA 0x5d0f65: the hand-written shim `sh_malloc`, below the caller's stack (it may enter
    /// transliterated code again)
    pub(in crate::wa) fn f_5d0f65(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let sp_save = self.gen_sp;
        self.gen_sp = r.esp;
        let res = self.sh_malloc(r);
        self.gen_sp = sp_save;
        res
    }

    /// WA 0x5d125a: the hand-written shim `sh_sprintf`, below the caller's stack (it may enter
    /// transliterated code again)
    pub(in crate::wa) fn f_5d125a(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let sp_save = self.gen_sp;
        self.gen_sp = r.esp;
        let res = self.sh_sprintf(r);
        self.gen_sp = sp_save;
        res
    }

    /// WA 0x5d29f4: the hand-written shim `sh_sscanf_s`, below the caller's stack (it may enter
    /// transliterated code again)
    pub(in crate::wa) fn f_5d29f4(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let sp_save = self.gen_sp;
        self.gen_sp = r.esp;
        let res = self.sh_sscanf_s(r);
        self.gen_sp = sp_save;
        res
    }

    /// WA 0x5d3271: the hand-written shim `sh_fopen`, below the caller's stack (it may enter
    /// transliterated code again)
    pub(in crate::wa) fn f_5d3271(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let sp_save = self.gen_sp;
        self.gen_sp = r.esp;
        let res = self.sh_fopen(r);
        self.gen_sp = sp_save;
        res
    }

    /// WA 0x5d34f0: the hand-written shim `sh_strncpy`, below the caller's stack (it may enter
    /// transliterated code again)
    pub(in crate::wa) fn f_5d34f0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let sp_save = self.gen_sp;
        self.gen_sp = r.esp;
        let res = self.sh_strncpy(r);
        self.gen_sp = sp_save;
        res
    }

    /// WA 0x5d3792: the hand-written shim `sh_fflush`, below the caller's stack (it may enter
    /// transliterated code again)
    pub(in crate::wa) fn f_5d3792(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let sp_save = self.gen_sp;
        self.gen_sp = r.esp;
        let res = self.sh_fflush(r);
        self.gen_sp = sp_save;
        res
    }

    /// WA 0x5d38a4: the hand-written shim `sh_fseek`, below the caller's stack (it may enter
    /// transliterated code again)
    pub(in crate::wa) fn f_5d38a4(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let sp_save = self.gen_sp;
        self.gen_sp = r.esp;
        let res = self.sh_fseek(r);
        self.gen_sp = sp_save;
        res
    }

    /// WA 0x5d399b: the hand-written shim `sh_fclose`, below the caller's stack (it may enter
    /// transliterated code again)
    pub(in crate::wa) fn f_5d399b(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let sp_save = self.gen_sp;
        self.gen_sp = r.esp;
        let res = self.sh_fclose(r);
        self.gen_sp = sp_save;
        res
    }

    /// WA 0x5d3b76: the hand-written shim `sh_fwrite`, below the caller's stack (it may enter
    /// transliterated code again)
    pub(in crate::wa) fn f_5d3b76(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let sp_save = self.gen_sp;
        self.gen_sp = r.esp;
        let res = self.sh_fwrite(r);
        self.gen_sp = sp_save;
        res
    }

    /// WA 0x5d3c00: the hand-written shim `sh_ceil`, below the caller's stack (it may enter
    /// transliterated code again)
    pub(in crate::wa) fn f_5d3c00(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let sp_save = self.gen_sp;
        self.gen_sp = r.esp;
        let res = self.sh_ceil(r);
        self.gen_sp = sp_save;
        res
    }

    /// WA 0x5d3eb5: the hand-written shim `sh_ftell`, below the caller's stack (it may enter
    /// transliterated code again)
    pub(in crate::wa) fn f_5d3eb5(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let sp_save = self.gen_sp;
        self.gen_sp = r.esp;
        let res = self.sh_ftell(r);
        self.gen_sp = sp_save;
        res
    }

    /// WA 0x5d3f30: the hand-written shim `sh_memmove`, below the caller's stack (it may enter
    /// transliterated code again)
    pub(in crate::wa) fn f_5d3f30(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let sp_save = self.gen_sp;
        self.gen_sp = r.esp;
        let res = self.sh_memmove(r);
        self.gen_sp = sp_save;
        res
    }

}
