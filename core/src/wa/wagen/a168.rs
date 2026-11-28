//! Part of wagen.rs (generated: do not edit).

use crate::wa::call::Regs;
use crate::wa::{Gap, Wa};

impl Wa {
    /// WA 0x5a0e20 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5a0e20(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5A0E20, 0);
        let mut pc = 0x5A0E20u32;
        loop {
            match pc {
            0x5A0E20 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                fl_a = ecx; fl_b = edx;
                self.m.w32(esi, (ecx));
                self.m.w32(esi.wrapping_add(0xC), (edx));
                if fl_a == fl_b { pc = 0x5A0E4C; continue; }
                pc = 0x5A0E2E;
                continue;
            }
            0x5A0E2E => {
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(4));
                edx = esi.wrapping_add(8);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esi.wrapping_add(4);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0xC);
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A0E41);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5A0E41); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A0E20, 0x5A0E41);
                ecx = self.m.r32(eax);
                self.m.w32(esi.wrapping_add(0xC), (ecx));
                eax = esi;
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5A0E4C => {
                ecx = self.m.r32(0x8ACE8C);
                eax = ecx;
                eax = eax & 0xF;
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_add(eax.wrapping_mul(2));
                eax = eax.wrapping_mul(4).wrapping_add(0x8ACE98);
                self.m.w32(eax, (0x82A));
                self.m.w32(eax.wrapping_add(4), (edx));
                self.m.w32(eax.wrapping_add(8), (edx));
                self.m.w32(esp, (eax));
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                eax = esp;
                self.m.w32(0x8ACE8C, (ecx));
                ecx = self.m.r32(eax);
                self.m.w32(esi.wrapping_add(0xC), (ecx));
                eax = esi;
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5a0e90 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5a0e90(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5A0E90, 0);
        let mut pc = 0x5A0E90u32;
        loop {
            match pc {
            0x5A0E90 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ecx.wrapping_add(4));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5A0EA8; continue; }
                pc = 0x5A0E98;
                continue;
            }
            0x5A0E98 => {
                ecx = self.m.r32(ecx);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ecx);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(8));
                edx = esp.wrapping_add(8);
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A0EA7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5A0EA7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A0E90, 0x5A0EA7);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5A0EA8;
                continue;
            }
            0x5A0EA8 => {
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

    /// WA 0x5a0eb0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5a0eb0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5A0EB0, 0);
        let mut pc = 0x5A0EB0u32;
        loop {
            match pc {
            0x5A0EB0 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                fl_a = ecx; fl_b = edx;
                self.m.w32(esi, (ecx));
                self.m.w32(esi.wrapping_add(0xC), (edx));
                if fl_a == fl_b { pc = 0x5A0EDC; continue; }
                pc = 0x5A0EBE;
                continue;
            }
            0x5A0EBE => {
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0xC));
                edx = esi.wrapping_add(8);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esi.wrapping_add(4);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0xC);
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A0ED1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5A0ED1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A0EB0, 0x5A0ED1);
                ecx = self.m.r32(eax);
                self.m.w32(esi.wrapping_add(0xC), (ecx));
                eax = esi;
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5A0EDC => {
                ecx = self.m.r32(0x8ACE8C);
                eax = ecx;
                eax = eax & 0xF;
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_add(eax.wrapping_mul(2));
                eax = eax.wrapping_mul(4).wrapping_add(0x8ACE98);
                self.m.w32(eax, (0x82A));
                self.m.w32(eax.wrapping_add(4), (edx));
                self.m.w32(eax.wrapping_add(8), (edx));
                self.m.w32(esp, (eax));
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                eax = esp;
                self.m.w32(0x8ACE8C, (ecx));
                ecx = self.m.r32(eax);
                self.m.w32(esi.wrapping_add(0xC), (ecx));
                eax = esi;
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5a0f20 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5a0f20(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5A0F20, 0);
        let mut pc = 0x5A0F20u32;
        loop {
            match pc {
            0x5A0F20 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ecx.wrapping_add(4));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5A0F38; continue; }
                pc = 0x5A0F28;
                continue;
            }
            0x5A0F28 => {
                ecx = self.m.r32(ecx);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ecx);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x10));
                edx = esp.wrapping_add(8);
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A0F37);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5A0F37); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A0F20, 0x5A0F37);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5A0F38;
                continue;
            }
            0x5A0F38 => {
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

    /// WA 0x5a10e0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5a10e0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5A10E0, 0);
        let mut pc = 0x5A10E0u32;
        loop {
            match pc {
            0x5A10E0 => {
                edx = self.m.r32(esp.wrapping_add(4));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = edx; fl_b = ecx;
                edx = edx.wrapping_sub(ecx);
                esi = 0x100;
                pc = 0x5A10F0;
                continue;
            }
            0x5A10F0 => {
                edi = self.m.r32(edx.wrapping_add(ecx.wrapping_mul(1)));
                self.m.w32(ecx, (edi));
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                fl_a = esi; fl_b = 1;
                esi = esi.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x5A10F0; continue; }
                pc = 0x5A10FD;
                continue;
            }
            0x5A10FD => {
                ecx = self.m.r32(0x8AC8C4);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(eax, (ecx));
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

    /// WA 0x5a1110 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5a1110(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5A1110, 0);
        let mut pc = 0x5A1110u32;
        loop {
            match pc {
            0x5A1110 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(8));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = 0x400;
                eax = edi;
                ecx = 0x8AC8C8;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5A1123;
                continue;
            }
            0x5A1123 => {
                esi = self.m.r32(ecx);
                fl_a = esi; fl_b = self.m.r32(eax);
                if fl_a != fl_b { pc = 0x5A113B; continue; }
                pc = 0x5A1129;
                continue;
            }
            0x5A1129 => {
                fl_a = edx; fl_b = 4;
                edx = edx.wrapping_sub(4);
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                fl_a = edx; fl_b = 4;
                if fl_a >= fl_b { pc = 0x5A1123; continue; }
                pc = 0x5A1137;
                continue;
            }
            0x5A1137 => {
                fl_a = edx & edx; fl_b = 0;
                if fl_a == 0 { pc = 0x5A1198; continue; }
                pc = 0x5A113B;
                continue;
            }
            0x5A113B => {
                esi = (self.m.r8(ecx) as u32);
                ebp = (self.m.r8(eax) as u32);
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                if fl_a != fl_b { pc = 0x5A118A; continue; }
                pc = 0x5A1145;
                continue;
            }
            0x5A1145 => {
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = edx & edx; fl_b = 0;
                if fl_a == 0 { pc = 0x5A1198; continue; }
                pc = 0x5A1152;
                continue;
            }
            0x5A1152 => {
                esi = (self.m.r8(ecx) as u32);
                ebp = (self.m.r8(eax) as u32);
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                if fl_a != fl_b { pc = 0x5A118A; continue; }
                pc = 0x5A115C;
                continue;
            }
            0x5A115C => {
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = edx & edx; fl_b = 0;
                if fl_a == 0 { pc = 0x5A1198; continue; }
                pc = 0x5A1169;
                continue;
            }
            0x5A1169 => {
                esi = (self.m.r8(ecx) as u32);
                ebp = (self.m.r8(eax) as u32);
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                if fl_a != fl_b { pc = 0x5A118A; continue; }
                pc = 0x5A1173;
                continue;
            }
            0x5A1173 => {
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = edx & edx; fl_b = 0;
                if fl_a == 0 { pc = 0x5A1198; continue; }
                pc = 0x5A1180;
                continue;
            }
            0x5A1180 => {
                esi = (self.m.r8(ecx) as u32);
                eax = (self.m.r8(eax) as u32);
                fl_a = esi; fl_b = eax;
                esi = esi.wrapping_sub(eax);
                if fl_a == fl_b { pc = 0x5A1198; continue; }
                pc = 0x5A118A;
                continue;
            }
            0x5A118A => {
                fl_a = esi & esi; fl_b = 0;
                eax = 1;
                if (fl_a as i32) > 0 { pc = 0x5A119A; continue; }
                pc = 0x5A1193;
                continue;
            }
            0x5A1193 => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x5A119A;
                continue;
            }
            0x5A1198 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5A119A;
                continue;
            }
            0x5A119A => {
                fl_a = eax & eax; fl_b = 0;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a == 0 { pc = 0x5A11BA; continue; }
                pc = 0x5A11A0;
                continue;
            }
            0x5A11A0 => {
                let addo = 1;
                { let v = (self.m.r32(0x8ACCD0).wrapping_add(1)); self.m.w32(0x8ACCD0, v); }
                fl_a = self.m.r32(0x8ACCD0); fl_b = addo;
                { let v = 0x400; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x8AC8C8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A11B7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x5A11B7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A1110, 0x5A11B7);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x5A11BA;
                continue;
            }
            0x5A11BA => {
                ecx = self.m.r32(0x8AC8C4);
                let addo = 1;
                { let v = (self.m.r32(0x8ACCCC).wrapping_add(1)); self.m.w32(0x8ACCCC, v); }
                fl_a = self.m.r32(0x8ACCCC); fl_b = addo;
                self.m.w32(ebx, (ecx));
                eax = ebx;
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

    /// WA 0x5a11d0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5a11d0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5A11D0, 0);
        let mut pc = 0x5A11D0u32;
        loop {
            match pc {
            0x5A11D0 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x609FE8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esp; fl_b = 0x20;
                esp = esp.wrapping_sub(0x20);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = edx;
                esi = esp.wrapping_add(0x18);
                self.m.w32(esp.wrapping_add(0x10), (edi));
                ebx = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A1202);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a0eb0(&mut r) { self.gen_bt.push(0x5A1202); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A11D0, 0x5A1202);
                eax = self.m.r32(esp.wrapping_add(0x24));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5A1242; continue; }
                pc = 0x5A120A;
                continue;
            }
            0x5A120A => {
                self.m.w32(edi, (eax));
                self.m.w32(esp.wrapping_add(0x34), (0xFFFFFFFF));
                eax = self.m.r32(esp.wrapping_add(0x1C));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5A122C; continue; }
                pc = 0x5A121C;
                continue;
            }
            0x5A121C => {
                ecx = self.m.r32(esp.wrapping_add(0x18));
                esi = self.m.r32(ecx);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x10));
                edx = esp.wrapping_add(0x14);
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A122C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5A122C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A11D0, 0x5A122C);
                pc = 0x5A122C;
                continue;
            }
            0x5A122C => {
                eax = edi;
                ecx = self.m.r32(esp.wrapping_add(0x2C));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x18);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5A1242 => {
                eax = self.m.r32(ebp.wrapping_add(8));
                fl_a = eax & eax; fl_b = 0;
                edi = self.m.r32(ebp.wrapping_add(0x10));
                if (fl_a as i32) >= 0 { pc = 0x5A1253; continue; }
                pc = 0x5A124C;
                continue;
            }
            0x5A124C => {
                let addo = eax;
                edi = edi.wrapping_add(eax);
                fl_a = edi; fl_b = addo;
                eax = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(ebp.wrapping_add(8), (eax));
                pc = 0x5A1253;
                continue;
            }
            0x5A1253 => {
                edx = self.m.r32(ebp.wrapping_add(0xC));
                fl_a = edx & edx; fl_b = 0;
                ecx = self.m.r32(ebp.wrapping_add(0x14));
                if (fl_a as i32) >= 0 { pc = 0x5A1261; continue; }
                pc = 0x5A125D;
                continue;
            }
            0x5A125D => {
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                edx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5A1261;
                continue;
            }
            0x5A1261 => {
                esi = self.m.r32(ebx.wrapping_add(4));
                let addo = edi;
                eax = eax.wrapping_add(edi);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = esi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5A126F; continue; }
                pc = 0x5A126A;
                continue;
            }
            0x5A126A => {
                edi = esi;
                fl_a = edi; fl_b = self.m.r32(ebp.wrapping_add(8));
                edi = edi.wrapping_sub(self.m.r32(ebp.wrapping_add(8)));
                pc = 0x5A126F;
                continue;
            }
            0x5A126F => {
                eax = self.m.r32(ebx.wrapping_add(8));
                ebx = edx.wrapping_add(ecx.wrapping_mul(1));
                fl_a = ebx; fl_b = eax;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5A127D; continue; }
                pc = 0x5A1279;
                continue;
            }
            0x5A1279 => {
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                ecx = eax;
                pc = 0x5A127D;
                continue;
            }
            0x5A127D => {
                fl_a = edi & edi; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x5A12F8; continue; }
                pc = 0x5A1281;
                continue;
            }
            0x5A1281 => {
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x5A12F8; continue; }
                pc = 0x5A1285;
                continue;
            }
            0x5A1285 => {
                fl_a = self.m.r32(ebp.wrapping_add(8)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5A12AF; continue; }
                pc = 0x5A128B;
                continue;
            }
            0x5A128B => {
                fl_a = edi; fl_b = esi;
                if fl_a != fl_b { pc = 0x5A12AF; continue; }
                pc = 0x5A128F;
                continue;
            }
            0x5A128F => {
                eax = self.m.r32(esp.wrapping_add(0x20));
                esi = eax;
                eax = eax.wrapping_mul(edx);
                let addo = self.m.r32(esp.wrapping_add(0x1C));
                eax = eax.wrapping_add(self.m.r32(esp.wrapping_add(0x1C)));
                fl_a = eax; fl_b = addo;
                esi = esi.wrapping_mul(ecx);
                ecx = self.m.r32(ebp.wrapping_add(0x18));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A12AA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x5A12AA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A11D0, 0x5A12AA);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x5A12D7;
                continue;
            }
            0x5A12AF => {
                esi = self.m.r32(esp.wrapping_add(0x20));
                esi = esi.wrapping_mul(edx);
                let addo = self.m.r32(esp.wrapping_add(0x1C));
                esi = esi.wrapping_add(self.m.r32(esp.wrapping_add(0x1C)));
                fl_a = esi; fl_b = addo;
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x5A12D7; continue; }
                pc = 0x5A12BE;
                continue;
            }
            0x5A12BE => {
                ebx = ecx;
                pc = 0x5A12C0;
                continue;
            }
            0x5A12C0 => {
                edx = self.m.r32(ebp.wrapping_add(0x18));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A12CB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x5A12CB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A11D0, 0x5A12CB);
                let addo = self.m.r32(esp.wrapping_add(0x2C));
                esi = esi.wrapping_add(self.m.r32(esp.wrapping_add(0x2C)));
                fl_a = esi; fl_b = addo;
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = ebx; fl_b = 1;
                ebx = ebx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x5A12C0; continue; }
                pc = 0x5A12D7;
                continue;
            }
            0x5A12D7 => {
                eax = self.m.r32(0x8AC8C4);
                esi = self.m.r32(esp.wrapping_add(0x10));
                self.m.w32(esi, (eax));
                self.m.w32(esp.wrapping_add(0x34), (0xFFFFFFFF));
                eax = self.m.r32(esp.wrapping_add(0x1C));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5A1324; continue; }
                pc = 0x5A12F2;
                continue;
            }
            0x5A12F2 => {
                edx = esp.wrapping_add(0x14);
                pc = 0x5A1318;
                continue;
            }
            0x5A12F8 => {
                ecx = self.m.r32(0x8AC8C4);
                esi = self.m.r32(esp.wrapping_add(0x10));
                self.m.w32(esp.wrapping_add(0x34), (0xFFFFFFFF));
                eax = self.m.r32(esp.wrapping_add(0x1C));
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(esi, (ecx));
                if fl_a == 0 { pc = 0x5A1324; continue; }
                pc = 0x5A1314;
                continue;
            }
            0x5A1314 => {
                edx = esp.wrapping_add(0x10);
                pc = 0x5A1318;
                continue;
            }
            0x5A1318 => {
                ecx = self.m.r32(esp.wrapping_add(0x18));
                edi = self.m.r32(ecx);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edi.wrapping_add(0x10));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A1324);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5A1324); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A11D0, 0x5A1324);
                pc = 0x5A1324;
                continue;
            }
            0x5A1324 => {
                ecx = self.m.r32(esp.wrapping_add(0x2C));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = esi;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x18);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5a1340 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5a1340(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5A1340, 0);
        let mut pc = 0x5A1340u32;
        loop {
            match pc {
            0x5A1340 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x609FD0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esp; fl_b = 0x50;
                esp = esp.wrapping_sub(0x50);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = edx;
                esi = esp.wrapping_add(0x38);
                self.m.w32(esp.wrapping_add(0x10), (edi));
                self.m.w32(esp.wrapping_add(0x14), (ecx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A1374);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a0eb0(&mut r) { self.gen_bt.push(0x5A1374); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A1340, 0x5A1374);
                self.m.w32(esp.wrapping_add(0x64), (0));
                eax = self.m.r32(esp.wrapping_add(0x44));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5A13BC; continue; }
                pc = 0x5A1384;
                continue;
            }
            0x5A1384 => {
                self.m.w32(edi, (eax));
                self.m.w32(esp.wrapping_add(0x64), (0xFFFFFFFF));
                eax = self.m.r32(esp.wrapping_add(0x3C));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5A13A6; continue; }
                pc = 0x5A1396;
                continue;
            }
            0x5A1396 => {
                ecx = self.m.r32(esp.wrapping_add(0x38));
                esi = self.m.r32(ecx);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x10));
                edx = esp.wrapping_add(0x38);
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A13A6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5A13A6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A1340, 0x5A13A6);
                pc = 0x5A13A6;
                continue;
            }
            0x5A13A6 => {
                eax = edi;
                ecx = self.m.r32(esp.wrapping_add(0x5C));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x24);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5A13BC => {
                ecx = self.m.r32(ebp.wrapping_add(0x10));
                esi = esp.wrapping_add(0x48);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A13C8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a0e20(&mut r) { self.gen_bt.push(0x5A13C8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A1340, 0x5A13C8);
                self.m.w8(esp.wrapping_add(0x64), (1) as u8);
                eax = self.m.r32(esp.wrapping_add(0x54));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5A142A; continue; }
                pc = 0x5A13D5;
                continue;
            }
            0x5A13D5 => {
                self.m.w32(edi, (eax));
                self.m.w8(esp.wrapping_add(0x64), (0) as u8);
                eax = self.m.r32(esp.wrapping_add(0x4C));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5A13F4; continue; }
                pc = 0x5A13E4;
                continue;
            }
            0x5A13E4 => {
                ecx = self.m.r32(esp.wrapping_add(0x48));
                esi = self.m.r32(ecx);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(8));
                edx = esp.wrapping_add(0x38);
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A13F4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5A13F4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A1340, 0x5A13F4);
                pc = 0x5A13F4;
                continue;
            }
            0x5A13F4 => {
                self.m.w32(esp.wrapping_add(0x64), (0xFFFFFFFF));
                eax = self.m.r32(esp.wrapping_add(0x3C));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5A13A6; continue; }
                pc = 0x5A1404;
                continue;
            }
            0x5A1404 => {
                ecx = self.m.r32(esp.wrapping_add(0x38));
                esi = self.m.r32(ecx);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x10));
                edx = esp.wrapping_add(0x38);
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A1414);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5A1414); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A1340, 0x5A1414);
                eax = edi;
                ecx = self.m.r32(esp.wrapping_add(0x5C));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x24);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5A142A => {
                edx = self.m.r32(ebp.wrapping_add(8));
                fl_a = edx & edx; fl_b = 0;
                ebx = self.m.r32(ebp.wrapping_add(0x1C));
                if (fl_a as i32) >= 0 { pc = 0x5A143E; continue; }
                pc = 0x5A1434;
                continue;
            }
            0x5A1434 => {
                let addo = edx;
                { let v = (self.m.r32(ebp.wrapping_add(0x14)).wrapping_add(edx)); self.m.w32(ebp.wrapping_add(0x14), v); }
                fl_a = self.m.r32(ebp.wrapping_add(0x14)); fl_b = addo;
                let addo = edx;
                ebx = ebx.wrapping_add(edx);
                fl_a = ebx; fl_b = addo;
                self.m.w32(ebp.wrapping_add(0x1C), (ebx));
                edx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5A143E;
                continue;
            }
            0x5A143E => {
                esi = self.m.r32(ebp.wrapping_add(0xC));
                fl_a = esi & esi; fl_b = 0;
                edi = self.m.r32(ebp.wrapping_add(0x18));
                if (fl_a as i32) >= 0 { pc = 0x5A144F; continue; }
                pc = 0x5A1448;
                continue;
            }
            0x5A1448 => {
                let addo = esi;
                { let v = (self.m.r32(ebp.wrapping_add(0x20)).wrapping_add(esi)); self.m.w32(ebp.wrapping_add(0x20), v); }
                fl_a = self.m.r32(ebp.wrapping_add(0x20)); fl_b = addo;
                let addo = esi;
                edi = edi.wrapping_add(esi);
                fl_a = edi; fl_b = addo;
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5A144F;
                continue;
            }
            0x5A144F => {
                ecx = self.m.r32(esp.wrapping_add(0x14));
                eax = self.m.r32(ecx.wrapping_add(4));
                ecx = edx.wrapping_add(ebx.wrapping_mul(1));
                fl_a = ecx; fl_b = eax;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5A1464; continue; }
                pc = 0x5A145D;
                continue;
            }
            0x5A145D => {
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                ebx = eax;
                self.m.w32(ebp.wrapping_add(0x1C), (ebx));
                pc = 0x5A1464;
                continue;
            }
            0x5A1464 => {
                eax = self.m.r32(esp.wrapping_add(0x14));
                ecx = self.m.r32(ebp.wrapping_add(0x20));
                eax = self.m.r32(eax.wrapping_add(8));
                let addo = esi;
                ecx = ecx.wrapping_add(esi);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = eax;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5A1479; continue; }
                pc = 0x5A1474;
                continue;
            }
            0x5A1474 => {
                fl_a = eax; fl_b = esi;
                eax = eax.wrapping_sub(esi);
                self.m.w32(ebp.wrapping_add(0x20), (eax));
                pc = 0x5A1479;
                continue;
            }
            0x5A1479 => {
                eax = self.m.r32(ebp.wrapping_add(0x10));
                ecx = self.m.r32(ebp.wrapping_add(0x14));
                eax = self.m.r32(eax.wrapping_add(4));
                let addo = ebx;
                ecx = ecx.wrapping_add(ebx);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = eax;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5A1490; continue; }
                pc = 0x5A1488;
                continue;
            }
            0x5A1488 => {
                fl_a = eax; fl_b = self.m.r32(ebp.wrapping_add(0x14));
                eax = eax.wrapping_sub(self.m.r32(ebp.wrapping_add(0x14)));
                ebx = eax;
                self.m.w32(ebp.wrapping_add(0x1C), (ebx));
                pc = 0x5A1490;
                continue;
            }
            0x5A1490 => {
                eax = self.m.r32(ebp.wrapping_add(0x10));
                ecx = self.m.r32(ebp.wrapping_add(0x20));
                eax = self.m.r32(eax.wrapping_add(8));
                let addo = edi;
                ecx = ecx.wrapping_add(edi);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = eax;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5A14A4; continue; }
                pc = 0x5A149F;
                continue;
            }
            0x5A149F => {
                fl_a = eax; fl_b = edi;
                eax = eax.wrapping_sub(edi);
                self.m.w32(ebp.wrapping_add(0x20), (eax));
                pc = 0x5A14A4;
                continue;
            }
            0x5A14A4 => {
                fl_a = ebx & ebx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x5A1642; continue; }
                pc = 0x5A14AC;
                continue;
            }
            0x5A14AC => {
                fl_a = self.m.r32(ebp.wrapping_add(0x20)); fl_b = 0;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5A1642; continue; }
                pc = 0x5A14B6;
                continue;
            }
            0x5A14B6 => {
                eax = self.m.r32(esp.wrapping_add(0x50));
                ecx = self.m.r32(esp.wrapping_add(0x40));
                self.m.w32(esp.wrapping_add(0x24), (eax));
                eax = eax.wrapping_mul(edi);
                let addo = self.m.r32(esp.wrapping_add(0x4C));
                eax = eax.wrapping_add(self.m.r32(esp.wrapping_add(0x4C)));
                fl_a = eax; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x20), (ecx));
                ecx = ecx.wrapping_mul(esi);
                let addo = self.m.r32(ebp.wrapping_add(0x14));
                eax = eax.wrapping_add(self.m.r32(ebp.wrapping_add(0x14)));
                fl_a = eax; fl_b = addo;
                let addo = self.m.r32(esp.wrapping_add(0x3C));
                ecx = ecx.wrapping_add(self.m.r32(esp.wrapping_add(0x3C)));
                fl_a = ecx; fl_b = addo;
                edi = eax;
                eax = self.m.r32(ebp.wrapping_add(0x24));
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                esi = ecx;
                ecx = eax;
                ecx = ecx & 2;
                fl_a = ecx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x18), (edi));
                self.m.w32(esp.wrapping_add(0x2C), (ecx));
                if fl_a != 0 { pc = 0x5A1521; continue; }
                pc = 0x5A14EF;
                continue;
            }
            0x5A14EF => {
                fl_a = (((eax & 0xFF) & 4) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5A1521; continue; }
                pc = 0x5A14F3;
                continue;
            }
            0x5A14F3 => {
                eax = self.m.r32(ebp.wrapping_add(0x20));
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x5A1603; continue; }
                pc = 0x5A14FE;
                continue;
            }
            0x5A14FE => {
                self.m.w32(esp.wrapping_add(0x18), (eax));
                pc = 0x5A1502;
                continue;
            }
            0x5A1502 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A150A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x5A150A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A1340, 0x5A150A);
                let addo = self.m.r32(esp.wrapping_add(0x2C));
                esi = esi.wrapping_add(self.m.r32(esp.wrapping_add(0x2C)));
                fl_a = esi; fl_b = addo;
                let addo = self.m.r32(esp.wrapping_add(0x30));
                edi = edi.wrapping_add(self.m.r32(esp.wrapping_add(0x30)));
                fl_a = edi; fl_b = addo;
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = self.m.r32(esp.wrapping_add(0x18)); fl_b = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x18)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(0x18), v); }
                if fl_a != fl_b { pc = 0x5A1502; continue; }
                pc = 0x5A151C;
                continue;
            }
            0x5A151C => {
                pc = 0x5A1603;
                continue;
            }
            0x5A1521 => {
                ecx = self.m.r32(ebp.wrapping_add(0x10));
                eax = eax & 6;
                fl_a = eax; fl_b = 0;
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x2C), (eax));
                eax = esp.wrapping_add(0x34);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x20));
                edx = esp.wrapping_add(0x24);
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A1542);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5A1542); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A1340, 0x5A1542);
                eax = self.m.r32(esp.wrapping_add(0x1C));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5A1574; continue; }
                pc = 0x5A154A;
                continue;
            }
            0x5A154A => {
                esi = self.m.r32(esp.wrapping_add(0x10));
                ecx = esp.wrapping_add(0x48);
                self.m.w32(esi, (eax));
                self.m.w8(esp.wrapping_add(0x64), (0) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A155E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a0e90(&mut r) { self.gen_bt.push(0x5A155E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A1340, 0x5A155E);
                ecx = esp.wrapping_add(0x38);
                self.m.w32(esp.wrapping_add(0x64), (0xFFFFFFFF));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A156F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a0f20(&mut r) { self.gen_bt.push(0x5A156F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A1340, 0x5A156F);
                pc = 0x5A168B;
                continue;
            }
            0x5A1574 => {
                edx = self.m.r32(esp.wrapping_add(0x28));
                ecx = self.m.r32(esp.wrapping_add(0x14));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x20));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x38);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x30);
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A158D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5A158D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A1340, 0x5A158D);
                eax = self.m.r32(eax);
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                if fl_a != 0 { pc = 0x5A154A; continue; }
                pc = 0x5A1597;
                continue;
            }
            0x5A1597 => {
                eax = self.m.r32(ebp.wrapping_add(0x20));
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x5A1603; continue; }
                pc = 0x5A159E;
                continue;
            }
            0x5A159E => {
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                pc = 0x5A15A2;
                continue;
            }
            0x5A15A2 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esp.wrapping_add(0x2C)); fl_b = ecx;
                eax = edi;
                if fl_a == fl_b { pc = 0x5A15CD; continue; }
                pc = 0x5A15AC;
                continue;
            }
            0x5A15AC => {
                fl_a = ebx & ebx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x5A15F0; continue; }
                pc = 0x5A15B0;
                continue;
            }
            0x5A15B0 => {
                edx = (edx & !0xFF) | (((self.m.r8(eax) as u32)) & 0xFF);
                edi = (edx & 0xFF);
                fl_a = edi; fl_b = self.m.r32(esp.wrapping_add(0x30));
                if fl_a == fl_b { pc = 0x5A15BE; continue; }
                pc = 0x5A15BB;
                continue;
            }
            0x5A15BB => {
                self.m.w8(ecx.wrapping_add(esi.wrapping_mul(1)), ((edx & 0xFF)) as u8);
                pc = 0x5A15BE;
                continue;
            }
            0x5A15BE => {
                ebx = self.m.r32(ebp.wrapping_add(0x1C));
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = ecx; fl_b = ebx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5A15B0; continue; }
                pc = 0x5A15CB;
                continue;
            }
            0x5A15CB => {
                pc = 0x5A15EC;
                continue;
            }
            0x5A15CD => {
                fl_a = ebx & ebx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x5A15F0; continue; }
                pc = 0x5A15D1;
                continue;
            }
            0x5A15D1 => {
                edx = (edx & !0xFF) | (((self.m.r8(eax) as u32)) & 0xFF);
                edi = (edx & 0xFF);
                fl_a = edi; fl_b = self.m.r32(esp.wrapping_add(0x34));
                if fl_a == fl_b { pc = 0x5A15DF; continue; }
                pc = 0x5A15DC;
                continue;
            }
            0x5A15DC => {
                self.m.w8(ecx.wrapping_add(esi.wrapping_mul(1)), ((edx & 0xFF)) as u8);
                pc = 0x5A15DF;
                continue;
            }
            0x5A15DF => {
                ebx = self.m.r32(ebp.wrapping_add(0x1C));
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = ecx; fl_b = ebx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5A15D1; continue; }
                pc = 0x5A15EC;
                continue;
            }
            0x5A15EC => {
                edi = self.m.r32(esp.wrapping_add(0x18));
                pc = 0x5A15F0;
                continue;
            }
            0x5A15F0 => {
                let addo = self.m.r32(esp.wrapping_add(0x24));
                edi = edi.wrapping_add(self.m.r32(esp.wrapping_add(0x24)));
                fl_a = edi; fl_b = addo;
                let addo = self.m.r32(esp.wrapping_add(0x20));
                esi = esi.wrapping_add(self.m.r32(esp.wrapping_add(0x20)));
                fl_a = esi; fl_b = addo;
                fl_a = self.m.r32(esp.wrapping_add(0x1C)); fl_b = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x1C)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(0x1C), v); }
                self.m.w32(esp.wrapping_add(0x18), (edi));
                if fl_a != fl_b { pc = 0x5A15A2; continue; }
                pc = 0x5A1603;
                continue;
            }
            0x5A1603 => {
                ecx = self.m.r32(0x8AC8C4);
                esi = self.m.r32(esp.wrapping_add(0x10));
                self.m.w8(esp.wrapping_add(0x64), (0) as u8);
                eax = self.m.r32(esp.wrapping_add(0x4C));
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(esi, (ecx));
                if fl_a == 0 { pc = 0x5A162C; continue; }
                pc = 0x5A161C;
                continue;
            }
            0x5A161C => {
                ecx = self.m.r32(esp.wrapping_add(0x48));
                edi = self.m.r32(ecx);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edi.wrapping_add(8));
                edx = esp.wrapping_add(0x38);
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A162C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5A162C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A1340, 0x5A162C);
                pc = 0x5A162C;
                continue;
            }
            0x5A162C => {
                self.m.w32(esp.wrapping_add(0x64), (0xFFFFFFFF));
                eax = self.m.r32(esp.wrapping_add(0x3C));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5A168B; continue; }
                pc = 0x5A163C;
                continue;
            }
            0x5A163C => {
                edx = esp.wrapping_add(0x2C);
                pc = 0x5A167F;
                continue;
            }
            0x5A1642 => {
                ecx = self.m.r32(0x8AC8C4);
                esi = self.m.r32(esp.wrapping_add(0x10));
                self.m.w8(esp.wrapping_add(0x64), (0) as u8);
                eax = self.m.r32(esp.wrapping_add(0x4C));
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(esi, (ecx));
                if fl_a == 0 { pc = 0x5A166B; continue; }
                pc = 0x5A165B;
                continue;
            }
            0x5A165B => {
                ecx = self.m.r32(esp.wrapping_add(0x48));
                edi = self.m.r32(ecx);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edi.wrapping_add(8));
                edx = esp.wrapping_add(0x38);
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A166B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5A166B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A1340, 0x5A166B);
                pc = 0x5A166B;
                continue;
            }
            0x5A166B => {
                self.m.w32(esp.wrapping_add(0x64), (0xFFFFFFFF));
                eax = self.m.r32(esp.wrapping_add(0x3C));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5A168B; continue; }
                pc = 0x5A167B;
                continue;
            }
            0x5A167B => {
                edx = esp.wrapping_add(0x34);
                pc = 0x5A167F;
                continue;
            }
            0x5A167F => {
                ecx = self.m.r32(esp.wrapping_add(0x38));
                edi = self.m.r32(ecx);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edi.wrapping_add(0x10));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A168B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5A168B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A1340, 0x5A168B);
                pc = 0x5A168B;
                continue;
            }
            0x5A168B => {
                ecx = self.m.r32(esp.wrapping_add(0x5C));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = esi;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x24);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5a16b0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5a16b0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5A16B0, 0);
        let mut pc = 0x5A16B0u32;
        loop {
            match pc {
            0x5A16B0 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = 0x609FAB; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esp; fl_b = 0x534;
                esp = esp.wrapping_sub(0x534);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                ecx = self.m.r32(esp.wrapping_add(0x554));
                esi = esp.wrapping_add(0x2C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A16E1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a0eb0(&mut r) { self.gen_bt.push(0x5A16E1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A16B0, 0x5A16E1);
                eax = self.m.r32(esp.wrapping_add(0x38));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5A1712; continue; }
                pc = 0x5A16E9;
                continue;
            }
            0x5A16E9 => {
                esi = self.m.r32(esp.wrapping_add(0x558));
                self.m.w32(esi, (eax));
                self.m.w32(esp.wrapping_add(0x54C), (0xFFFFFFFF));
                eax = self.m.r32(esp.wrapping_add(0x30));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5A194E; continue; }
                pc = 0x5A1709;
                continue;
            }
            0x5A1709 => {
                edx = esp.wrapping_add(0x20);
                pc = 0x5A1942;
                continue;
            }
            0x5A1712 => {
                eax = self.m.r32(edi.wrapping_add(0x10));
                eax = eax.wrapping_mul(self.m.r32(edi.wrapping_add(8)));
                ebx = self.m.r32(edi.wrapping_add(4));
                ebp = self.m.r32(esp.wrapping_add(0x30));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 7;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                esi = eax;
                eax = self.m.r32(edi.wrapping_add(0xC));
                fl_c = (((esi as i32) >> (3 - 1)) as u32) & 1;
                esi = (((esi as i32) >> (3 & 31)) as u32);
                fl_a = esi; fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (0));
                if (fl_a as i32) <= 0 { pc = 0x5A1761; continue; }
                pc = 0x5A173A;
                continue;
            }
            0x5A173A => {
                pc = 0x5A1740;
                continue;
            }
            0x5A1740 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A1748);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x5A1748); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A16B0, 0x5A1748);
                eax = self.m.r32(esp.wrapping_add(0x20));
                let addo = self.m.r32(esp.wrapping_add(0x40));
                ebp = ebp.wrapping_add(self.m.r32(esp.wrapping_add(0x40)));
                fl_a = ebp; fl_b = addo;
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                let addo = esi;
                ebx = ebx.wrapping_add(esi);
                fl_a = ebx; fl_b = addo;
                fl_a = eax; fl_b = self.m.r32(edi.wrapping_add(0xC));
                self.m.w32(esp.wrapping_add(0x14), (eax));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5A1740; continue; }
                pc = 0x5A1761;
                continue;
            }
            0x5A1761 => {
                esi = self.m.r32(esp.wrapping_add(0x55C));
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x5A191D; continue; }
                pc = 0x5A1770;
                continue;
            }
            0x5A1770 => {
                eax = self.m.r32(edi.wrapping_add(0x14));
                ecx = 0x100;
                edi = esp.wrapping_add(0x13C);
                { let n = ecx.wrapping_mul(4); if edi != esi && edi.wrapping_sub(esi) < n { while ecx != 0 { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); ecx -= 1; } } else { self.m.copy(edi, esi, n); esi = esi.wrapping_add(n); edi = edi.wrapping_add(n); ecx = 0; } }
                esi = esp.wrapping_add(0x13C);
                ebp = eax.wrapping_add(1);
                edi = esp.wrapping_add(0x13D);
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi; fl_b = eax;
                esi = esi.wrapping_sub(eax);
                ecx = ebp;
                fl_a = edi; fl_b = eax;
                edi = edi.wrapping_sub(eax);
                pc = 0x5A17A0;
                continue;
            }
            0x5A17A0 => {
                eax = (eax & !0xFF) | (((self.m.r8(esp.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x13C)) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = (((self.m.r8(ecx.wrapping_add(1)) as u32)) & 0xFF);
                if fl_a != fl_b { pc = 0x5A17CE; continue; }
                pc = 0x5A17AC;
                continue;
            }
            0x5A17AC => {
                eax = (eax & !0xFF) | (((self.m.r8(esi.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = (((self.m.r8(ecx) as u32)) & 0xFF);
                if fl_a != fl_b { pc = 0x5A17CE; continue; }
                pc = 0x5A17B3;
                continue;
            }
            0x5A17B3 => {
                eax = (eax & !0xFF) | (((self.m.r8(edi.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = (((self.m.r8(ecx.wrapping_sub(1)) as u32)) & 0xFF);
                if fl_a != fl_b { pc = 0x5A17CE; continue; }
                pc = 0x5A17BB;
                continue;
            }
            0x5A17BB => {
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                fl_a = edx; fl_b = 0x100;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5A17A0; continue; }
                pc = 0x5A17C9;
                continue;
            }
            0x5A17C9 => {
                pc = 0x5A191D;
                continue;
            }
            0x5A17CE => {
                { let v = ({ let a = 0x6796A0; f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); self.fpu.push(v); }
                self.m.w32(esp.wrapping_add(0x28), (0));
                { let v = ({ let a = 0x679698; f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); self.fpu.push(v); }
                pc = 0x5A17E2;
                continue;
            }
            0x5A17E2 => {
                ebx = (self.m.r8(ebp.wrapping_add(1)) as u32);
                eax = (self.m.r8(esp.wrapping_add(0x13C)) as u32);
                ecx = (self.m.r8(ebp) as u32);
                fl_a = eax; fl_b = ebx;
                eax = eax.wrapping_sub(ebx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                eax = (self.m.r8(esp.wrapping_add(0x13D)) as u32);
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                ecx = (self.m.r8(ebp.wrapping_sub(1)) as u32);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                self.m.w32(esp.wrapping_add(0x14), (eax));
                eax = (self.m.r8(esp.wrapping_add(0x13E)) as u32);
                { let v = (self.m.r32(esp.wrapping_add(0x14)) as i32 as f64); self.fpu.push(v); }
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let v = self.fpu[self.fpu.len() - 1 - 2] * self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 2] = v; }
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                { let v = self.fpu[self.fpu.len() - 1 - 0] + (self.m.r32(esp.wrapping_add(0x1C)) as i32 as f64); let n = self.fpu.len(); self.fpu[n - 1] = v; }
                self.m.w32(esp.wrapping_add(0x18), (eax));
                self.m.w32(esp.wrapping_add(0x24), (0));
                { let v = (self.m.r32(esp.wrapping_add(0x18)) as i32 as f64); self.fpu.push(v); }
                { let v = self.fpu[self.fpu.len() - 1 - 2] * self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 2] = v; }
                { let v = self.fpu[self.fpu.len() - 1 - 1] + self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 1] = v; }
                self.fpu.pop();
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A1846);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db560(&mut r) { self.gen_bt.push(0x5A1846); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A16B0, 0x5A1846);
                self.m.w32(esp.wrapping_add(0x14), (eax));
                edi = 1;
                esi = esp.wrapping_add(0x142);
                pc = 0x5A1856;
                continue;
            }
            0x5A1856 => {
                eax = (self.m.r8(esi.wrapping_sub(2)) as u32);
                ecx = (self.m.r8(ebp) as u32);
                fl_a = eax; fl_b = ebx;
                eax = eax.wrapping_sub(ebx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                eax = (self.m.r8(esi.wrapping_sub(1)) as u32);
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                ecx = (self.m.r8(ebp.wrapping_sub(1)) as u32);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                self.m.w32(esp.wrapping_add(0x18), (eax));
                eax = (self.m.r8(esi) as u32);
                { let v = (self.m.r32(esp.wrapping_add(0x18)) as i32 as f64); self.fpu.push(v); }
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let v = self.fpu[self.fpu.len() - 1 - 2] * self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 2] = v; }
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                { let v = self.fpu[self.fpu.len() - 1 - 0] + (self.m.r32(esp.wrapping_add(0x1C)) as i32 as f64); let n = self.fpu.len(); self.fpu[n - 1] = v; }
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                self.m.w32(esp.wrapping_add(0x20), (eax));
                { let v = (self.m.r32(esp.wrapping_add(0x20)) as i32 as f64); self.fpu.push(v); }
                { let v = self.fpu[self.fpu.len() - 1 - 2] * self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 2] = v; }
                { let v = self.fpu[self.fpu.len() - 1 - 1] + self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 1] = v; }
                self.fpu.pop();
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A18A1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db560(&mut r) { self.gen_bt.push(0x5A18A1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A16B0, 0x5A18A1);
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x14));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5A18AF; continue; }
                pc = 0x5A18A7;
                continue;
            }
            0x5A18A7 => {
                self.m.w32(esp.wrapping_add(0x14), (eax));
                self.m.w32(esp.wrapping_add(0x24), (edi));
                pc = 0x5A18AF;
                continue;
            }
            0x5A18AF => {
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                let addo = 4;
                esi = esi.wrapping_add(4);
                fl_a = esi; fl_b = addo;
                fl_a = edi; fl_b = 0x100;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5A1856; continue; }
                pc = 0x5A18BD;
                continue;
            }
            0x5A18BD => {
                eax = self.m.r32(esp.wrapping_add(0x28));
                ecx = (ecx & !0xFF) | (((self.m.r8(esp.wrapping_add(0x24)) as u32)) & 0xFF);
                self.m.w8(esp.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x3C), ((ecx & 0xFF)) as u8);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = 4;
                ebp = ebp.wrapping_add(4);
                fl_a = ebp; fl_b = addo;
                fl_a = eax; fl_b = 0x100;
                self.m.w32(esp.wrapping_add(0x28), (eax));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5A17E2; continue; }
                pc = 0x5A18DE;
                continue;
            }
            0x5A18DE => {
                ebp = self.m.r32(esp.wrapping_add(0x554));
                { let v = self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 1] = v; }
                self.fpu.pop();
                ecx = self.m.r32(esp.wrapping_add(0x30));
                { let v = self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 0] = v; }
                self.fpu.pop();
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ebp.wrapping_add(8)); fl_b = edi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5A191D; continue; }
                pc = 0x5A18F4;
                continue;
            }
            0x5A18F4 => {
                edx = self.m.r32(esp.wrapping_add(0x34));
                esi = edx.wrapping_add(ecx.wrapping_mul(1));
                fl_a = ecx; fl_b = esi;
                eax = ecx;
                if fl_a >= fl_b { pc = 0x5A1911; continue; }
                pc = 0x5A1901;
                continue;
            }
            0x5A1901 => {
                edx = (self.m.r8(eax) as u32);
                edx = (edx & !0xFF) | (((self.m.r8(esp.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x3C)) as u32)) & 0xFF);
                self.m.w8(eax, ((edx & 0xFF)) as u8);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = esi;
                if fl_a < fl_b { pc = 0x5A1901; continue; }
                pc = 0x5A1911;
                continue;
            }
            0x5A1911 => {
                let addo = self.m.r32(esp.wrapping_add(0x34));
                ecx = ecx.wrapping_add(self.m.r32(esp.wrapping_add(0x34)));
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = edi; fl_b = self.m.r32(ebp.wrapping_add(8));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5A18F4; continue; }
                pc = 0x5A191D;
                continue;
            }
            0x5A191D => {
                eax = self.m.r32(0x8AC8C4);
                esi = self.m.r32(esp.wrapping_add(0x558));
                self.m.w32(esi, (eax));
                self.m.w32(esp.wrapping_add(0x54C), (0xFFFFFFFF));
                eax = self.m.r32(esp.wrapping_add(0x30));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5A194E; continue; }
                pc = 0x5A193E;
                continue;
            }
            0x5A193E => {
                edx = esp.wrapping_add(0x18);
                pc = 0x5A1942;
                continue;
            }
            0x5A1942 => {
                ecx = self.m.r32(esp.wrapping_add(0x2C));
                edi = self.m.r32(ecx);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edi.wrapping_add(0x10));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A194E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5A194E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A16B0, 0x5A194E);
                pc = 0x5A194E;
                continue;
            }
            0x5A194E => {
                ecx = self.m.r32(esp.wrapping_add(0x544));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = esi;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x540;
                esp = esp.wrapping_add(0x540);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5a1970 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5a1970(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5A1970, 0);
        let mut pc = 0x5A1970u32;
        loop {
            match pc {
            0x5A1970 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60A428; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esp; fl_b = 0x24;
                esp = esp.wrapping_sub(0x24);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x3C));
                eax = self.m.r32(ebp);
                eax = self.m.r32(eax.wrapping_add(0x18));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x40);
                ecx = ebp;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A199D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5A199D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A1970, 0x5A199D);
                ebx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (0x676470));
                self.m.w32(esp.wrapping_add(0x18), (ebx));
                self.m.w32(esp.wrapping_add(0x1C), (ebx));
                self.m.w32(esp.wrapping_add(0x20), (ebx));
                self.m.w32(esp.wrapping_add(0x24), (ebx));
                self.m.w32(esp.wrapping_add(0x28), (ebx));
                self.m.w32(esp.wrapping_add(0x38), (ebx));
                self.m.w32(esp.wrapping_add(0x40), (8));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A19CC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c83f1(&mut r) { self.gen_bt.push(0x5A19CC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A1970, 0x5A19CC);
                eax = self.m.r32(eax.wrapping_add(8));
                edx = self.m.r32(esp.wrapping_add(0x44));
                ecx = esp.wrapping_add(0x40);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                edi = esp.wrapping_add(0x1C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A19E4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_59a290(&mut r) { self.gen_bt.push(0x5A19E4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A1970, 0x5A19E4);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5A1A18; continue; }
                pc = 0x5A19E8;
                continue;
            }
            0x5A19E8 => {
                ecx = self.m.r32(0x8ACE8C);
                eax = ecx;
                eax = eax & 0xF;
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_add(eax.wrapping_mul(2));
                edx = eax.wrapping_mul(4).wrapping_add(0x8ACE98);
                eax = edx;
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                self.m.w32(esi, (edx));
                self.m.w32(0x8ACE8C, (ecx));
                self.m.w32(eax, (0x82B));
                self.m.w32(eax.wrapping_add(4), (ebx));
                self.m.w32(eax.wrapping_add(8), (ebx));
                pc = 0x5A1A91;
                continue;
            }
            0x5A1A18 => {
                fl_a = self.m.r32(esp.wrapping_add(0x2C)); fl_b = 8;
                if fl_a == fl_b { pc = 0x5A1A5F; continue; }
                pc = 0x5A1A1F;
                continue;
            }
            0x5A1A1F => {
                ecx = self.m.r32(0x8ACE8C);
                eax = ecx;
                eax = eax & 0xF;
                fl_a = eax; fl_b = 0;
                edx = eax.wrapping_add(eax.wrapping_mul(2));
                eax = edx.wrapping_mul(4).wrapping_add(0x8ACE98);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                self.m.w32(0x8ACE8C, (ecx));
                self.m.w32(eax, (0x82D));
                self.m.w32(eax.wrapping_add(4), (ebx));
                self.m.w32(eax.wrapping_add(8), (ebx));
                pc = 0x5A1A49;
                continue;
            }
            0x5A1A49 => {
                ecx = self.m.r32(esp.wrapping_add(0x28));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi, (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A1A55);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x5A1A55); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A1970, 0x5A1A55);
                edx = self.m.r32(esp.wrapping_add(0x1C));
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5A1AA3;
                continue;
            }
            0x5A1A5F => {
                ecx = self.m.r32(esp.wrapping_add(0x20));
                edx = self.m.r32(esp.wrapping_add(0x1C));
                eax = self.m.r32(ebp);
                eax = self.m.r32(eax.wrapping_add(0x14));
                { let v = 0x11; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x1C);
                ecx = ebp;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A1A79);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5A1A79); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A1970, 0x5A1A79);
                eax = self.m.r32(esp.wrapping_add(0x10));
                fl_a = eax; fl_b = self.m.r32(0x8AC8C4);
                if fl_a != fl_b { pc = 0x5A1A49; continue; }
                pc = 0x5A1A85;
                continue;
            }
            0x5A1A85 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x20);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A1A91);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a16b0(&mut r) { self.gen_bt.push(0x5A1A91); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A1970, 0x5A1A91);
                pc = 0x5A1A91;
                continue;
            }
            0x5A1A91 => {
                eax = self.m.r32(esp.wrapping_add(0x28));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A1A9B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x5A1A9B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A1970, 0x5A1A9B);
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5A1AA3;
                continue;
            }
            0x5A1AA3 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A1AA8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x5A1AA8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A1970, 0x5A1AA8);
                ecx = self.m.r32(esp.wrapping_add(0x34));
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = esi;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x30;
                esp = esp.wrapping_add(0x30);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5a1ad0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5a1ad0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5A1AD0, 0);
        let mut pc = 0x5A1AD0u32;
        loop {
            match pc {
            0x5A1AD0 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60A428; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esp; fl_b = 0x24;
                esp = esp.wrapping_sub(0x24);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x3C));
                eax = self.m.r32(ebp);
                eax = self.m.r32(eax.wrapping_add(0x18));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x40);
                ecx = ebp;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A1AFD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5A1AFD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A1AD0, 0x5A1AFD);
                ebx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (0x676470));
                self.m.w32(esp.wrapping_add(0x18), (ebx));
                self.m.w32(esp.wrapping_add(0x1C), (ebx));
                self.m.w32(esp.wrapping_add(0x20), (ebx));
                self.m.w32(esp.wrapping_add(0x24), (ebx));
                self.m.w32(esp.wrapping_add(0x28), (ebx));
                edx = self.m.r32(esp.wrapping_add(0x44));
                ecx = esp.wrapping_add(0x40);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x3C), (ebx));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = esp.wrapping_add(0x1C);
                self.m.w32(esp.wrapping_add(0x48), (8));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A1B3A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_59a350(&mut r) { self.gen_bt.push(0x5A1B3A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A1AD0, 0x5A1B3A);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5A1B83; continue; }
                pc = 0x5A1B3E;
                continue;
            }
            0x5A1B3E => {
                ecx = self.m.r32(0x8ACE8C);
                eax = ecx;
                eax = eax & 0xF;
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_add(eax.wrapping_mul(2));
                edx = eax.wrapping_mul(4).wrapping_add(0x8ACE98);
                eax = edx;
                self.m.w32(eax, (0x82B));
                self.m.w32(eax.wrapping_add(4), (ebx));
                self.m.w32(eax.wrapping_add(8), (ebx));
                eax = self.m.r32(esp.wrapping_add(0x28));
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(edi, (edx));
                self.m.w32(0x8ACE8C, (ecx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A1B76);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x5A1B76); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A1AD0, 0x5A1B76);
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5A1C07;
                continue;
            }
            0x5A1B83 => {
                fl_a = self.m.r32(esp.wrapping_add(0x2C)); fl_b = 8;
                if fl_a == fl_b { pc = 0x5A1BB8; continue; }
                pc = 0x5A1B8A;
                continue;
            }
            0x5A1B8A => {
                ecx = self.m.r32(0x8ACE8C);
                eax = ecx;
                eax = eax & 0xF;
                fl_a = eax; fl_b = 0;
                edx = eax.wrapping_add(eax.wrapping_mul(2));
                eax = edx.wrapping_mul(4).wrapping_add(0x8ACE98);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                self.m.w32(edi, (eax));
                self.m.w32(0x8ACE8C, (ecx));
                self.m.w32(eax, (0x82D));
                self.m.w32(eax.wrapping_add(4), (ebx));
                self.m.w32(eax.wrapping_add(8), (ebx));
                pc = 0x5A1BF5;
                continue;
            }
            0x5A1BB8 => {
                ecx = self.m.r32(esp.wrapping_add(0x48));
                edx = self.m.r32(esp.wrapping_add(0x20));
                eax = self.m.r32(ebp);
                eax = self.m.r32(eax.wrapping_add(0x14));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x20));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x1C);
                ecx = ebp;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A1BD5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5A1BD5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A1AD0, 0x5A1BD5);
                eax = self.m.r32(esp.wrapping_add(0x10));
                fl_a = eax; fl_b = self.m.r32(0x8AC8C4);
                if fl_a == fl_b { pc = 0x5A1BE5; continue; }
                pc = 0x5A1BE1;
                continue;
            }
            0x5A1BE1 => {
                self.m.w32(edi, (eax));
                pc = 0x5A1BF5;
                continue;
            }
            0x5A1BE5 => {
                eax = self.m.r32(esp.wrapping_add(0x4C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x20);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A1BF5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a16b0(&mut r) { self.gen_bt.push(0x5A1BF5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A1AD0, 0x5A1BF5);
                pc = 0x5A1BF5;
                continue;
            }
            0x5A1BF5 => {
                ecx = self.m.r32(esp.wrapping_add(0x28));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A1BFF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x5A1BFF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A1AD0, 0x5A1BFF);
                edx = self.m.r32(esp.wrapping_add(0x1C));
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5A1C07;
                continue;
            }
            0x5A1C07 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A1C0C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x5A1C0C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A1AD0, 0x5A1C0C);
                ecx = self.m.r32(esp.wrapping_add(0x34));
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = edi;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x30;
                esp = esp.wrapping_add(0x30);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5a2080 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5a2080(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5A2080, 0);
        let mut pc = 0x5A2080u32;
        loop {
            match pc {
            0x5A2080 => {
                fl_a = esp; fl_b = 0x14;
                esp = esp.wrapping_sub(0x14);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                eax = self.m.r32(esi);
                eax = self.m.r32(eax.wrapping_add(0xC));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x18);
                self.m.w32(esp.wrapping_add(0x10), (edx));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x18);
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A209F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5A209F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A2080, 0x5A209F);
                ebx = self.m.r32(esp.wrapping_add(0x28));
                ecx = self.m.r32(ebx.wrapping_add(8));
                ebp = self.m.r32(ebx.wrapping_add(4));
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esp.wrapping_add(0x18)); fl_b = edi;
                self.m.w32(esp.wrapping_add(0x28), (ecx));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5A20E5; continue; }
                pc = 0x5A20B5;
                continue;
            }
            0x5A20B5 => {
                ecx = self.m.r32(esp.wrapping_add(0x28));
                edx = self.m.r32(esp.wrapping_add(0x2C));
                eax = self.m.r32(esi);
                eax = self.m.r32(eax.wrapping_add(0x5C));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x34);
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A20D5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5A20D5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A2080, 0x5A20D5);
                ecx = self.m.r32(esp.wrapping_add(0x14));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x5A20EB; continue; }
                pc = 0x5A20DD;
                continue;
            }
            0x5A20DD => {
                let addo = ebp;
                edi = edi.wrapping_add(ebp);
                fl_a = edi; fl_b = addo;
                fl_a = edi; fl_b = self.m.r32(esp.wrapping_add(0x18));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5A20B5; continue; }
                pc = 0x5A20E5;
                continue;
            }
            0x5A20E5 => {
                ecx = self.m.r32(0x8AC8C4);
                pc = 0x5A20EB;
                continue;
            }
            0x5A20EB => {
                eax = self.m.r32(esp.wrapping_add(0x10));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(eax, (ecx));
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5a23b0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5a23b0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5A23B0, 0);
        let mut pc = 0x5A23B0u32;
        loop {
            match pc {
            0x5A23B0 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                eax = self.m.r32(esi.wrapping_add(0xC));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi, (0x677570));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A23C2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x5A23C2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A23B0, 0x5A23C2);
                eax = 0;
                fl_a = 0; fl_b = 0;
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                fl_a = (((self.m.r8(esp.wrapping_add(8)) as u32) & 1) & 0xFF); fl_b = 0;
                self.m.w32(esi.wrapping_add(0xC), (eax));
                self.m.w32(esi.wrapping_add(4), (eax));
                self.m.w32(esi.wrapping_add(8), (eax));
                self.m.w32(esi, (0x676A5C));
                if fl_a == 0 { pc = 0x5A23E6; continue; }
                pc = 0x5A23DD;
                continue;
            }
            0x5A23DD => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A23E3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x5A23E3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A23B0, 0x5A23E3);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x5A23E6;
                continue;
            }
            0x5A23E6 => {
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

    /// WA 0x5a23f0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5a23f0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5A23F0, 0);
        let mut pc = 0x5A23F0u32;
        loop {
            match pc {
            0x5A23F0 => {
                ecx = self.m.r32(0x7A0EF0);
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x5A2417; continue; }
                pc = 0x5A23FA;
                continue;
            }
            0x5A23FA => {
                eax = self.m.r32(0x7A0EF4);
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x5A2417; continue; }
                pc = 0x5A2403;
                continue;
            }
            0x5A2403 => {
                eax = eax.wrapping_mul(ecx);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(0x7A0EEC);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A2414);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x5A2414); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A23F0, 0x5A2414);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x5A2417;
                continue;
            }
            0x5A2417 => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5a2420 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5a2420(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5A2420, 0);
        let mut pc = 0x5A2420u32;
        loop {
            match pc {
            0x5A2420 => {
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x50));
                pc = edx;
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5a2430 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5a2430(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5A2430, 0);
        let mut pc = 0x5A2430u32;
        loop {
            match pc {
            0x5A2430 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = self.m.r32(0x7A0EEC); fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = edx;
                esi = ecx;
                if fl_a == fl_b { pc = 0x5A244F; continue; }
                pc = 0x5A2442;
                continue;
            }
            0x5A2442 => {
                eax = self.m.r32(esi);
                eax = self.m.r32(eax.wrapping_add(0x1C));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x14);
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A244F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5A244F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A2430, 0x5A244F);
                pc = 0x5A244F;
                continue;
            }
            0x5A244F => {
                edi = self.m.r32(esp.wrapping_add(0x18));
                ebx = self.m.r32(esp.wrapping_add(0x1C));
                ecx = edi;
                ecx = ecx.wrapping_mul(ebx);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A2462);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x5A2462); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A2430, 0x5A2462);
                edx = self.m.r32(esi);
                self.m.w32(0x7A0EEC, (eax));
                eax = self.m.r32(edx.wrapping_add(0x50));
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                ecx = esi;
                self.m.w32(0x7A0EF0, (edi));
                self.m.w32(0x7A0EF4, (ebx));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A247F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5A247F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A2430, 0x5A247F);
                ecx = self.m.r32(esi.wrapping_add(0x18));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x18));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ebp;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A248D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5A248D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A2430, 0x5A248D);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5a24a0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5a24a0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5A24A0, 0);
        let mut pc = 0x5A24A0u32;
        loop {
            match pc {
            0x5A24A0 => {
                ecx = self.m.r32(ecx.wrapping_add(0x18));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x1C));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = edx;
                edx = self.m.r32(esp.wrapping_add(8));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A24B4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5A24B4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A24A0, 0x5A24B4);
                ecx = self.m.r32(esi);
                fl_a = ecx; fl_b = self.m.r32(0x8ACCD4);
                if fl_a != fl_b { pc = 0x5A24DE; continue; }
                pc = 0x5A24BE;
                continue;
            }
            0x5A24BE => {
                edx = self.m.r32(0x7A0EEC);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A24CA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x5A24CA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A24A0, 0x5A24CA);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                eax = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(0x7A0EEC, (eax));
                self.m.w32(0x7A0EF0, (eax));
                self.m.w32(0x7A0EF4, (eax));
                pc = 0x5A24DE;
                continue;
            }
            0x5A24DE => {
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

    /// WA 0x5a24f0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5a24f0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5A24F0, 0);
        let mut pc = 0x5A24F0u32;
        loop {
            match pc {
            0x5A24F0 => {
                ecx = self.m.r32(ecx.wrapping_add(0x18));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x20));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = edx;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A24FD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5A24FD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A24F0, 0x5A24FD);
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

    /// WA 0x5a2510 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5a2510(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5A2510, 0);
        let mut pc = 0x5A2510u32;
        loop {
            match pc {
            0x5A2510 => {
                ecx = self.m.r32(ecx.wrapping_add(0x18));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x28));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = edx;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A251D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5A251D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A2510, 0x5A251D);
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

    /// WA 0x5a2530 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5a2530(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5A2530, 0);
        let mut pc = 0x5A2530u32;
        loop {
            match pc {
            0x5A2530 => {
                eax = self.m.r32(0x7A0EEC);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0xC));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0x14));
                fl_a = self.m.r32(0x7A0EF0); fl_b = edi;
                ebp = edx;
                esi = ecx;
                if fl_a != fl_b { pc = 0x5A2559; continue; }
                pc = 0x5A254D;
                continue;
            }
            0x5A254D => {
                fl_a = self.m.r32(0x7A0EF4); fl_b = ebx;
                if fl_a != fl_b { pc = 0x5A2559; continue; }
                pc = 0x5A2555;
                continue;
            }
            0x5A2555 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5A2587; continue; }
                pc = 0x5A2559;
                continue;
            }
            0x5A2559 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A255F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x5A255F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A2530, 0x5A255F);
                eax = edi;
                eax = eax.wrapping_mul(ebx);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A256A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x5A256A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A2530, 0x5A256A);
                edx = self.m.r32(esi);
                self.m.w32(0x7A0EEC, (eax));
                eax = self.m.r32(edx.wrapping_add(0x50));
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                ecx = esi;
                self.m.w32(0x7A0EF0, (edi));
                self.m.w32(0x7A0EF4, (ebx));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A2587);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5A2587); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A2530, 0x5A2587);
                pc = 0x5A2587;
                continue;
            }
            0x5A2587 => {
                ecx = self.m.r32(esi.wrapping_add(0x18));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x24));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ebp;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A2595);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5A2595); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A2530, 0x5A2595);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5a25a0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5a25a0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5A25A0, 0);
        let mut pc = 0x5A25A0u32;
        loop {
            match pc {
            0x5A25A0 => {
                ecx = self.m.r32(ecx.wrapping_add(0x18));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x2C));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = edx;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A25AD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5A25AD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A25A0, 0x5A25AD);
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

    /// WA 0x5a25c0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5a25c0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5A25C0, 0);
        let mut pc = 0x5A25C0u32;
        loop {
            match pc {
            0x5A25C0 => {
                fl_a = esp; fl_b = 0x10;
                esp = esp.wrapping_sub(0x10);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = ecx;
                eax = self.m.r32(ebx);
                eax = self.m.r32(eax.wrapping_add(0x44));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = edx;
                ecx = esp.wrapping_add(0xC);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x14);
                edi = 0;
                fl_a = 0; fl_b = 0;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ebp;
                ecx = ebx;
                self.m.w32(esp.wrapping_add(0x20), (ebp));
                self.m.w32(esp.wrapping_add(0x1C), (ebx));
                self.m.w32(esp.wrapping_add(0x18), (edi));
                self.m.w32(esp.wrapping_add(0x14), (edi));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A25F1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5A25F1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A25C0, 0x5A25F1);
                ecx = self.m.r32(ebp);
                fl_a = ecx; fl_b = self.m.r32(0x8ACCD4);
                if fl_a != fl_b { pc = 0x5A264F; continue; }
                pc = 0x5A25FC;
                continue;
            }
            0x5A25FC => {
                eax = self.m.r32(esp.wrapping_add(0x2C));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x10));
                esi = esi.wrapping_mul(self.m.r32(esp.wrapping_add(0x28)));
                let addo = self.m.r32(esp.wrapping_add(0x14));
                esi = esi.wrapping_add(self.m.r32(esp.wrapping_add(0x14)));
                fl_a = esi; fl_b = addo;
                let addo = self.m.r32(esp.wrapping_add(0x24));
                esi = esi.wrapping_add(self.m.r32(esp.wrapping_add(0x24)));
                fl_a = esi; fl_b = addo;
                fl_a = eax; fl_b = edi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5A263C; continue; }
                pc = 0x5A2616;
                continue;
            }
            0x5A2616 => {
                ebx = self.m.r32(esp.wrapping_add(0x34));
                ebp = self.m.r32(esp.wrapping_add(0x2C));
                edi = eax;
                pc = 0x5A2620;
                continue;
            }
            0x5A2620 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A2628);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x5A2628); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A25C0, 0x5A2628);
                let addo = self.m.r32(esp.wrapping_add(0x1C));
                esi = esi.wrapping_add(self.m.r32(esp.wrapping_add(0x1C)));
                fl_a = esi; fl_b = addo;
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = edi; fl_b = 1;
                edi = edi.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x5A2620; continue; }
                pc = 0x5A2634;
                continue;
            }
            0x5A2634 => {
                ebx = self.m.r32(esp.wrapping_add(0x18));
                ebp = self.m.r32(esp.wrapping_add(0x1C));
                pc = 0x5A263C;
                continue;
            }
            0x5A263C => {
                ecx = self.m.r32(esp.wrapping_add(0x14));
                eax = self.m.r32(ebx);
                eax = self.m.r32(eax.wrapping_add(0x48));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x2C);
                ecx = ebx;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A264E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5A264E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A25C0, 0x5A264E);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5A264F;
                continue;
            }
            0x5A264F => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x18);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5a2660 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5a2660(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5A2660, 0);
        let mut pc = 0x5A2660u32;
        loop {
            match pc {
            0x5A2660 => {
                ecx = self.m.r32(esp.wrapping_add(4));
                eax = edx;
                edx = self.m.r32(0x7A0EF0);
                self.m.w32(ecx, (edx));
                edx = self.m.r32(0x7A0EF4);
                self.m.w32(ecx.wrapping_add(4), (edx));
                ecx = self.m.r32(0x8ACCD4);
                self.m.w32(eax, (ecx));
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5a2690 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5a2690(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5A2690, 0);
        let mut pc = 0x5A2690u32;
        loop {
            match pc {
            0x5A2690 => {
                ecx = self.m.r32(esp.wrapping_add(4));
                eax = edx;
                edx = self.m.r32(0x7A0EEC);
                self.m.w32(ecx, (edx));
                ecx = self.m.r32(esp.wrapping_add(8));
                edx = self.m.r32(0x7A0EF0);
                self.m.w32(ecx, (edx));
                ecx = self.m.r32(0x8ACCD4);
                self.m.w32(eax, (ecx));
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5a26c0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5a26c0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5A26C0, 0);
        let mut pc = 0x5A26C0u32;
        loop {
            match pc {
            0x5A26C0 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                ecx = self.m.r32(edi.wrapping_add(0x18));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x30));
                esi = edx;
                edx = self.m.r32(0x7A0EEC);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0xC);
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A26DC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5A26DC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A26C0, 0x5A26DC);
                eax = self.m.r32(esp.wrapping_add(8));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5A26EC; continue; }
                pc = 0x5A26E4;
                continue;
            }
            0x5A26E4 => {
                self.m.w32(esi, (eax));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = esi;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5A26EC => {
                ecx = self.m.r32(edi.wrapping_add(0x18));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x34));
                edx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A26F8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5A26F8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A26C0, 0x5A26F8);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = esi;
                esi = self.m.r32(esp);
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

    /// WA 0x5a2700 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5a2700(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5A2700, 0);
        let mut pc = 0x5A2700u32;
        loop {
            match pc {
            0x5A2700 => {
                ecx = self.m.r32(ecx.wrapping_add(0x18));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(4));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = edx;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A270D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5A270D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A2700, 0x5A270D);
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

    /// WA 0x5a2720 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5a2720(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5A2720, 0);
        let mut pc = 0x5A2720u32;
        loop {
            match pc {
            0x5A2720 => {
                eax = edx;
                edx = self.m.r32(0x8ACE8C);
                ecx = edx;
                ecx = ecx & 0xF;
                fl_a = ecx; fl_b = 0;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                ecx = ecx.wrapping_add(ecx.wrapping_mul(2));
                ecx = ecx.wrapping_mul(4).wrapping_add(0x8ACE98);
                self.m.w32(0x8ACE8C, (edx));
                edx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(eax, (ecx));
                self.m.w32(ecx, (0x835));
                self.m.w32(ecx.wrapping_add(4), (edx));
                self.m.w32(ecx.wrapping_add(8), (edx));
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5a2760 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5a2760(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5A2760, 0);
        let mut pc = 0x5A2760u32;
        loop {
            match pc {
            0x5A2760 => {
                { let v = 0x14; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A2767);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ab8(&mut r) { self.gen_bt.push(0x5A2767); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A2760, 0x5A2767);
                ecx = 0;
                fl_a = 0; fl_b = 0;
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                fl_a = eax; fl_b = ecx;
                if fl_a == fl_b { pc = 0x5A2783; continue; }
                pc = 0x5A2770;
                continue;
            }
            0x5A2770 => {
                self.m.w32(eax.wrapping_add(4), (ecx));
                self.m.w32(eax.wrapping_add(8), (ecx));
                self.m.w32(eax, (0x677570));
                self.m.w32(eax.wrapping_add(0xC), (ecx));
                self.m.w8(eax.wrapping_add(0x10), ((ecx & 0xFF)) as u8);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5A2783 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5a2790 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5a2790(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5A2790, 0);
        let mut pc = 0x5A2790u32;
        loop {
            match pc {
            0x5A2790 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x609F68; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esp; fl_b = 0x30;
                esp = esp.wrapping_sub(0x30);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = ecx;
                ecx = self.m.r32(ebp.wrapping_add(8));
                edi = edx;
                esi = esp.wrapping_add(0x28);
                self.m.w32(esp.wrapping_add(0x24), (edi));
                self.m.w32(esp.wrapping_add(0x20), (ebx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A27C9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a0e20(&mut r) { self.gen_bt.push(0x5A27C9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A2790, 0x5A27C9);
                edx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x44), (edx));
                eax = self.m.r32(esp.wrapping_add(0x34));
                fl_a = eax; fl_b = edx;
                if fl_a == fl_b { pc = 0x5A27DE; continue; }
                pc = 0x5A27D7;
                continue;
            }
            0x5A27D7 => {
                self.m.w32(edi, (eax));
                pc = 0x5A29FB;
                continue;
            }
            0x5A27DE => {
                fl_a = ebx; fl_b = edx;
                if fl_a == fl_b { pc = 0x5A29C9; continue; }
                pc = 0x5A27E6;
                continue;
            }
            0x5A27E6 => {
                eax = self.m.r32(esp.wrapping_add(0x2C));
                fl_a = eax; fl_b = edx;
                if fl_a == fl_b { pc = 0x5A29C9; continue; }
                pc = 0x5A27F2;
                continue;
            }
            0x5A27F2 => {
                ecx = self.m.r32(ebp.wrapping_add(0xC));
                fl_a = ecx; fl_b = self.m.r32(0x7A0EF0);
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5A2812; continue; }
                pc = 0x5A27FD;
                continue;
            }
            0x5A27FD => {
                edx = self.m.r32(0x8ACCD4);
                self.m.w32(edi, (edx));
                self.m.w32(esp.wrapping_add(0x44), (0xFFFFFFFF));
                pc = 0x5A2A0B;
                continue;
            }
            0x5A2812 => {
                esi = self.m.r32(ebp.wrapping_add(0x10));
                fl_a = esi; fl_b = self.m.r32(0x7A0EF4);
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5A283B; continue; }
                pc = 0x5A281D;
                continue;
            }
            0x5A281D => {
                ecx = self.m.r32(0x8ACCD4);
                self.m.w32(edi, (ecx));
                pc = 0x5A2825;
                continue;
            }
            0x5A2825 => {
                ecx = esp.wrapping_add(0x28);
                self.m.w32(esp.wrapping_add(0x44), (0xFFFFFFFF));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A2836);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a0e90(&mut r) { self.gen_bt.push(0x5A2836); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A2790, 0x5A2836);
                pc = 0x5A2A1B;
                continue;
            }
            0x5A283B => {
                eax = self.m.r32(ebx);
                eax = self.m.r32(eax.wrapping_add(0x44));
                ecx = esp.wrapping_add(0x1C);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x18);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x20);
                ecx = ebx;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A2852);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5A2852); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A2790, 0x5A2852);
                eax = self.m.r32(eax);
                fl_a = self.m.r32(0x8ACCD4); fl_b = eax;
                if fl_a != fl_b { pc = 0x5A29B4; continue; }
                pc = 0x5A2860;
                continue;
            }
            0x5A2860 => {
                eax = self.m.r32(ebp.wrapping_add(0xC));
                fl_a = eax & eax; fl_b = 0;
                ebx = self.m.r32(ebp.wrapping_add(0x1C));
                if (fl_a as i32) >= 0 { pc = 0x5A2876; continue; }
                pc = 0x5A286A;
                continue;
            }
            0x5A286A => {
                fl_a = self.m.r32(ebp.wrapping_add(0x14)); fl_b = eax;
                { let v = (self.m.r32(ebp.wrapping_add(0x14)).wrapping_sub(eax)); self.m.w32(ebp.wrapping_add(0x14), v); }
                let addo = eax;
                ebx = ebx.wrapping_add(eax);
                fl_a = ebx; fl_b = addo;
                self.m.w32(ebp.wrapping_add(0x1C), (ebx));
                edx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5A2878;
                continue;
            }
            0x5A2876 => {
                edx = eax;
                pc = 0x5A2878;
                continue;
            }
            0x5A2878 => {
                fl_a = esi & esi; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x5A2884; continue; }
                pc = 0x5A287C;
                continue;
            }
            0x5A287C => {
                fl_a = self.m.r32(ebp.wrapping_add(0x18)); fl_b = esi;
                { let v = (self.m.r32(ebp.wrapping_add(0x18)).wrapping_sub(esi)); self.m.w32(ebp.wrapping_add(0x18), v); }
                let addo = esi;
                { let v = (self.m.r32(ebp.wrapping_add(0x20)).wrapping_add(esi)); self.m.w32(ebp.wrapping_add(0x20), v); }
                fl_a = self.m.r32(ebp.wrapping_add(0x20)); fl_b = addo;
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5A2884;
                continue;
            }
            0x5A2884 => {
                eax = self.m.r32(0x7A0EF0);
                ecx = edx.wrapping_add(ebx.wrapping_mul(1));
                fl_a = ecx; fl_b = eax;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5A2897; continue; }
                pc = 0x5A2890;
                continue;
            }
            0x5A2890 => {
                ebx = eax;
                fl_a = ebx; fl_b = edx;
                ebx = ebx.wrapping_sub(edx);
                self.m.w32(ebp.wrapping_add(0x1C), (ebx));
                pc = 0x5A2897;
                continue;
            }
            0x5A2897 => {
                ecx = self.m.r32(ebp.wrapping_add(0x20));
                let addo = esi;
                ecx = ecx.wrapping_add(esi);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = self.m.r32(0x7A0EF4);
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5A28AF; continue; }
                pc = 0x5A28A4;
                continue;
            }
            0x5A28A4 => {
                ecx = self.m.r32(0x7A0EF4);
                fl_a = ecx; fl_b = esi;
                ecx = ecx.wrapping_sub(esi);
                self.m.w32(ebp.wrapping_add(0x20), (ecx));
                pc = 0x5A28AF;
                continue;
            }
            0x5A28AF => {
                fl_a = ebx & ebx; fl_b = 0;
                ecx = self.m.r32(ebp.wrapping_add(0x20));
                if (fl_a as i32) <= 0 { pc = 0x5A29A7; continue; }
                pc = 0x5A28BA;
                continue;
            }
            0x5A28BA => {
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x5A29A7; continue; }
                pc = 0x5A28C2;
                continue;
            }
            0x5A28C2 => {
                eax = eax.wrapping_mul(esi);
                esi = self.m.r32(esp.wrapping_add(0x30));
                esi = esi.wrapping_mul(self.m.r32(ebp.wrapping_add(0x18)));
                let addo = self.m.r32(esp.wrapping_add(0x14));
                eax = eax.wrapping_add(self.m.r32(esp.wrapping_add(0x14)));
                fl_a = eax; fl_b = addo;
                let addo = self.m.r32(esp.wrapping_add(0x2C));
                esi = esi.wrapping_add(self.m.r32(esp.wrapping_add(0x2C)));
                fl_a = esi; fl_b = addo;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                let addo = self.m.r32(ebp.wrapping_add(0x14));
                esi = esi.wrapping_add(self.m.r32(ebp.wrapping_add(0x14)));
                fl_a = esi; fl_b = addo;
                fl_a = (((self.m.r8(ebp.wrapping_add(0x24)) as u32) & 2) & 0xFF); fl_b = 0;
                edi = eax;
                if fl_a == 0 { pc = 0x5A293E; continue; }
                pc = 0x5A28E2;
                continue;
            }
            0x5A28E2 => {
                ecx = self.m.r32(ebp.wrapping_add(8));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x20));
                { let v = 0x10; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x1C);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x18);
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A28F7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5A28F7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A2790, 0x5A28F7);
                eax = self.m.r32(ebp.wrapping_add(0x20));
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x5A2960; continue; }
                pc = 0x5A28FE;
                continue;
            }
            0x5A28FE => {
                self.m.w32(esp.wrapping_add(0x10), (eax));
                pc = 0x5A2902;
                continue;
            }
            0x5A2902 => {
                { /* RenderContext::DrawLandscape 0x5A2902..0x5A293C: [esp+0x10] rows of [ebp+0x1C] bytes from esi (pitch [esp+0x30]) to edi (pitch 0x7A0EF0), bytes equal to the key [esp+0x18] skipped */ let rows = self.m.r32(esp.wrapping_add(0x10)); let w = self.m.i32(ebp.wrapping_add(0x1C)); let key = self.m.r32(esp.wrapping_add(0x18)); let dpitch = self.m.r32(0x7A0EF0); let spitch = self.m.r32(esp.wrapping_add(0x30)); self.m.blit_key(edi, dpitch, esi, spitch, w, rows, key); edi = edi.wrapping_add(dpitch.wrapping_mul(rows)); esi = esi.wrapping_add(spitch.wrapping_mul(rows)); self.m.w32(esp.wrapping_add(0x10), 0); pc = 0x5A2960; continue; }
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ebx & ebx; fl_b = 0;
                edx = esi;
                if (fl_a as i32) <= 0 { pc = 0x5A292B; continue; }
                pc = 0x5A290A;
                continue;
            }
            0x5A290A => {
                pc = 0x5A2910;
                continue;
            }
            0x5A2910 => {
                ecx = (ecx & !0xFF) | (((self.m.r8(edx) as u32)) & 0xFF);
                ebx = (ecx & 0xFF);
                fl_a = ebx; fl_b = self.m.r32(esp.wrapping_add(0x18));
                if fl_a == fl_b { pc = 0x5A291E; continue; }
                pc = 0x5A291B;
                continue;
            }
            0x5A291B => {
                self.m.w8(eax.wrapping_add(edi.wrapping_mul(1)), ((ecx & 0xFF)) as u8);
                pc = 0x5A291E;
                continue;
            }
            0x5A291E => {
                ebx = self.m.r32(ebp.wrapping_add(0x1C));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax; fl_b = ebx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5A2910; continue; }
                pc = 0x5A292B;
                continue;
            }
            0x5A292B => {
                let addo = self.m.r32(0x7A0EF0);
                edi = edi.wrapping_add(self.m.r32(0x7A0EF0));
                fl_a = edi; fl_b = addo;
                let addo = self.m.r32(esp.wrapping_add(0x30));
                esi = esi.wrapping_add(self.m.r32(esp.wrapping_add(0x30)));
                fl_a = esi; fl_b = addo;
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x10)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(0x10), v); }
                if fl_a != fl_b { pc = 0x5A2902; continue; }
                pc = 0x5A293C;
                continue;
            }
            0x5A293C => {
                pc = 0x5A2960;
                continue;
            }
            0x5A293E => {
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x5A2960; continue; }
                pc = 0x5A2942;
                continue;
            }
            0x5A2942 => {
                self.m.w32(esp.wrapping_add(0x10), (ecx));
                pc = 0x5A2946;
                continue;
            }
            0x5A2946 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A294E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x5A294E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A2790, 0x5A294E);
                let addo = self.m.r32(esp.wrapping_add(0x28));
                edi = edi.wrapping_add(self.m.r32(esp.wrapping_add(0x28)));
                fl_a = edi; fl_b = addo;
                let addo = self.m.r32(esp.wrapping_add(0x3C));
                esi = esi.wrapping_add(self.m.r32(esp.wrapping_add(0x3C)));
                fl_a = esi; fl_b = addo;
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x10)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(0x10), v); }
                if fl_a != fl_b { pc = 0x5A2946; continue; }
                pc = 0x5A2960;
                continue;
            }
            0x5A2960 => {
                ecx = self.m.r32(esp.wrapping_add(0x20));
                edx = self.m.r32(esp.wrapping_add(0x14));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x48));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x1C);
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A2974);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5A2974); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A2790, 0x5A2974);
                ecx = self.m.r32(0x8ACCD4);
                esi = self.m.r32(esp.wrapping_add(0x24));
                self.m.w32(esi, (ecx));
                ecx = esp.wrapping_add(0x28);
                self.m.w32(esp.wrapping_add(0x44), (0xFFFFFFFF));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A2991);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a0e90(&mut r) { self.gen_bt.push(0x5A2991); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A2790, 0x5A2991);
                eax = esi;
                ecx = self.m.r32(esp.wrapping_add(0x3C));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x24);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5A29A7 => {
                edx = self.m.r32(0x8ACCD4);
                self.m.w32(edi, (edx));
                pc = 0x5A2825;
                continue;
            }
            0x5A29B4 => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x82E; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A29C4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_427180(&mut r) { self.gen_bt.push(0x5A29C4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A2790, 0x5A29C4);
                pc = 0x5A2825;
                continue;
            }
            0x5A29C9 => {
                ecx = self.m.r32(0x8ACE8C);
                eax = ecx;
                eax = eax & 0xF;
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_add(eax.wrapping_mul(2));
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                eax = eax.wrapping_mul(4).wrapping_add(0x8ACE98);
                self.m.w32(edi, (eax));
                self.m.w32(0x8ACE8C, (ecx));
                ecx = eax;
                self.m.w32(ecx, (0x82A));
                eax = self.m.r32(edi);
                self.m.w32(eax.wrapping_add(4), (edx));
                ecx = self.m.r32(edi);
                self.m.w32(ecx.wrapping_add(8), (edx));
                pc = 0x5A29FB;
                continue;
            }
            0x5A29FB => {
                self.m.w32(esp.wrapping_add(0x44), (0xFFFFFFFF));
                eax = self.m.r32(esp.wrapping_add(0x2C));
                fl_a = eax; fl_b = edx;
                if fl_a == fl_b { pc = 0x5A2A1B; continue; }
                pc = 0x5A2A0B;
                continue;
            }
            0x5A2A0B => {
                ecx = self.m.r32(esp.wrapping_add(0x28));
                esi = self.m.r32(ecx);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(8));
                edx = esp.wrapping_add(0x28);
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A2A1B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5A2A1B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A2790, 0x5A2A1B);
                pc = 0x5A2A1B;
                continue;
            }
            0x5A2A1B => {
                ecx = self.m.r32(esp.wrapping_add(0x3C));
                eax = edi;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x24);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5a2a40 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5a2a40(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5A2A40, 0);
        let mut pc = 0x5A2A40u32;
        loop {
            match pc {
            0x5A2A40 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x609F68; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esp; fl_b = 0x28;
                esp = esp.wrapping_sub(0x28);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(ebp.wrapping_add(8));
                eax = self.m.r32(edi.wrapping_add(8));
                ebx = self.m.r32(edi.wrapping_add(4));
                self.m.w32(esp.wrapping_add(0x18), (ecx));
                ecx = edi;
                esi = esp.wrapping_add(0x20);
                self.m.w32(esp.wrapping_add(0x10), (edx));
                self.m.w32(esp.wrapping_add(0x14), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A2A81);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a0e20(&mut r) { self.gen_bt.push(0x5A2A81); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A2A40, 0x5A2A81);
                eax = self.m.r32(esp.wrapping_add(0x2C));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5A2AB8; continue; }
                pc = 0x5A2A89;
                continue;
            }
            0x5A2A89 => {
                esi = self.m.r32(esp.wrapping_add(0x10));
                self.m.w32(esi, (eax));
                self.m.w32(esp.wrapping_add(0x3C), (0xFFFFFFFF));
                eax = self.m.r32(esp.wrapping_add(0x24));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5A2BBB; continue; }
                pc = 0x5A2AA3;
                continue;
            }
            0x5A2AA3 => {
                ecx = self.m.r32(esp.wrapping_add(0x20));
                edi = self.m.r32(ecx);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edi.wrapping_add(8));
                edx = esp.wrapping_add(0x1C);
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A2AB3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5A2AB3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A2A40, 0x5A2AB3);
                pc = 0x5A2BBB;
                continue;
            }
            0x5A2AB8 => {
                fl_a = (((self.m.r8(0x7A0EEC) as u32) & 7) & 0xFF); fl_b = 0;
                edx = self.m.r32(esp.wrapping_add(0x24));
                if fl_a != 0 { pc = 0x5A2B8B; continue; }
                pc = 0x5A2AC9;
                continue;
            }
            0x5A2AC9 => {
                fl_a = (((edx & 0xFF) & 7) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5A2B8B; continue; }
                pc = 0x5A2AD2;
                continue;
            }
            0x5A2AD2 => {
                eax = self.m.r32(0x7A0EF0);
                ecx = eax;
                ecx = ecx & 0x80000007;
                fl_a = ecx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x5A2AE6; continue; }
                pc = 0x5A2AE1;
                continue;
            }
            0x5A2AE1 => {
                ecx = ecx.wrapping_sub(1);
                fl_a = ecx; fl_b = 0;
                ecx = ecx | 0xFFFFFFF8;
                fl_a = ecx; fl_b = 0;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = 0;
                pc = 0x5A2AE6;
                continue;
            }
            0x5A2AE6 => {
                if (fl_a.wrapping_sub(fl_b) as u32) != 0 { pc = 0x5A2B8B; continue; }
                pc = 0x5A2AEC;
                continue;
            }
            0x5A2AEC => {
                fl_a = ebx; fl_b = 8;
                if fl_a == fl_b { pc = 0x5A2AFF; continue; }
                pc = 0x5A2AF1;
                continue;
            }
            0x5A2AF1 => {
                fl_a = ebx; fl_b = 0x20;
                if fl_a == fl_b { pc = 0x5A2AFF; continue; }
                pc = 0x5A2AF6;
                continue;
            }
            0x5A2AF6 => {
                fl_a = ebx; fl_b = 0x40;
                if fl_a != fl_b { pc = 0x5A2B8B; continue; }
                pc = 0x5A2AFF;
                continue;
            }
            0x5A2AFF => {
                edx = self.m.r32(ebp.wrapping_add(0xC));
                edi = self.m.r32(esp.wrapping_add(0x14));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                let addo = edx;
                edi = edi.wrapping_add(edx);
                fl_a = edi; fl_b = addo;
                fl_a = edx & edx; fl_b = 0;
                esi = edx;
                if (fl_a as i32) >= 0 { pc = 0x5A2B16; continue; }
                pc = 0x5A2B10;
                continue;
            }
            0x5A2B10 => {
                fl_a = 0; fl_b = edx;
                edx = 0u32.wrapping_sub(edx);
                ecx = edx;
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5A2B16;
                continue;
            }
            0x5A2B16 => {
                edx = self.m.r32(0x7A0EF4);
                fl_a = edi; fl_b = edx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5A2B22; continue; }
                pc = 0x5A2B20;
                continue;
            }
            0x5A2B20 => {
                edi = edx;
                pc = 0x5A2B22;
                continue;
            }
            0x5A2B22 => {
                fl_a = edi; fl_b = esi;
                edi = edi.wrapping_sub(esi);
                edx = edi;
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x5A2B6C; continue; }
                pc = 0x5A2B2A;
                continue;
            }
            0x5A2B2A => {
                eax = eax.wrapping_mul(esi);
                let addo = self.m.r32(0x7A0EEC);
                eax = eax.wrapping_add(self.m.r32(0x7A0EEC));
                fl_a = eax; fl_b = addo;
                fl_a = ebx; fl_b = 8;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a != fl_b { pc = 0x5A2B49; continue; }
                pc = 0x5A2B39;
                continue;
            }
            0x5A2B39 => {
                edx = self.m.r32(esp.wrapping_add(0x28));
                ecx = edx.wrapping_add(ecx.wrapping_mul(8));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A2B47);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a2d50(&mut r) { self.gen_bt.push(0x5A2B47); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A2A40, 0x5A2B47);
                pc = 0x5A2B6C;
                continue;
            }
            0x5A2B49 => {
                fl_a = ebx; fl_b = 0x20;
                if fl_a != fl_b { pc = 0x5A2B5E; continue; }
                pc = 0x5A2B4E;
                continue;
            }
            0x5A2B4E => {
                fl_c = ((ecx as u64) >> (32 - 5)) as u32 & 1;
                ecx = ecx.wrapping_shl(5 & 31);
                fl_a = ecx; fl_b = 0;
                let addo = self.m.r32(esp.wrapping_add(0x28));
                ecx = ecx.wrapping_add(self.m.r32(esp.wrapping_add(0x28)));
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A2B5C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a2e00(&mut r) { self.gen_bt.push(0x5A2B5C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A2A40, 0x5A2B5C);
                pc = 0x5A2B6C;
                continue;
            }
            0x5A2B5E => {
                ecx = ecx.wrapping_mul(ebx);
                let addo = self.m.r32(esp.wrapping_add(0x28));
                ecx = ecx.wrapping_add(self.m.r32(esp.wrapping_add(0x28)));
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A2B6C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a2ec0(&mut r) { self.gen_bt.push(0x5A2B6C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A2A40, 0x5A2B6C);
                pc = 0x5A2B6C;
                continue;
            }
            0x5A2B6C => {
                edx = self.m.r32(0x8ACCD4);
                esi = self.m.r32(esp.wrapping_add(0x10));
                ecx = esp.wrapping_add(0x20);
                self.m.w32(esi, (edx));
                self.m.w32(esp.wrapping_add(0x3C), (0xFFFFFFFF));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A2B89);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a0e90(&mut r) { self.gen_bt.push(0x5A2B89); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A2A40, 0x5A2B89);
                pc = 0x5A2BBB;
                continue;
            }
            0x5A2B8B => {
                fl_a = edx & edx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x3C), (0xFFFFFFFF));
                if fl_a == 0 { pc = 0x5A2BA7; continue; }
                pc = 0x5A2B97;
                continue;
            }
            0x5A2B97 => {
                ecx = self.m.r32(esp.wrapping_add(0x20));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(8));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x20);
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A2BA7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5A2BA7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A2A40, 0x5A2BA7);
                pc = 0x5A2BA7;
                continue;
            }
            0x5A2BA7 => {
                ecx = self.m.r32(ebp.wrapping_add(0xC));
                esi = self.m.r32(esp.wrapping_add(0x10));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A2BBB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a2080(&mut r) { self.gen_bt.push(0x5A2BBB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A2A40, 0x5A2BBB);
                pc = 0x5A2BBB;
                continue;
            }
            0x5A2BBB => {
                ecx = self.m.r32(esp.wrapping_add(0x34));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = esi;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5a2be0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5a2be0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5A2BE0, 0);
        let mut pc = 0x5A2BE0u32;
        loop {
            match pc {
            0x5A2BE0 => {
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0xC));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = edx;
                edx = self.m.r32(esp.wrapping_add(0xC));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x10);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A2BF6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5A2BF6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A2BE0, 0x5A2BF6);
                eax = self.m.r32(esp.wrapping_add(8));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5A2C04; continue; }
                pc = 0x5A2BFE;
                continue;
            }
            0x5A2BFE => {
                ecx = self.m.r32(esp.wrapping_add(0xC));
                self.m.w32(eax, (ecx));
                pc = 0x5A2C04;
                continue;
            }
            0x5A2C04 => {
                eax = esi;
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

    /// WA 0x5a2c10 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5a2c10(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5A2C10, 0);
        let mut pc = 0x5A2C10u32;
        loop {
            match pc {
            0x5A2C10 => {
                ecx = self.m.r32(0x8ACCD4);
                eax = edx;
                self.m.w32(eax, (ecx));
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5a2c20 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5a2c20(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5A2C20, 0);
        let mut pc = 0x5A2C20u32;
        loop {
            match pc {
            0x5A2C20 => {
                eax = edx;
                edx = self.m.r32(esp.wrapping_add(8));
                fl_a = edx & edx; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == 0 { pc = 0x5A2C30; continue; }
                pc = 0x5A2C2B;
                continue;
            }
            0x5A2C2B => {
                edi = self.m.r32(ecx.wrapping_add(4));
                self.m.w32(edx, (edi));
                pc = 0x5A2C30;
                continue;
            }
            0x5A2C30 => {
                edx = self.m.r32(esp.wrapping_add(8));
                fl_a = edx & edx; fl_b = 0;
                if fl_a == 0 { pc = 0x5A2C3D; continue; }
                pc = 0x5A2C38;
                continue;
            }
            0x5A2C38 => {
                edi = self.m.r32(ecx.wrapping_add(0xC));
                self.m.w32(edx, (edi));
                pc = 0x5A2C3D;
                continue;
            }
            0x5A2C3D => {
                fl_a = self.m.r32(ecx.wrapping_add(0xC)); fl_b = 0;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a != fl_b { pc = 0x5A2C7B; continue; }
                pc = 0x5A2C44;
                continue;
            }
            0x5A2C44 => {
                edx = self.m.r32(0x8ACE8C);
                ecx = edx;
                ecx = ecx & 0xF;
                fl_a = ecx; fl_b = 0;
                ecx = ecx.wrapping_add(ecx.wrapping_mul(2));
                ecx = ecx.wrapping_mul(4).wrapping_add(0x8ACE98);
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                self.m.w32(eax, (ecx));
                self.m.w32(0x8ACE8C, (edx));
                self.m.w32(ecx, (0x82A));
                self.m.w32(ecx.wrapping_add(4), (0));
                self.m.w32(ecx.wrapping_add(8), (0));
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5A2C7B => {
                edx = self.m.r32(0x8ACCD4);
                self.m.w32(eax, (edx));
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5a2c90 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5a2c90(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5A2C90, 0);
        let mut pc = 0x5A2C90u32;
        loop {
            match pc {
            0x5A2C90 => {
                eax = edx;
                edx = (edx & !0xFF) | (((self.m.r8(esp.wrapping_add(4)) as u32)) & 0xFF);
                self.m.w8(ecx.wrapping_add(0x10), ((edx & 0xFF)) as u8);
                ecx = self.m.r32(0x8ACCD4);
                self.m.w32(eax, (ecx));
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5a2cb0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5a2cb0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5A2CB0, 0);
        let mut pc = 0x5A2CB0u32;
        loop {
            match pc {
            0x5A2CB0 => {
                ecx = (self.m.r8(ecx.wrapping_add(0x10)) as u32);
                eax = edx;
                edx = self.m.r32(esp.wrapping_add(4));
                self.m.w32(edx, (ecx));
                ecx = self.m.r32(0x8ACCD4);
                self.m.w32(eax, (ecx));
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5a2cd0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5a2cd0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5A2CD0, 0);
        let mut pc = 0x5A2CD0u32;
        loop {
            match pc {
            0x5A2CD0 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                eax = self.m.r32(esi);
                eax = self.m.r32(eax.wrapping_add(0x18));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = edx;
                edx = esp.wrapping_add(0x10);
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A2CE4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5A2CE4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A2CD0, 0x5A2CE4);
                ebx = self.m.r32(esp.wrapping_add(0x18));
                ebp = self.m.r32(esp.wrapping_add(0x1C));
                ecx = ebx;
                ecx = ecx.wrapping_mul(ebp);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A2CF7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x5A2CF7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A2CD0, 0x5A2CF7);
                self.m.w32(esi.wrapping_add(0xC), (eax));
                self.m.w32(esi.wrapping_add(4), (ebx));
                self.m.w32(esi.wrapping_add(8), (ebp));
                edx = self.m.r32(0x8ACCD4);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                self.m.w32(edi, (edx));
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
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5a2d20 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5a2d20(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5A2D20, 0);
        let mut pc = 0x5A2D20u32;
        loop {
            match pc {
            0x5A2D20 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                eax = self.m.r32(esi.wrapping_add(0xC));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A2D2F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x5A2D2F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A2D20, 0x5A2D2F);
                eax = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esi.wrapping_add(0xC), (eax));
                self.m.w32(esi.wrapping_add(4), (eax));
                self.m.w32(esi.wrapping_add(8), (eax));
                ecx = self.m.r32(0x8ACCD4);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                self.m.w32(edi, (ecx));
                eax = edi;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

    /// WA 0x5a2d50 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5a2d50(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5A2D50, 0);
        let mut pc = 0x5A2D50u32;
        loop {
            match pc {
            0x5A2D50 => {
                ecx = self.m.r32(esp.wrapping_add(0xC));
                fl_a = esp; fl_b = 0xC;
                esp = esp.wrapping_sub(0xC);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x1C));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x1C));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(0x7A0EF0);
                edx = edi;
                ebx = edi;
                fl_c = (edx >> (3 - 1)) & 1;
                edx = (edx >> (3 & 31));
                fl_a = edx; fl_b = 0;
                ebx = ebx & 7;
                fl_a = ebx; fl_b = 0;
                fl_a = ecx & ecx; fl_b = 0;
                eax = esi;
                if fl_a == 0 { pc = 0x5A2DC5; continue; }
                pc = 0x5A2D79;
                continue;
            }
            0x5A2D79 => {
                self.m.w32(esp.wrapping_add(0x10), (ecx));
                pc = 0x5A2D80;
                continue;
            }
            0x5A2D80 => {
                ecx = self.m.r32(ebp);
                self.m.w32(esp.wrapping_add(0x14), (ecx));
                ecx = self.m.r32(ebp.wrapping_add(4));
                let addo = 8;
                ebp = ebp.wrapping_add(8);
                fl_a = ebp; fl_b = addo;
                fl_a = edx & edx; fl_b = 0;
                if fl_a == 0 { pc = 0x5A2DB8; continue; }
                pc = 0x5A2D91;
                continue;
            }
            0x5A2D91 => {
                esi = self.m.r32(esp.wrapping_add(0x14));
                self.m.w32(eax.wrapping_add(4), (ecx));
                self.m.w32(eax, (esi));
                ecx = edx.wrapping_mul(8).wrapping_sub(5);
                esi = eax;
                edi = eax.wrapping_add(8);
                fl_c = (ecx >> (2 - 1)) & 1;
                ecx = (ecx >> (2 & 31));
                fl_a = ecx; fl_b = 0;
                { let n = ecx.wrapping_mul(4); if edi != esi && edi.wrapping_sub(esi) < n { while ecx != 0 { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); ecx -= 1; } } else { self.m.copy(edi, esi, n); esi = esi.wrapping_add(n); edi = edi.wrapping_add(n); ecx = 0; } }
                esi = self.m.r32(esp.wrapping_add(0x20));
                edi = self.m.r32(0x7A0EF0);
                eax = eax.wrapping_add(edx.wrapping_mul(8));
                pc = 0x5A2DB8;
                continue;
            }
            0x5A2DB8 => {
                let addo = ebx;
                eax = eax.wrapping_add(ebx);
                fl_a = eax; fl_b = addo;
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x10)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(0x10), v); }
                if fl_a != fl_b { pc = 0x5A2D80; continue; }
                pc = 0x5A2DC1;
                continue;
            }
            0x5A2DC1 => {
                ecx = self.m.r32(esp.wrapping_add(0x28));
                pc = 0x5A2DC5;
                continue;
            }
            0x5A2DC5 => {
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x5A2DF6; continue; }
                pc = 0x5A2DC9;
                continue;
            }
            0x5A2DC9 => {
                edx = edi;
                fl_a = edx; fl_b = ebx;
                edx = edx.wrapping_sub(ebx);
                let addo = edx;
                esi = esi.wrapping_add(edx);
                fl_a = esi; fl_b = addo;
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x5A2DF6; continue; }
                pc = 0x5A2DD3;
                continue;
            }
            0x5A2DD3 => {
                self.m.w32(esp.wrapping_add(0x20), (ecx));
                pc = 0x5A2DD7;
                continue;
            }
            0x5A2DD7 => {
                ebp = self.m.r32(esp.wrapping_add(0x24));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A2DE3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x5A2DE3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A2D50, 0x5A2DE3);
                let addo = 8;
                ebp = ebp.wrapping_add(8);
                fl_a = ebp; fl_b = addo;
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                let addo = edi;
                esi = esi.wrapping_add(edi);
                fl_a = esi; fl_b = addo;
                fl_a = self.m.r32(esp.wrapping_add(0x20)); fl_b = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x20)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(0x20), v); }
                self.m.w32(esp.wrapping_add(0x24), (ebp));
                if fl_a != fl_b { pc = 0x5A2DD7; continue; }
                pc = 0x5A2DF6;
                continue;
            }
            0x5A2DF6 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5a2e00 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5a2e00(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5A2E00, 0);
        let mut pc = 0x5A2E00u32;
        loop {
            match pc {
            0x5A2E00 => {
                fl_a = esp; fl_b = 0x24;
                esp = esp.wrapping_sub(0x24);
                ecx = self.m.r32(esp.wrapping_add(0x30));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x30));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(0x7A0EF0);
                eax = esi;
                ebx = esi;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0x3C));
                fl_c = (eax >> (5 - 1)) & 1;
                eax = (eax >> (5 & 31));
                fl_a = eax; fl_b = 0;
                ebx = ebx & 0x1F;
                fl_a = ebx; fl_b = 0;
                fl_a = ecx & ecx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x38), (edi));
                edx = ebp;
                if fl_a == 0 { pc = 0x5A2E86; continue; }
                pc = 0x5A2E2D;
                continue;
            }
            0x5A2E2D => {
                self.m.w32(esp.wrapping_add(0x10), (ecx));
                pc = 0x5A2E31;
                continue;
            }
            0x5A2E31 => {
                esi = self.m.r32(esp.wrapping_add(0x38));
                let addo = 0x20;
                { let v = (self.m.r32(esp.wrapping_add(0x38)).wrapping_add(0x20)); self.m.w32(esp.wrapping_add(0x38), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x38)); fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                ecx = 8;
                edi = esp.wrapping_add(0x14);
                { let n = ecx.wrapping_mul(4); if edi != esi && edi.wrapping_sub(esi) < n { while ecx != 0 { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); ecx -= 1; } } else { self.m.copy(edi, esi, n); esi = esi.wrapping_add(n); edi = edi.wrapping_add(n); ecx = 0; } }
                if fl_a == 0 { pc = 0x5A2E6F; continue; }
                pc = 0x5A2E49;
                continue;
            }
            0x5A2E49 => {
                edi = edx;
                ecx = 8;
                esi = esp.wrapping_add(0x14);
                { let n = ecx.wrapping_mul(4); if edi != esi && edi.wrapping_sub(esi) < n { while ecx != 0 { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); ecx -= 1; } } else { self.m.copy(edi, esi, n); esi = esi.wrapping_add(n); edi = edi.wrapping_add(n); ecx = 0; } }
                ecx = eax;
                fl_c = ((ecx as u64) >> (32 - 5)) as u32 & 1;
                ecx = ecx.wrapping_shl(5 & 31);
                fl_a = ecx; fl_b = 0;
                fl_a = ecx; fl_b = 0x1D;
                ecx = ecx.wrapping_sub(0x1D);
                fl_c = (ecx >> (2 - 1)) & 1;
                ecx = (ecx >> (2 & 31));
                fl_a = ecx; fl_b = 0;
                esi = edx;
                edi = edx.wrapping_add(0x20);
                { let n = ecx.wrapping_mul(4); if edi != esi && edi.wrapping_sub(esi) < n { while ecx != 0 { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); ecx -= 1; } } else { self.m.copy(edi, esi, n); esi = esi.wrapping_add(n); edi = edi.wrapping_add(n); ecx = 0; } }
                ecx = eax;
                fl_c = ((ecx as u64) >> (32 - 5)) as u32 & 1;
                ecx = ecx.wrapping_shl(5 & 31);
                fl_a = ecx; fl_b = 0;
                let addo = ecx;
                edx = edx.wrapping_add(ecx);
                fl_a = edx; fl_b = addo;
                pc = 0x5A2E6F;
                continue;
            }
            0x5A2E6F => {
                let addo = ebx;
                edx = edx.wrapping_add(ebx);
                fl_a = edx; fl_b = addo;
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x10)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(0x10), v); }
                if fl_a != fl_b { pc = 0x5A2E31; continue; }
                pc = 0x5A2E78;
                continue;
            }
            0x5A2E78 => {
                ecx = self.m.r32(esp.wrapping_add(0x40));
                edi = self.m.r32(esp.wrapping_add(0x3C));
                esi = self.m.r32(0x7A0EF0);
                pc = 0x5A2E86;
                continue;
            }
            0x5A2E86 => {
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x5A2EAF; continue; }
                pc = 0x5A2E8A;
                continue;
            }
            0x5A2E8A => {
                edx = esi;
                fl_a = edx; fl_b = ebx;
                edx = edx.wrapping_sub(ebx);
                let addo = edx;
                ebp = ebp.wrapping_add(edx);
                fl_a = ebp; fl_b = addo;
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x5A2EAF; continue; }
                pc = 0x5A2E94;
                continue;
            }
            0x5A2E94 => {
                self.m.w32(esp.wrapping_add(0x40), (ecx));
                pc = 0x5A2E98;
                continue;
            }
            0x5A2E98 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A2EA0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x5A2EA0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A2E00, 0x5A2EA0);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                let addo = esi;
                ebp = ebp.wrapping_add(esi);
                fl_a = ebp; fl_b = addo;
                let addo = 0x20;
                edi = edi.wrapping_add(0x20);
                fl_a = edi; fl_b = addo;
                fl_a = self.m.r32(esp.wrapping_add(0x40)); fl_b = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x40)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(0x40), v); }
                if fl_a != fl_b { pc = 0x5A2E98; continue; }
                pc = 0x5A2EAF;
                continue;
            }
            0x5A2EAF => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x24;
                esp = esp.wrapping_add(0x24);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5a2ec0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5a2ec0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5A2EC0, 0);
        let mut pc = 0x5A2EC0u32;
        loop {
            match pc {
            0x5A2EC0 => {
                fl_a = esp; fl_b = 0x44;
                esp = esp.wrapping_sub(0x44);
                ecx = self.m.r32(esp.wrapping_add(0x50));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x50));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(0x7A0EF0);
                eax = esi;
                ebx = esi;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0x5C));
                fl_c = (eax >> (6 - 1)) & 1;
                eax = (eax >> (6 & 31));
                fl_a = eax; fl_b = 0;
                ebx = ebx & 0x3F;
                fl_a = ebx; fl_b = 0;
                fl_a = ecx & ecx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x58), (edi));
                edx = ebp;
                if fl_a == 0 { pc = 0x5A2F46; continue; }
                pc = 0x5A2EED;
                continue;
            }
            0x5A2EED => {
                self.m.w32(esp.wrapping_add(0x10), (ecx));
                pc = 0x5A2EF1;
                continue;
            }
            0x5A2EF1 => {
                esi = self.m.r32(esp.wrapping_add(0x58));
                let addo = 0x40;
                { let v = (self.m.r32(esp.wrapping_add(0x58)).wrapping_add(0x40)); self.m.w32(esp.wrapping_add(0x58), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x58)); fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                ecx = 0x10;
                edi = esp.wrapping_add(0x14);
                { let n = ecx.wrapping_mul(4); if edi != esi && edi.wrapping_sub(esi) < n { while ecx != 0 { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); ecx -= 1; } } else { self.m.copy(edi, esi, n); esi = esi.wrapping_add(n); edi = edi.wrapping_add(n); ecx = 0; } }
                if fl_a == 0 { pc = 0x5A2F2F; continue; }
                pc = 0x5A2F09;
                continue;
            }
            0x5A2F09 => {
                edi = edx;
                ecx = 0x10;
                esi = esp.wrapping_add(0x14);
                { let n = ecx.wrapping_mul(4); if edi != esi && edi.wrapping_sub(esi) < n { while ecx != 0 { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); ecx -= 1; } } else { self.m.copy(edi, esi, n); esi = esi.wrapping_add(n); edi = edi.wrapping_add(n); ecx = 0; } }
                ecx = eax;
                fl_c = ((ecx as u64) >> (32 - 6)) as u32 & 1;
                ecx = ecx.wrapping_shl(6 & 31);
                fl_a = ecx; fl_b = 0;
                fl_a = ecx; fl_b = 0x3D;
                ecx = ecx.wrapping_sub(0x3D);
                fl_c = (ecx >> (2 - 1)) & 1;
                ecx = (ecx >> (2 & 31));
                fl_a = ecx; fl_b = 0;
                esi = edx;
                edi = edx.wrapping_add(0x40);
                { let n = ecx.wrapping_mul(4); if edi != esi && edi.wrapping_sub(esi) < n { while ecx != 0 { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); ecx -= 1; } } else { self.m.copy(edi, esi, n); esi = esi.wrapping_add(n); edi = edi.wrapping_add(n); ecx = 0; } }
                ecx = eax;
                fl_c = ((ecx as u64) >> (32 - 6)) as u32 & 1;
                ecx = ecx.wrapping_shl(6 & 31);
                fl_a = ecx; fl_b = 0;
                let addo = ecx;
                edx = edx.wrapping_add(ecx);
                fl_a = edx; fl_b = addo;
                pc = 0x5A2F2F;
                continue;
            }
            0x5A2F2F => {
                let addo = ebx;
                edx = edx.wrapping_add(ebx);
                fl_a = edx; fl_b = addo;
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x10)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(0x10), v); }
                if fl_a != fl_b { pc = 0x5A2EF1; continue; }
                pc = 0x5A2F38;
                continue;
            }
            0x5A2F38 => {
                ecx = self.m.r32(esp.wrapping_add(0x60));
                edi = self.m.r32(esp.wrapping_add(0x5C));
                esi = self.m.r32(0x7A0EF0);
                pc = 0x5A2F46;
                continue;
            }
            0x5A2F46 => {
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x5A2F6F; continue; }
                pc = 0x5A2F4A;
                continue;
            }
            0x5A2F4A => {
                edx = esi;
                fl_a = edx; fl_b = ebx;
                edx = edx.wrapping_sub(ebx);
                let addo = edx;
                ebp = ebp.wrapping_add(edx);
                fl_a = ebp; fl_b = addo;
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x5A2F6F; continue; }
                pc = 0x5A2F54;
                continue;
            }
            0x5A2F54 => {
                self.m.w32(esp.wrapping_add(0x60), (ecx));
                pc = 0x5A2F58;
                continue;
            }
            0x5A2F58 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A2F60);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x5A2F60); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5A2EC0, 0x5A2F60);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                let addo = esi;
                ebp = ebp.wrapping_add(esi);
                fl_a = ebp; fl_b = addo;
                let addo = 0x40;
                edi = edi.wrapping_add(0x40);
                fl_a = edi; fl_b = addo;
                fl_a = self.m.r32(esp.wrapping_add(0x60)); fl_b = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x60)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(0x60), v); }
                if fl_a != fl_b { pc = 0x5A2F58; continue; }
                pc = 0x5A2F6F;
                continue;
            }
            0x5A2F6F => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x44;
                esp = esp.wrapping_add(0x44);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

}
