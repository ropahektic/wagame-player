//! Part of wagen.rs (generated: do not edit).

use crate::wa::call::Regs;
use crate::wa::{Gap, Wa};

impl Wa {
    /// WA 0x50c7e0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_50c7e0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x50C7E0, 0);
        let mut pc = 0x50C7E0u32;
        loop {
            match pc {
            0x50C7E0 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50C7E8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_50cc40(&mut r) { self.gen_bt.push(0x50C7E8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50C7E0, 0x50C7E8);
                fl_a = (((self.m.r8(esp.wrapping_add(8)) as u32) & 1) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x50C7F8; continue; }
                pc = 0x50C7EF;
                continue;
            }
            0x50C7EF => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50C7F5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x50C7F5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50C7E0, 0x50C7F5);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x50C7F8;
                continue;
            }
            0x50C7F8 => {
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

    /// WA 0x50c800 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_50c800(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x50C800, 0);
        let mut pc = 0x50C800u32;
        loop {
            match pc {
            0x50C800 => {
                eax = 0;
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60B728; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x14));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x14));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50C827);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ff080(&mut r) { self.gen_bt.push(0x50C827); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50C800, 0x50C827);
                self.m.w32(esp.wrapping_add(0x10), (0));
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                self.m.w32(ebx, (0x6644C8));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 0xFFFFFFFF;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x50C854; continue; }
                pc = 0x50C844;
                continue;
            }
            0x50C844 => {
                eax = self.m.r32(ebx.wrapping_add(0x44));
                fl_a = eax; fl_b = 0x84;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x50C854; continue; }
                pc = 0x50C84E;
                continue;
            }
            0x50C84E => {
                let addo = 0xFFFFFFFE;
                eax = eax.wrapping_add(0xFFFFFFFE);
                fl_a = eax; fl_b = addo;
                self.m.w32(ebx.wrapping_add(0x44), (eax));
                pc = 0x50C854;
                continue;
            }
            0x50C854 => {
                let addo = 1;
                { let v = (self.m.r32(edi.wrapping_add(0xC)).wrapping_add(1)); self.m.w32(edi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(edi.wrapping_add(0xC)); fl_b = addo;
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                eax = self.m.r32(edi.wrapping_add(0xC));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                ecx = self.m.r32(edx.wrapping_add(0xD778));
                let addo = 3;
                eax = eax.wrapping_add(3);
                fl_a = eax; fl_b = addo;
                eax = eax & 0xFFFFFFFC;
                fl_a = eax; fl_b = 0;
                fl_a = ecx; fl_b = 0x1E;
                edx = ebx.wrapping_add(0xFC);
                self.m.w32(edi.wrapping_add(0xC), (eax));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x50C975; continue; }
                pc = 0x50C87F;
                continue;
            }
            0x50C87F => {
                fl_a = ecx; fl_b = 0xFFFFFFFF;
                ecx = self.m.r32(edi);
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x50C95B; continue; }
                pc = 0x50C88A;
                continue;
            }
            0x50C88A => {
                { let v = 0x54; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50C895);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x50C895); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50C800, 0x50C895);
                let addo = 0x54;
                { let v = (self.m.r32(edi.wrapping_add(0xC)).wrapping_add(0x54)); self.m.w32(edi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(edi.wrapping_add(0xC)); fl_b = addo;
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                eax = self.m.r32(edi.wrapping_add(0xC));
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 0xFFFFFFFE;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x50C8C8; continue; }
                pc = 0x50C8AE;
                continue;
            }
            0x50C8AE => {
                ecx = self.m.r32(edi);
                let addo = 3;
                eax = eax.wrapping_add(3);
                fl_a = eax; fl_b = addo;
                eax = eax & 0xFFFFFFFC;
                fl_a = eax; fl_b = 0;
                self.m.w32(edi.wrapping_add(0xC), (eax));
                edx = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(1)));
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                self.m.w32(ebx.wrapping_add(0x150), (edx));
                let addo = 4;
                { let v = (self.m.r32(edi.wrapping_add(0xC)).wrapping_add(4)); self.m.w32(edi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(edi.wrapping_add(0xC)); fl_b = addo;
                pc = 0x50C8C8;
                continue;
            }
            0x50C8C8 => {
                eax = self.m.r32(edi.wrapping_add(0xC));
                ecx = self.m.r32(edi);
                let addo = 3;
                eax = eax.wrapping_add(3);
                fl_a = eax; fl_b = addo;
                eax = eax & 0xFFFFFFFC;
                fl_a = eax; fl_b = 0;
                { let v = 0x50; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ebx.wrapping_add(0x154);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(edi.wrapping_add(0xC), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50C8E7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x50C8E7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50C800, 0x50C8E7);
                eax = self.m.r32(edi.wrapping_add(0xC));
                ecx = self.m.r32(edi);
                let addo = 0x53;
                eax = eax.wrapping_add(0x53);
                fl_a = eax; fl_b = addo;
                eax = eax & 0xFFFFFFFC;
                fl_a = eax; fl_b = 0;
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                eax = eax & 0xFFFFFFFC;
                fl_a = eax; fl_b = 0;
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                self.m.w32(edi.wrapping_add(0xC), (eax));
                edx = self.m.r32(ecx);
                self.m.w32(ebx.wrapping_add(0x3C4), (edx));
                eax = self.m.r32(edi.wrapping_add(0xC));
                ecx = self.m.r32(edi);
                let addo = 7;
                eax = eax.wrapping_add(7);
                fl_a = eax; fl_b = addo;
                eax = eax & 0xFFFFFFFC;
                fl_a = eax; fl_b = 0;
                { let v = 0x68; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ebx.wrapping_add(0x1A4);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(edi.wrapping_add(0xC), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50C924);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x50C924); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50C800, 0x50C924);
                eax = self.m.r32(edi.wrapping_add(0xC));
                ecx = self.m.r32(edi);
                let addo = 0x6B;
                eax = eax.wrapping_add(0x6B);
                fl_a = eax; fl_b = addo;
                eax = eax & 0xFFFFFFFC;
                fl_a = eax; fl_b = 0;
                let addo = 0xC;
                eax = eax.wrapping_add(0xC);
                fl_a = eax; fl_b = addo;
                eax = eax & 0xFFFFFFFC;
                fl_a = eax; fl_b = 0;
                { let v = 0x118; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ebx.wrapping_add(0x20C);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(edi.wrapping_add(0xC), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50C94C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x50C94C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50C800, 0x50C94C);
                let addo = 0x24;
                esp = esp.wrapping_add(0x24);
                fl_a = esp; fl_b = addo;
                let addo = 0x118;
                { let v = (self.m.r32(edi.wrapping_add(0xC)).wrapping_add(0x118)); self.m.w32(edi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(edi.wrapping_add(0xC)); fl_b = addo;
                pc = 0x50C9F3;
                continue;
            }
            0x50C95B => {
                { let v = 0x228; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50C969);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x50C969); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50C800, 0x50C969);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                let addo = 0x228;
                { let v = (self.m.r32(edi.wrapping_add(0xC)).wrapping_add(0x228)); self.m.w32(edi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(edi.wrapping_add(0xC)); fl_b = addo;
                pc = 0x50C9F3;
                continue;
            }
            0x50C975 => {
                fl_a = ecx; fl_b = 0x34;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x50C996; continue; }
                pc = 0x50C97A;
                continue;
            }
            0x50C97A => {
                ecx = self.m.r32(edi);
                { let v = 0x23C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50C98A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x50C98A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50C800, 0x50C98A);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                let addo = 0x23C;
                { let v = (self.m.r32(edi.wrapping_add(0xC)).wrapping_add(0x23C)); self.m.w32(edi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(edi.wrapping_add(0xC)); fl_b = addo;
                pc = 0x50C9F3;
                continue;
            }
            0x50C996 => {
                fl_a = ecx; fl_b = 0x5D;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x50C9B7; continue; }
                pc = 0x50C99B;
                continue;
            }
            0x50C99B => {
                ecx = self.m.r32(edi);
                { let v = 0x240; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50C9AB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x50C9AB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50C800, 0x50C9AB);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                let addo = 0x240;
                { let v = (self.m.r32(edi.wrapping_add(0xC)).wrapping_add(0x240)); self.m.w32(edi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(edi.wrapping_add(0xC)); fl_b = addo;
                pc = 0x50C9F3;
                continue;
            }
            0x50C9B7 => {
                fl_a = ecx; fl_b = 0x188;
                ecx = self.m.r32(edi);
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x50C9DB; continue; }
                pc = 0x50C9C1;
                continue;
            }
            0x50C9C1 => {
                { let v = 0x244; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50C9CF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x50C9CF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50C800, 0x50C9CF);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                let addo = 0x244;
                { let v = (self.m.r32(edi.wrapping_add(0xC)).wrapping_add(0x244)); self.m.w32(edi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(edi.wrapping_add(0xC)); fl_b = addo;
                pc = 0x50C9F3;
                continue;
            }
            0x50C9DB => {
                { let v = 0x248; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50C9E9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x50C9E9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50C800, 0x50C9E9);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                let addo = 0x248;
                { let v = (self.m.r32(edi.wrapping_add(0xC)).wrapping_add(0x248)); self.m.w32(edi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(edi.wrapping_add(0xC)); fl_b = addo;
                pc = 0x50C9F3;
                continue;
            }
            0x50C9F3 => {
                { let v = 0x184; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50C9FD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x50C9FD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50C800, 0x50C9FD);
                { let v = 0x164; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50CA0C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x50CA0C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50C800, 0x50CA0C);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x50CA1D; continue; }
                pc = 0x50CA13;
                continue;
            }
            0x50CA13 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50CA1B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f5460(&mut r) { self.gen_bt.push(0x50CA1B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50C800, 0x50CA1B);
                pc = 0x50CA1F;
                continue;
            }
            0x50CA1D => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x50CA1F;
                continue;
            }
            0x50CA1F => {
                self.m.w32(ebx.wrapping_add(0x368), (eax));
                eax = self.m.r32(ebx.wrapping_add(0x170));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x50CA46; continue; }
                pc = 0x50CA2F;
                continue;
            }
            0x50CA2F => {
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                eax = eax.wrapping_mul(0x1D0);
                let addo = self.m.r32(ecx.wrapping_add(0x510));
                eax = eax.wrapping_add(self.m.r32(ecx.wrapping_add(0x510)));
                fl_a = eax; fl_b = addo;
                self.m.w32(ebx.wrapping_add(0x36C), (eax));
                pc = 0x50CA50;
                continue;
            }
            0x50CA46 => {
                self.m.w32(ebx.wrapping_add(0x36C), (0));
                pc = 0x50CA50;
                continue;
            }
            0x50CA50 => {
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50CA57);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_50cf10(&mut r) { self.gen_bt.push(0x50CA57); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50C800, 0x50CA57);
                eax = self.m.r32(edi.wrapping_add(0x20));
                ecx = self.m.r32(edi.wrapping_add(0x14));
                let addo = 3;
                eax = eax.wrapping_add(3);
                fl_a = eax; fl_b = addo;
                eax = eax & 0xFFFFFFFC;
                fl_a = eax; fl_b = 0;
                self.m.w32(edi.wrapping_add(0x20), (eax));
                edx = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(1)));
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                self.m.w32(ebx.wrapping_add(0x344), (edx));
                eax = self.m.r32(ecx.wrapping_add(4));
                self.m.w32(ebx.wrapping_add(0x348), (eax));
                ecx = self.m.r32(ecx.wrapping_add(8));
                self.m.w32(ebx.wrapping_add(0x34C), (ecx));
                ecx = self.m.r32(esp.wrapping_add(8));
                let addo = 0xC;
                { let v = (self.m.r32(edi.wrapping_add(0x20)).wrapping_add(0xC)); self.m.w32(edi.wrapping_add(0x20), v); }
                fl_a = self.m.r32(edi.wrapping_add(0x20)); fl_b = addo;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = ebx;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x50caa0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_50caa0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x50CAA0, 0);
        let mut pc = 0x50CAA0u32;
        loop {
            match pc {
            0x50CAA0 => {
                fl_a = esp; fl_b = 0xC;
                esp = esp.wrapping_sub(0xC);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = ecx;
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 0xFFFFFFFF;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x50CAD9; continue; }
                pc = 0x50CAB7;
                continue;
            }
            0x50CAB7 => {
                eax = self.m.r32(ebx.wrapping_add(0x44));
                fl_a = eax; fl_b = 0x82;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x50CAD9; continue; }
                pc = 0x50CAC1;
                continue;
            }
            0x50CAC1 => {
                esi = self.m.r32(esp.wrapping_add(0x1C));
                let addo = 2;
                eax = eax.wrapping_add(2);
                fl_a = eax; fl_b = addo;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                self.m.w32(ebx.wrapping_add(0x44), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50CAD3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ff1c0(&mut r) { self.gen_bt.push(0x50CAD3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50CAA0, 0x50CAD3);
                let addo = 0xFFFFFFFE;
                { let v = (self.m.r32(ebx.wrapping_add(0x44)).wrapping_add(0xFFFFFFFE)); self.m.w32(ebx.wrapping_add(0x44), v); }
                fl_a = self.m.r32(ebx.wrapping_add(0x44)); fl_b = addo;
                pc = 0x50CAE5;
                continue;
            }
            0x50CAD9 => {
                esi = self.m.r32(esp.wrapping_add(0x1C));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50CAE5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ff1c0(&mut r) { self.gen_bt.push(0x50CAE5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50CAA0, 0x50CAE5);
                pc = 0x50CAE5;
                continue;
            }
            0x50CAE5 => {
                eax = self.m.r32(esi.wrapping_add(0xC));
                edx = self.m.r32(esi);
                self.m.w8(edx.wrapping_add(eax.wrapping_mul(1)), (0x12) as u8);
                let addo = 1;
                { let v = (self.m.r32(esi.wrapping_add(0xC)).wrapping_add(1)); self.m.w32(esi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0xC));
                self.m.w32(esi.wrapping_add(8), (eax));
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                eax = self.m.r32(edx.wrapping_add(0xD778));
                fl_a = eax; fl_b = 0x1E;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x50CBC1; continue; }
                pc = 0x50CB0D;
                continue;
            }
            0x50CB0D => {
                fl_a = eax; fl_b = 0xFFFFFFFF;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x50CBB3; continue; }
                pc = 0x50CB16;
                continue;
            }
            0x50CB16 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                self.m.w32(esp.wrapping_add(0xC), (eax));
                self.m.w32(esp.wrapping_add(0x10), (eax));
                self.m.w32(esp.wrapping_add(0x14), (eax));
                eax = ebx.wrapping_add(0xFC);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0x54;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50CB39);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460f0(&mut r) { self.gen_bt.push(0x50CB39); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50CAA0, 0x50CB39);
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 0xFFFFFFFE;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x50CB59; continue; }
                pc = 0x50CB48;
                continue;
            }
            0x50CB48 => {
                eax = ebx.wrapping_add(0x150);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 4;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50CB59);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460f0(&mut r) { self.gen_bt.push(0x50CB59); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50CAA0, 0x50CB59);
                pc = 0x50CB59;
                continue;
            }
            0x50CB59 => {
                ecx = ebx.wrapping_add(0x154);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0x50;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50CB6A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460f0(&mut r) { self.gen_bt.push(0x50CB6A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50CAA0, 0x50CB6A);
                edx = esp.wrapping_add(0x1C);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 4;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50CB79);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460f0(&mut r) { self.gen_bt.push(0x50CB79); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50CAA0, 0x50CB79);
                eax = ebx.wrapping_add(0x3C4);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50CB85);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460f0(&mut r) { self.gen_bt.push(0x50CB85); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50CAA0, 0x50CB85);
                ecx = ebx.wrapping_add(0x1A4);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0x68;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50CB96);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460f0(&mut r) { self.gen_bt.push(0x50CB96); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50CAA0, 0x50CB96);
                edx = esp.wrapping_add(0xC);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0xC;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50CBA5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460f0(&mut r) { self.gen_bt.push(0x50CBA5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50CAA0, 0x50CBA5);
                eax = ebx.wrapping_add(0x20C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0x118;
                pc = 0x50CC01;
                continue;
            }
            0x50CBB3 => {
                ecx = ebx.wrapping_add(0xFC);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0x228;
                pc = 0x50CC01;
                continue;
            }
            0x50CBC1 => {
                fl_a = eax; fl_b = 0x34;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x50CBCD; continue; }
                pc = 0x50CBC6;
                continue;
            }
            0x50CBC6 => {
                edi = 0x23C;
                pc = 0x50CBFA;
                continue;
            }
            0x50CBCD => {
                fl_a = eax; fl_b = 0x5D;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x50CBE0; continue; }
                pc = 0x50CBD2;
                continue;
            }
            0x50CBD2 => {
                eax = ebx.wrapping_add(0xFC);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0x240;
                pc = 0x50CC01;
                continue;
            }
            0x50CBE0 => {
                fl_a = eax; fl_b = 0x188;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x50CBF5; continue; }
                pc = 0x50CBE7;
                continue;
            }
            0x50CBE7 => {
                ecx = ebx.wrapping_add(0xFC);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0x244;
                pc = 0x50CC01;
                continue;
            }
            0x50CBF5 => {
                edi = 0x248;
                pc = 0x50CBFA;
                continue;
            }
            0x50CBFA => {
                edx = ebx.wrapping_add(0xFC);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x50CC01;
                continue;
            }
            0x50CC01 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50CC06);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460f0(&mut r) { self.gen_bt.push(0x50CC06); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50CAA0, 0x50CC06);
                ecx = self.m.r32(ebx.wrapping_add(0x368));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50CC13);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50CC13); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50CAA0, 0x50CC13);
                let addo = 0x344;
                ebx = ebx.wrapping_add(0x344);
                fl_a = ebx; fl_b = addo;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x14;
                esi = esi.wrapping_add(0x14);
                fl_a = esi; fl_b = addo;
                edi = 0xC;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50CC27);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460f0(&mut r) { self.gen_bt.push(0x50CC27); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50CAA0, 0x50CC27);
                eax = edi.wrapping_sub(0xB);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x50cc40 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_50cc40(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x50CC40, 0);
        let mut pc = 0x50CC40u32;
        loop {
            match pc {
            0x50CC40 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60AC98; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                self.m.w32(esp.wrapping_add(8), (esi));
                self.m.w32(esi, (0x6644C8));
                ebx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (ebx));
                eax = self.m.r32(esi.wrapping_add(0x158));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x2C));
                let addo = 0x600;
                eax = eax.wrapping_add(0x600);
                fl_a = eax; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50CC7E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541860(&mut r) { self.gen_bt.push(0x50CC7E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50CC40, 0x50CC7E);
                eax = self.m.r32(esi.wrapping_add(0xFC));
                ecx = self.m.r32(esi.wrapping_add(0x100));
                eax = eax.wrapping_mul(0x51C);
                edx = self.m.r32(esi.wrapping_add(0x2C));
                ecx = ecx.wrapping_mul(0x9C);
                let addo = 0x4628;
                edx = edx.wrapping_add(0x4628);
                fl_a = edx; fl_b = addo;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                self.m.w32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x500), (ebx));
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50CCAF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_514e00(&mut r) { self.gen_bt.push(0x50CCAF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50CC40, 0x50CCAF);
                fl_a = self.m.r32(esi.wrapping_add(0x13C)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x50CCC1; continue; }
                pc = 0x50CCB7;
                continue;
            }
            0x50CCB7 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                let addo = 0xFFFFFFFF;
                { let v = (self.m.r32(eax.wrapping_add(0x7374)).wrapping_add(0xFFFFFFFF)); self.m.w32(eax.wrapping_add(0x7374), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x7374)); fl_b = addo;
                pc = 0x50CCC1;
                continue;
            }
            0x50CCC1 => {
                ecx = self.m.r32(esi.wrapping_add(0x368));
                fl_a = ecx; fl_b = ebx;
                if fl_a == fl_b { pc = 0x50CCD4; continue; }
                pc = 0x50CCCB;
                continue;
            }
            0x50CCCB => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(4));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50CCD4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50CCD4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50CC40, 0x50CCD4);
                pc = 0x50CCD4;
                continue;
            }
            0x50CCD4 => {
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                fl_a = self.m.r32(ecx.wrapping_add(0x7EF8)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x50CE3A; continue; }
                pc = 0x50CCE3;
                continue;
            }
            0x50CCE3 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esi.wrapping_add(0x350));
                fl_a = edi; fl_b = ebx;
                if fl_a == fl_b { pc = 0x50CD17; continue; }
                pc = 0x50CCEE;
                continue;
            }
            0x50CCEE => {
                ecx = self.m.r32(edi.wrapping_add(0xC));
                fl_a = ecx; fl_b = ebx;
                if fl_a == fl_b { pc = 0x50CCFE; continue; }
                pc = 0x50CCF5;
                continue;
            }
            0x50CCF5 => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50CCFE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50CCFE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50CC40, 0x50CCFE);
                pc = 0x50CCFE;
                continue;
            }
            0x50CCFE => {
                ecx = self.m.r32(edi.wrapping_add(0x10));
                fl_a = ecx; fl_b = ebx;
                if fl_a == fl_b { pc = 0x50CD0E; continue; }
                pc = 0x50CD05;
                continue;
            }
            0x50CD05 => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50CD0E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50CD0E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50CC40, 0x50CD0E);
                pc = 0x50CD0E;
                continue;
            }
            0x50CD0E => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50CD14);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x50CD14); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50CC40, 0x50CD14);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x50CD17;
                continue;
            }
            0x50CD17 => {
                edi = self.m.r32(esi.wrapping_add(0x354));
                fl_a = edi; fl_b = ebx;
                if fl_a == fl_b { pc = 0x50CD4A; continue; }
                pc = 0x50CD21;
                continue;
            }
            0x50CD21 => {
                ecx = self.m.r32(edi.wrapping_add(0xC));
                fl_a = ecx; fl_b = ebx;
                if fl_a == fl_b { pc = 0x50CD31; continue; }
                pc = 0x50CD28;
                continue;
            }
            0x50CD28 => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50CD31);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50CD31); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50CC40, 0x50CD31);
                pc = 0x50CD31;
                continue;
            }
            0x50CD31 => {
                ecx = self.m.r32(edi.wrapping_add(0x10));
                fl_a = ecx; fl_b = ebx;
                if fl_a == fl_b { pc = 0x50CD41; continue; }
                pc = 0x50CD38;
                continue;
            }
            0x50CD38 => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50CD41);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50CD41); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50CC40, 0x50CD41);
                pc = 0x50CD41;
                continue;
            }
            0x50CD41 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50CD47);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x50CD47); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50CC40, 0x50CD47);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x50CD4A;
                continue;
            }
            0x50CD4A => {
                edi = self.m.r32(esi.wrapping_add(0x358));
                fl_a = edi; fl_b = ebx;
                if fl_a == fl_b { pc = 0x50CD7D; continue; }
                pc = 0x50CD54;
                continue;
            }
            0x50CD54 => {
                ecx = self.m.r32(edi.wrapping_add(0xC));
                fl_a = ecx; fl_b = ebx;
                if fl_a == fl_b { pc = 0x50CD64; continue; }
                pc = 0x50CD5B;
                continue;
            }
            0x50CD5B => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50CD64);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50CD64); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50CC40, 0x50CD64);
                pc = 0x50CD64;
                continue;
            }
            0x50CD64 => {
                ecx = self.m.r32(edi.wrapping_add(0x10));
                fl_a = ecx; fl_b = ebx;
                if fl_a == fl_b { pc = 0x50CD74; continue; }
                pc = 0x50CD6B;
                continue;
            }
            0x50CD6B => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50CD74);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50CD74); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50CC40, 0x50CD74);
                pc = 0x50CD74;
                continue;
            }
            0x50CD74 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50CD7A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x50CD7A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50CC40, 0x50CD7A);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x50CD7D;
                continue;
            }
            0x50CD7D => {
                edi = self.m.r32(esi.wrapping_add(0x35C));
                fl_a = edi; fl_b = ebx;
                if fl_a == fl_b { pc = 0x50CDB0; continue; }
                pc = 0x50CD87;
                continue;
            }
            0x50CD87 => {
                ecx = self.m.r32(edi.wrapping_add(0xC));
                fl_a = ecx; fl_b = ebx;
                if fl_a == fl_b { pc = 0x50CD97; continue; }
                pc = 0x50CD8E;
                continue;
            }
            0x50CD8E => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50CD97);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50CD97); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50CC40, 0x50CD97);
                pc = 0x50CD97;
                continue;
            }
            0x50CD97 => {
                ecx = self.m.r32(edi.wrapping_add(0x10));
                fl_a = ecx; fl_b = ebx;
                if fl_a == fl_b { pc = 0x50CDA7; continue; }
                pc = 0x50CD9E;
                continue;
            }
            0x50CD9E => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50CDA7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50CDA7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50CC40, 0x50CDA7);
                pc = 0x50CDA7;
                continue;
            }
            0x50CDA7 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50CDAD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x50CDAD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50CC40, 0x50CDAD);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x50CDB0;
                continue;
            }
            0x50CDB0 => {
                edi = self.m.r32(esi.wrapping_add(0x360));
                fl_a = edi; fl_b = ebx;
                if fl_a == fl_b { pc = 0x50CDE3; continue; }
                pc = 0x50CDBA;
                continue;
            }
            0x50CDBA => {
                ecx = self.m.r32(edi.wrapping_add(0xC));
                fl_a = ecx; fl_b = ebx;
                if fl_a == fl_b { pc = 0x50CDCA; continue; }
                pc = 0x50CDC1;
                continue;
            }
            0x50CDC1 => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50CDCA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50CDCA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50CC40, 0x50CDCA);
                pc = 0x50CDCA;
                continue;
            }
            0x50CDCA => {
                ecx = self.m.r32(edi.wrapping_add(0x10));
                fl_a = ecx; fl_b = ebx;
                if fl_a == fl_b { pc = 0x50CDDA; continue; }
                pc = 0x50CDD1;
                continue;
            }
            0x50CDD1 => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50CDDA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50CDDA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50CC40, 0x50CDDA);
                pc = 0x50CDDA;
                continue;
            }
            0x50CDDA => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50CDE0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x50CDE0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50CC40, 0x50CDE0);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x50CDE3;
                continue;
            }
            0x50CDE3 => {
                edi = self.m.r32(esi.wrapping_add(0x364));
                fl_a = edi; fl_b = ebx;
                if fl_a == fl_b { pc = 0x50CE16; continue; }
                pc = 0x50CDED;
                continue;
            }
            0x50CDED => {
                ecx = self.m.r32(edi.wrapping_add(0xC));
                fl_a = ecx; fl_b = ebx;
                if fl_a == fl_b { pc = 0x50CDFD; continue; }
                pc = 0x50CDF4;
                continue;
            }
            0x50CDF4 => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50CDFD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50CDFD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50CC40, 0x50CDFD);
                pc = 0x50CDFD;
                continue;
            }
            0x50CDFD => {
                ecx = self.m.r32(edi.wrapping_add(0x10));
                fl_a = ecx; fl_b = ebx;
                if fl_a == fl_b { pc = 0x50CE0D; continue; }
                pc = 0x50CE04;
                continue;
            }
            0x50CE04 => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50CE0D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50CE0D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50CC40, 0x50CE0D);
                pc = 0x50CE0D;
                continue;
            }
            0x50CE0D => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50CE13);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x50CE13); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50CC40, 0x50CE13);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x50CE16;
                continue;
            }
            0x50CE16 => {
                edi = self.m.r32(esi.wrapping_add(0x370));
                fl_a = edi; fl_b = ebx;
                if fl_a == fl_b { pc = 0x50CE39; continue; }
                pc = 0x50CE20;
                continue;
            }
            0x50CE20 => {
                ecx = self.m.r32(edi.wrapping_add(0x2C));
                fl_a = ecx; fl_b = ebx;
                if fl_a == fl_b { pc = 0x50CE30; continue; }
                pc = 0x50CE27;
                continue;
            }
            0x50CE27 => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50CE30);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50CE30); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50CC40, 0x50CE30);
                pc = 0x50CE30;
                continue;
            }
            0x50CE30 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50CE36);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x50CE36); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50CC40, 0x50CE36);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x50CE39;
                continue;
            }
            0x50CE39 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x50CE3A;
                continue;
            }
            0x50CE3A => {
                eax = self.m.r32(esi.wrapping_add(0x3C0));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50CE46);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x50CE46); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50CC40, 0x50CE46);
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 0x5D;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x50CE6D; continue; }
                pc = 0x50CE58;
                continue;
            }
            0x50CE58 => {
                eax = self.m.r32(esi.wrapping_add(0x100));
                ecx = self.m.r32(esi.wrapping_add(4));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ecx.wrapping_add(0x88);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50CE6D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541be0(&mut r) { self.gen_bt.push(0x50CE6D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50CC40, 0x50CE6D);
                pc = 0x50CE6D;
                continue;
            }
            0x50CE6D => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(eax.wrapping_add(0x24));
                fl_a = (((self.m.r8(eax.wrapping_add(0xD9B1)) as u32)) & 0xFF); fl_b = ((0x23) & 0xFF);
                if (fl_a as u8 as i8) < (fl_b as u8 as i8) { pc = 0x50CE8A; continue; }
                pc = 0x50CE7C;
                continue;
            }
            0x50CE7C => {
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = 0x3B;
                ecx = 0x32;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x50CE8F; continue; }
                pc = 0x50CE8A;
                continue;
            }
            0x50CE8A => {
                ecx = 0x14;
                pc = 0x50CE8F;
                continue;
            }
            0x50CE8F => {
                fl_a = ecx; fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x50CEAE; continue; }
                pc = 0x50CE93;
                continue;
            }
            0x50CE93 => {
                eax = 0x774324;
                pc = 0x50CE98;
                continue;
            }
            0x50CE98 => {
                fl_a = self.m.r32(eax.wrapping_sub(4)); fl_b = esi;
                if fl_a != fl_b { pc = 0x50CEA0; continue; }
                pc = 0x50CE9D;
                continue;
            }
            0x50CE9D => {
                self.m.w32(eax.wrapping_sub(4), (ebx));
                pc = 0x50CEA0;
                continue;
            }
            0x50CEA0 => {
                fl_a = self.m.r32(eax); fl_b = esi;
                if fl_a != fl_b { pc = 0x50CEA6; continue; }
                pc = 0x50CEA4;
                continue;
            }
            0x50CEA4 => {
                self.m.w32(eax, (ebx));
                pc = 0x50CEA6;
                continue;
            }
            0x50CEA6 => {
                let addo = 0xC;
                eax = eax.wrapping_add(0xC);
                fl_a = eax; fl_b = addo;
                fl_a = ecx; fl_b = 1;
                ecx = ecx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x50CE98; continue; }
                pc = 0x50CEAE;
                continue;
            }
            0x50CEAE => {
                ecx = esi;
                self.m.w32(esp.wrapping_add(0x14), (0xFFFFFFFF));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50CEBD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fef30(&mut r) { self.gen_bt.push(0x50CEBD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50CC40, 0x50CEBD);
                ecx = self.m.r32(esp.wrapping_add(0xC));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

    /// WA 0x50ced0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_50ced0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x50CED0, 0);
        let mut pc = 0x50CED0u32;
        loop {
            match pc {
            0x50CED0 => {
                ecx = self.m.r32(esp.wrapping_add(4));
                eax = (((self.m.r8(ecx) as u32) as u8 as i8 as i32) as u32);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0xC));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                eax = (((self.m.r8(esi) as u32) as u8 as i8 as i32) as u32);
                edi = edi ^ edx;
                fl_a = edi; fl_b = 0;
                fl_a = edi; fl_b = edx;
                edi = edi.wrapping_sub(edx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = edi; fl_b = eax;
                edi = edi.wrapping_sub(eax);
                eax = (((self.m.r8(esi.wrapping_add(1)) as u32) as u8 as i8 as i32) as u32);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = edi; fl_b = eax;
                edi = edi.wrapping_sub(eax);
                eax = (((self.m.r8(ecx.wrapping_add(1)) as u32) as u8 as i8 as i32) as u32);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                let addo = edi;
                eax = eax.wrapping_add(edi);
                fl_a = eax; fl_b = addo;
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

    /// WA 0x50cf10 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_50cf10(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x50CF10, 0);
        let mut pc = 0x50CF10u32;
        loop {
            match pc {
            0x50CF10 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60A728; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x2C));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = 0;
                fl_a = 0; fl_b = 0;
                ebx = ebx | 0xFFFFFFFF;
                fl_a = ebx; fl_b = 0;
                fl_a = self.m.r32(eax.wrapping_add(0x7EF8)); fl_b = ebp;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == fl_b { pc = 0x50D18E; continue; }
                pc = 0x50CF3D;
                continue;
            }
            0x50CF3D => {
                { let v = 0x50; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50CF44);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x50CF44); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50CF10, 0x50CF44);
                { let v = 0x30; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50CF4F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x50CF4F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50CF10, 0x50CF4F);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0xC), (edi));
                fl_a = edi; fl_b = ebp;
                self.m.w32(esp.wrapping_add(0x18), (ebp));
                if fl_a == fl_b { pc = 0x50CF66; continue; }
                pc = 0x50CF5E;
                continue;
            }
            0x50CF5E => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50CF64);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5401e0(&mut r) { self.gen_bt.push(0x50CF64); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50CF10, 0x50CF64);
                pc = 0x50CF68;
                continue;
            }
            0x50CF66 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x50CF68;
                continue;
            }
            0x50CF68 => {
                self.m.w32(esp.wrapping_add(0x18), (ebx));
                { let v = 0x158; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x370), (eax));
                self.m.w32(esi.wrapping_add(0x374), (ebp));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50CF82);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x50CF82); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50CF10, 0x50CF82);
                { let v = 0x138; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50CF90);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x50CF90); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50CF10, 0x50CF90);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0xC), (edi));
                fl_a = edi; fl_b = ebp;
                self.m.w32(esp.wrapping_add(0x18), (1));
                if fl_a == fl_b { pc = 0x50CFC5; continue; }
                pc = 0x50CFA3;
                continue;
            }
            0x50CFA3 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ecx.wrapping_add(0xF380)); fl_b = ebp;
                ecx = self.m.r32(eax.wrapping_add(4));
                edx = (edx & !0xFF) | (((fl_a != fl_b) as u32) & 0xFF);
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50CFC3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4faf00(&mut r) { self.gen_bt.push(0x50CFC3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50CF10, 0x50CFC3);
                pc = 0x50CFC7;
                continue;
            }
            0x50CFC5 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x50CFC7;
                continue;
            }
            0x50CFC7 => {
                self.m.w32(esp.wrapping_add(0x18), (ebx));
                { let v = 0x158; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x350), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50CFDB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x50CFDB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50CF10, 0x50CFDB);
                { let v = 0x138; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50CFE9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x50CFE9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50CF10, 0x50CFE9);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0xC), (edi));
                fl_a = edi; fl_b = ebp;
                self.m.w32(esp.wrapping_add(0x18), (2));
                if fl_a == fl_b { pc = 0x50D01E; continue; }
                pc = 0x50CFFC;
                continue;
            }
            0x50CFFC => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ecx.wrapping_add(0xF380)); fl_b = ebp;
                ecx = self.m.r32(eax.wrapping_add(4));
                edx = (edx & !0xFF) | (((fl_a != fl_b) as u32) & 0xFF);
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50D01C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4faf00(&mut r) { self.gen_bt.push(0x50D01C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50CF10, 0x50D01C);
                pc = 0x50D020;
                continue;
            }
            0x50D01E => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x50D020;
                continue;
            }
            0x50D020 => {
                self.m.w32(esp.wrapping_add(0x18), (ebx));
                { let v = 0x158; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x354), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50D034);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x50D034); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50CF10, 0x50D034);
                { let v = 0x138; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50D042);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x50D042); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50CF10, 0x50D042);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0xC), (edi));
                fl_a = edi; fl_b = ebp;
                self.m.w32(esp.wrapping_add(0x18), (3));
                if fl_a == fl_b { pc = 0x50D077; continue; }
                pc = 0x50D055;
                continue;
            }
            0x50D055 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ecx.wrapping_add(0xF380)); fl_b = ebp;
                ecx = self.m.r32(eax.wrapping_add(4));
                edx = (edx & !0xFF) | (((fl_a != fl_b) as u32) & 0xFF);
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50D075);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4faf00(&mut r) { self.gen_bt.push(0x50D075); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50CF10, 0x50D075);
                pc = 0x50D079;
                continue;
            }
            0x50D077 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x50D079;
                continue;
            }
            0x50D079 => {
                self.m.w32(esp.wrapping_add(0x18), (ebx));
                { let v = 0x158; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x358), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50D08D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x50D08D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50CF10, 0x50D08D);
                { let v = 0x138; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50D09B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x50D09B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50CF10, 0x50D09B);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0xC), (edi));
                fl_a = edi; fl_b = ebp;
                self.m.w32(esp.wrapping_add(0x18), (4));
                if fl_a == fl_b { pc = 0x50D0D0; continue; }
                pc = 0x50D0AE;
                continue;
            }
            0x50D0AE => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ecx.wrapping_add(0xF380)); fl_b = ebp;
                ecx = self.m.r32(eax.wrapping_add(4));
                edx = (edx & !0xFF) | (((fl_a != fl_b) as u32) & 0xFF);
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50D0CE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4faf00(&mut r) { self.gen_bt.push(0x50D0CE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50CF10, 0x50D0CE);
                pc = 0x50D0D2;
                continue;
            }
            0x50D0D0 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x50D0D2;
                continue;
            }
            0x50D0D2 => {
                self.m.w32(esp.wrapping_add(0x18), (ebx));
                { let v = 0x158; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x35C), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50D0E6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x50D0E6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50CF10, 0x50D0E6);
                { let v = 0x138; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50D0F4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x50D0F4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50CF10, 0x50D0F4);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0xC), (edi));
                fl_a = edi; fl_b = ebp;
                self.m.w32(esp.wrapping_add(0x18), (5));
                if fl_a == fl_b { pc = 0x50D129; continue; }
                pc = 0x50D107;
                continue;
            }
            0x50D107 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ecx.wrapping_add(0xF380)); fl_b = ebp;
                ecx = self.m.r32(eax.wrapping_add(4));
                edx = (edx & !0xFF) | (((fl_a != fl_b) as u32) & 0xFF);
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50D127);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4faf00(&mut r) { self.gen_bt.push(0x50D127); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50CF10, 0x50D127);
                pc = 0x50D12B;
                continue;
            }
            0x50D129 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x50D12B;
                continue;
            }
            0x50D12B => {
                self.m.w32(esp.wrapping_add(0x18), (ebx));
                { let v = 0x158; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x360), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50D13F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x50D13F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50CF10, 0x50D13F);
                { let v = 0x138; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50D14D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x50D14D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50CF10, 0x50D14D);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0xC), (edi));
                fl_a = edi; fl_b = ebp;
                self.m.w32(esp.wrapping_add(0x18), (6));
                if fl_a == fl_b { pc = 0x50D182; continue; }
                pc = 0x50D160;
                continue;
            }
            0x50D160 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ecx.wrapping_add(0xF380)); fl_b = ebp;
                ecx = self.m.r32(eax.wrapping_add(4));
                edx = (edx & !0xFF) | (((fl_a != fl_b) as u32) & 0xFF);
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50D180);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4faf00(&mut r) { self.gen_bt.push(0x50D180); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50CF10, 0x50D180);
                pc = 0x50D184;
                continue;
            }
            0x50D182 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x50D184;
                continue;
            }
            0x50D184 => {
                self.m.w32(esp.wrapping_add(0x18), (ebx));
                self.m.w32(esi.wrapping_add(0x364), (eax));
                pc = 0x50D18E;
                continue;
            }
            0x50D18E => {
                fl_a = self.m.r32(esi.wrapping_add(0x13C)); fl_b = ebp;
                eax = 0x10000;
                self.m.w32(esi.wrapping_add(0x38C), (eax));
                self.m.w32(esi.wrapping_add(0x388), (eax));
                self.m.w32(esi.wrapping_add(0x390), (eax));
                self.m.w32(esi.wrapping_add(0x394), (eax));
                eax = self.m.r32(esi.wrapping_add(0x2C));
                self.m.w32(esi.wrapping_add(0x378), (ebp));
                self.m.w32(esi.wrapping_add(0x37C), (ebp));
                self.m.w32(esi.wrapping_add(0x380), (ebp));
                self.m.w32(esi.wrapping_add(0x384), (ebp));
                self.m.w32(esi.wrapping_add(0x398), (ebp));
                self.m.w32(esi.wrapping_add(0x39C), (ebp));
                self.m.w32(esi.wrapping_add(0x3A8), (ebp));
                self.m.w32(esi.wrapping_add(0x3AC), (ebp));
                self.m.w32(esi.wrapping_add(0x3B4), (ebp));
                self.m.w32(esi.wrapping_add(0x3B0), (ebp));
                ecx = self.m.r32(eax.wrapping_add(0x7640));
                self.m.w32(esi.wrapping_add(0x3A4), (ecx));
                if fl_a == fl_b { pc = 0x50D205; continue; }
                pc = 0x50D1FE;
                continue;
            }
            0x50D1FE => {
                let addo = 1;
                { let v = (self.m.r32(eax.wrapping_add(0x7374)).wrapping_add(1)); self.m.w32(eax.wrapping_add(0x7374), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x7374)); fl_b = addo;
                pc = 0x50D205;
                continue;
            }
            0x50D205 => {
                edx = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(edx.wrapping_add(0x24));
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = ebx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x50D220; continue; }
                pc = 0x50D213;
                continue;
            }
            0x50D213 => {
                edx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50D21A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_50d370(&mut r) { self.gen_bt.push(0x50D21A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50CF10, 0x50D21A);
                self.m.w32(esi.wrapping_add(0x3C4), (eax));
                pc = 0x50D220;
                continue;
            }
            0x50D220 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                eax = 0x441;
                self.m.w32(esi.wrapping_add(0x3BC), (eax));
                edx = 2;
                { let p = (eax as u64) * (edx as u64); eax = p as u32; edx = (p >> 32) as u32; fl_a = (edx != 0) as u32; fl_b = 0; }
                ecx = (ecx & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                self.m.w32(esi.wrapping_add(0x3C8), (ebp));
                self.m.w32(esi.wrapping_add(0x3CC), (ebp));
                self.m.w32(esi.wrapping_add(0x3D0), (ebp));
                self.m.w32(esi.wrapping_add(0x3B8), (0x10));
                fl_a = 0; fl_b = ecx;
                ecx = 0u32.wrapping_sub(ecx);
                ecx = ecx | eax;
                fl_a = ecx; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50D25D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x50D25D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50CF10, 0x50D25D);
                self.m.w32(esi.wrapping_add(0x3C0), (eax));
                eax = self.m.r32(esi.wrapping_add(0x3B8));
                edx = eax;
                fl_a = 0; fl_b = edx;
                edx = 0u32.wrapping_sub(edx);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edx; fl_b = eax;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x50D2BC; continue; }
                pc = 0x50D276;
                continue;
            }
            0x50D276 => {
                edi = self.m.r32(esi.wrapping_add(0x3B8));
                eax = edi;
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                fl_a = eax; fl_b = edi;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x50D2B1; continue; }
                pc = 0x50D284;
                continue;
            }
            0x50D284 => {
                pc = 0x50D290;
                continue;
            }
            0x50D290 => {
                edi = self.m.r32(esi.wrapping_add(0x3C0));
                self.m.w8(edi.wrapping_add(ecx.wrapping_mul(2)), ((edx & 0xFF)) as u8);
                edi = self.m.r32(esi.wrapping_add(0x3C0));
                self.m.w8(edi.wrapping_add(ecx.wrapping_mul(2)).wrapping_add(1), ((eax & 0xFF)) as u8);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(0x3B8));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x50D290; continue; }
                pc = 0x50D2B1;
                continue;
            }
            0x50D2B1 => {
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = edx; fl_b = self.m.r32(esi.wrapping_add(0x3B8));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x50D276; continue; }
                pc = 0x50D2BC;
                continue;
            }
            0x50D2BC => {
                eax = self.m.r32(esi.wrapping_add(0x3BC));
                ecx = self.m.r32(esi.wrapping_add(0x3C0));
                { let v = 0x50CED0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50D2D6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d7890(&mut r) { self.gen_bt.push(0x50D2D6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50CF10, 0x50D2D6);
                edx = self.m.r32(esi.wrapping_add(0x3BC));
                eax = self.m.r32(esi.wrapping_add(0x3C0));
                ecx = (((self.m.r8(eax.wrapping_add(edx.wrapping_mul(2)).wrapping_sub(2)) as u32) as u8 as i8 as i32) as u32);
                eax = eax.wrapping_add(edx.wrapping_mul(2));
                eax = (((self.m.r8(eax.wrapping_sub(1)) as u32) as u8 as i8 as i32) as u32);
                edx = self.m.r32(esi.wrapping_add(0x3B8));
                edi = eax;
                edi = edi.wrapping_mul(eax);
                eax = ecx;
                eax = eax.wrapping_mul(ecx);
                ecx = edx;
                ecx = ecx.wrapping_mul(edx);
                let addo = eax;
                edi = edi.wrapping_add(eax);
                fl_a = edi; fl_b = addo;
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                fl_a = edi; fl_b = ecx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x50D349; continue; }
                pc = 0x50D30C;
                continue;
            }
            0x50D30C => {
                pc = 0x50D310;
                continue;
            }
            0x50D310 => {
                let addo = ebx;
                { let v = (self.m.r32(esi.wrapping_add(0x3BC)).wrapping_add(ebx)); self.m.w32(esi.wrapping_add(0x3BC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x3BC)); fl_b = addo;
                edx = self.m.r32(esi.wrapping_add(0x3BC));
                eax = self.m.r32(esi.wrapping_add(0x3C0));
                ecx = (((self.m.r8(eax.wrapping_add(edx.wrapping_mul(2)).wrapping_sub(2)) as u32) as u8 as i8 as i32) as u32);
                eax = eax.wrapping_add(edx.wrapping_mul(2));
                eax = (((self.m.r8(eax.wrapping_sub(1)) as u32) as u8 as i8 as i32) as u32);
                edx = self.m.r32(esi.wrapping_add(0x3B8));
                edi = eax;
                edi = edi.wrapping_mul(eax);
                eax = ecx;
                eax = eax.wrapping_mul(ecx);
                ecx = edx;
                ecx = ecx.wrapping_mul(edx);
                let addo = eax;
                edi = edi.wrapping_add(eax);
                fl_a = edi; fl_b = addo;
                fl_a = edi; fl_b = ecx;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x50D310; continue; }
                pc = 0x50D349;
                continue;
            }
            0x50D349 => {
                ecx = self.m.r32(esp.wrapping_add(0x10));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(esi.wrapping_add(0x344), (ebp));
                self.m.w32(esi.wrapping_add(0x348), (ebp));
                self.m.w8(esi.wrapping_add(0x34C), ((ebx & 0xFF)) as u8);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

    /// WA 0x50d370 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_50d370(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x50D370, 0);
        let mut pc = 0x50D370u32;
        loop {
            match pc {
            0x50D370 => {
                edx = self.m.r32(edx.wrapping_add(0x2C));
                edx = self.m.r32(edx.wrapping_add(0x528));
                edx = self.m.r32(edx.wrapping_add(0x22C));
                eax = 0;
                fl_a = 0; fl_b = 0;
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edx; fl_b = 0x80000;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x50D3A0; continue; }
                pc = 0x50D38B;
                continue;
            }
            0x50D38B => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x50D390;
                continue;
            }
            0x50D390 => {
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                esi = edx.wrapping_add(ecx.wrapping_mul(1));
                fl_a = esi; fl_b = 0x80000;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x50D390; continue; }
                pc = 0x50D39F;
                continue;
            }
            0x50D39F => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x50D3A0;
                continue;
            }
            0x50D3A0 => {
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x50d3b0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_50d3b0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x50D3B0, 0);
        let mut pc = 0x50D3B0u32;
        loop {
            match pc {
            0x50D3B0 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x10000;
                edi = ecx;
                { let v = 0x3A; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50D3C3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdfe0(&mut r) { self.gen_bt.push(0x50D3C3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50D3B0, 0x50D3C3);
                eax = self.m.r32(edi.wrapping_add(0x2C));
                eax = self.m.r32(eax.wrapping_add(0x24));
                ecx = (ecx & !0xFF) | (((self.m.r8(eax.wrapping_add(0xD967)) as u32)) & 0xFF);
                fl_a = (((ecx & 0xFF) & (ecx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x50D40F; continue; }
                pc = 0x50D3D3;
                continue;
            }
            0x50D3D3 => {
                ecx = self.m.r32(edi.wrapping_add(0x44));
                fl_a = ecx; fl_b = 0x86;
                if fl_a != fl_b { pc = 0x50D3EA; continue; }
                pc = 0x50D3DE;
                continue;
            }
            0x50D3DE => {
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = 0x1E4;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x50D42D; continue; }
                pc = 0x50D3EA;
                continue;
            }
            0x50D3EA => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = 0x4D;
                edx = (edx & !0xFF) | ((((fl_a as i32) >= (fl_b as i32)) as u32) & 0xFF);
                edx = edx.wrapping_mul(8).wrapping_add(0x81);
                eax = edx;
                fl_a = ecx; fl_b = eax;
                if fl_a == fl_b { pc = 0x50D42D; continue; }
                pc = 0x50D403;
                continue;
            }
            0x50D403 => {
                edx = self.m.r32(edi);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(0x38));
                ecx = edi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50D40D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50D40D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50D3B0, 0x50D40D);
                pc = 0x50D42D;
                continue;
            }
            0x50D40F => {
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = ((1) & 0xFF);
                if fl_a != fl_b { pc = 0x50D42D; continue; }
                pc = 0x50D414;
                continue;
            }
            0x50D414 => {
                fl_a = self.m.r32(edi.wrapping_add(0x44)); fl_b = 0x73;
                if fl_a != fl_b { pc = 0x50D42D; continue; }
                pc = 0x50D41A;
                continue;
            }
            0x50D41A => {
                fl_a = self.m.r32(edi.wrapping_add(0x258)); fl_b = 0;
                if fl_a != fl_b { pc = 0x50D42D; continue; }
                pc = 0x50D423;
                continue;
            }
            0x50D423 => {
                self.m.w32(edi.wrapping_add(0x254), (0));
                pc = 0x50D42D;
                continue;
            }
            0x50D42D => {
                edi = self.m.r32(edi.wrapping_add(0x2C));
                ecx = self.m.r32(edi.wrapping_add(0x24));
                fl_a = (((self.m.r8(ecx.wrapping_add(0xD92C)) as u32)) & 0xFF); fl_b = ((0x14) & 0xFF);
                if fl_a >= fl_b { pc = 0x50D446; continue; }
                pc = 0x50D43C;
                continue;
            }
            0x50D43C => {
                self.m.w32(edi.wrapping_add(0x72E8), (1));
                pc = 0x50D446;
                continue;
            }
            0x50D446 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x50d450 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_50d450(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x50D450, 0);
        let mut pc = 0x50D450u32;
        loop {
            match pc {
            0x50D450 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esi.wrapping_add(0x84));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esi.wrapping_add(0x88));
                fl_a = edi; fl_b = 0xD8F10000;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x50D53A; continue; }
                pc = 0x50D46A;
                continue;
            }
            0x50D46A => {
                eax = edi;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esi.wrapping_add(0x2C));
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = self.m.r32(ebp.wrapping_add(0x5E4));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x50D539; continue; }
                pc = 0x50D47F;
                continue;
            }
            0x50D47F => {
                fl_a = self.m.r32(esi.wrapping_add(0x104)); fl_b = 0;
                if fl_a == fl_b { pc = 0x50D4D1; continue; }
                pc = 0x50D488;
                continue;
            }
            0x50D488 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x98AC)); fl_b = 0;
                if fl_a != fl_b { pc = 0x50D4C1; continue; }
                pc = 0x50D491;
                continue;
            }
            0x50D491 => {
                edx = self.m.r32(esi.wrapping_add(0xFC));
                edx = edx.wrapping_mul(0xBB8);
                ecx = ebp;
                eax = self.m.r32(ecx.wrapping_add(0x24));
                ecx = (ecx & !0xFF) | (((self.m.r8(edx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x768)) as u32)) & 0xFF);
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = (((self.m.r8(eax.wrapping_add(0xD9DC)) as u32)) & 0xFF);
                if fl_a != fl_b { pc = 0x50D4C1; continue; }
                pc = 0x50D4B1;
                continue;
            }
            0x50D4B1 => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edi;
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50D4BD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547d10(&mut r) { self.gen_bt.push(0x50D4BD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50D450, 0x50D4BD);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x50D4C1 => {
                { let v = 0xB; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edi;
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50D4CD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547d10(&mut r) { self.gen_bt.push(0x50D4CD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50D450, 0x50D4CD);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x50D4D1 => {
                fl_a = self.m.r32(esi.wrapping_add(0x44)); fl_b = 0x85;
                if fl_a != fl_b { pc = 0x50D4EA; continue; }
                pc = 0x50D4DA;
                continue;
            }
            0x50D4DA => {
                { let v = 9; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edi;
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50D4E6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547d10(&mut r) { self.gen_bt.push(0x50D4E6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50D450, 0x50D4E6);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x50D4EA => {
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50D4F1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb580(&mut r) { self.gen_bt.push(0x50D4F1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50D450, 0x50D4F1);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x50D505; continue; }
                pc = 0x50D4F5;
                continue;
            }
            0x50D4F5 => {
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edi;
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50D501);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547d10(&mut r) { self.gen_bt.push(0x50D501); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50D450, 0x50D501);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x50D505 => {
                fl_a = ebx; fl_b = self.m.r32(ebp.wrapping_add(0x779C));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x50D52D; continue; }
                pc = 0x50D50D;
                continue;
            }
            0x50D50D => {
                fl_a = ebx; fl_b = self.m.r32(ebp.wrapping_add(0x77A0));
                if (fl_a as i32) > (fl_b as i32) { pc = 0x50D52D; continue; }
                pc = 0x50D515;
                continue;
            }
            0x50D515 => {
                fl_a = edi; fl_b = self.m.r32(ebp.wrapping_add(0x77A4));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x50D52D; continue; }
                pc = 0x50D51D;
                continue;
            }
            0x50D51D => {
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edi;
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50D529);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547d10(&mut r) { self.gen_bt.push(0x50D529); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50D450, 0x50D529);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x50D52D => {
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edi;
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50D539);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547d10(&mut r) { self.gen_bt.push(0x50D539); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50D450, 0x50D539);
                pc = 0x50D539;
                continue;
            }
            0x50D539 => {
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x50D53A;
                continue;
            }
            0x50D53A => {
                edi = self.m.r32(esp);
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

    /// WA 0x50d540 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_50d540(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x50D540, 0);
        let mut pc = 0x50D540u32;
        loop {
            match pc {
            0x50D540 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ecx.wrapping_add(0x10C));
                let addo = 0x11;
                eax = eax.wrapping_add(0x11);
                fl_a = eax; fl_b = addo;
                edx = ecx.wrapping_add(0x2F0);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x10));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x18));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50D561);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5480f0(&mut r) { self.gen_bt.push(0x50D561); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50D540, 0x50D561);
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

    /// WA 0x50d570 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_50d570(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x50D570, 0);
        let mut pc = 0x50D570u32;
        loop {
            match pc {
            0x50D570 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                eax = self.m.r32(esi.wrapping_add(0x44));
                let addo = 0xFFFFFF88;
                eax = eax.wrapping_add(0xFFFFFF88);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0xE;
                if fl_a > fl_b { pc = 0x50D58C; continue; }
                pc = 0x50D57E;
                continue;
            }
            0x50D57E => {
                eax = (self.m.r8(eax.wrapping_add(0x50D5BC)) as u32);
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x50D5B4));
                continue;
            }
            0x50D58C => {
                edx = self.m.r32(esi);
                eax = self.m.r32(edx.wrapping_add(0x38));
                { let v = 0x7F; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50D595);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50D595); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50D570, 0x50D595);
                pc = 0x50D595;
                continue;
            }
            0x50D595 => {
                ecx = self.m.r32(esp.wrapping_add(8));
                edx = self.m.r32(esp.wrapping_add(0xC));
                let addo = ecx;
                { let v = (self.m.r32(esi.wrapping_add(0x90)).wrapping_add(ecx)); self.m.w32(esi.wrapping_add(0x90), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x90)); fl_b = addo;
                let addo = edx;
                { let v = (self.m.r32(esi.wrapping_add(0x94)).wrapping_add(edx)); self.m.w32(esi.wrapping_add(0x94), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x94)); fl_b = addo;
                eax = 1;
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

    /// WA 0x50d5d0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_50d5d0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x50D5D0, 0);
        let mut pc = 0x50D5D0u32;
        loop {
            match pc {
            0x50D5D0 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                fl_a = self.m.r32(edi.wrapping_add(0x44)); fl_b = 0x86;
                if fl_a != fl_b { pc = 0x50D5E2; continue; }
                pc = 0x50D5DC;
                continue;
            }
            0x50D5DC => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x50D5E2 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0xC));
                ecx = self.m.r32(esi.wrapping_add(0x84));
                eax = self.m.r32(esi.wrapping_add(0x88));
                edx = self.m.r32(esi.wrapping_add(0x30));
                fl_a = ecx; fl_b = self.m.r32(edi.wrapping_add(0x84));
                ecx = ecx.wrapping_sub(self.m.r32(edi.wrapping_add(0x84)));
                fl_a = eax; fl_b = self.m.r32(edi.wrapping_add(0x88));
                eax = eax.wrapping_sub(self.m.r32(edi.wrapping_add(0x88)));
                fl_a = edx; fl_b = 3;
                edx = edx.wrapping_sub(3);
                if fl_a == fl_b { pc = 0x50D660; continue; }
                pc = 0x50D607;
                continue;
            }
            0x50D607 => {
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x50D7B4; continue; }
                pc = 0x50D610;
                continue;
            }
            0x50D610 => {
                fl_a = eax; fl_b = 0x80000;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x50D7B4; continue; }
                pc = 0x50D61B;
                continue;
            }
            0x50D61B => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50D622);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b3501(&mut r) { self.gen_bt.push(0x50D622); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50D5D0, 0x50D622);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = eax; fl_b = 0x10000;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x50D7B4; continue; }
                pc = 0x50D632;
                continue;
            }
            0x50D632 => {
                eax = self.m.r32(edi);
                edx = self.m.r32(eax.wrapping_add(0x38));
                { let v = 0x80; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50D640);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50D640); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50D5D0, 0x50D640);
                esi = self.m.r32(esi.wrapping_add(0x94));
                self.m.w32(edi.wrapping_add(0x94), (esi));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(edi.wrapping_add(0x90), (0));
                eax = 1;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x50D660 => {
                eax = self.m.r32(esi.wrapping_add(0x44));
                fl_a = eax; fl_b = 0x7F;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x50D7B4; continue; }
                pc = 0x50D66C;
                continue;
            }
            0x50D66C => {
                fl_a = eax; fl_b = 0x81;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x50D67E; continue; }
                pc = 0x50D673;
                continue;
            }
            0x50D673 => {
                fl_a = eax; fl_b = 0x89;
                if fl_a != fl_b { pc = 0x50D7B4; continue; }
                pc = 0x50D67E;
                continue;
            }
            0x50D67E => {
                eax = self.m.r32(edi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = 0xFFFFFFFE;
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = ebx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x50D6B4; continue; }
                pc = 0x50D692;
                continue;
            }
            0x50D692 => {
                edx = self.m.r32(esi);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 0x8B1EE0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x394; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x7D4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50D6AA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50D6AA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50D5D0, 0x50D6AA);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x50D6B4; continue; }
                pc = 0x50D6AE;
                continue;
            }
            0x50D6AE => {
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x50D6B4 => {
                edx = self.m.r32(edi.wrapping_add(0x2C));
                ecx = self.m.r32(edx.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = ebx;
                eax = self.m.r32(esi.wrapping_add(0x90));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x50D707; continue; }
                pc = 0x50D6C8;
                continue;
            }
            0x50D6C8 => {
                fl_a = self.m.r32(0x8B1F04); fl_b = 0;
                if fl_a == fl_b { pc = 0x50D707; continue; }
                pc = 0x50D6D1;
                continue;
            }
            0x50D6D1 => {
                ebx = self.m.r32(0x8B1EE0);
                ebx = ebx.wrapping_mul(0x51C);
                edx = self.m.r32(ebx.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x4620));
                fl_a = edx; fl_b = self.m.r32(0x8B1EE4);
                if fl_a != fl_b { pc = 0x50D707; continue; }
                pc = 0x50D6EC;
                continue;
            }
            0x50D6EC => {
                ecx = (self.m.r8(ecx.wrapping_add(0xD952)) as u32);
                ecx = ecx.wrapping_mul(eax);
                eax = 0x51EB851F;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                fl_c = (((edx as i32) >> (5 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (5 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = edx;
                fl_c = (eax >> (31 - 1)) & 1;
                eax = (eax >> (0x1F & 31));
                fl_a = eax; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                pc = 0x50D707;
                continue;
            }
            0x50D707 => {
                edx = self.m.r32(edi);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(0x44));
                ecx = edi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50D715);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50D715); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50D5D0, 0x50D715);
                esi = self.m.r32(esi.wrapping_add(0x44));
                fl_a = self.m.r32(edi.wrapping_add(0x44)); fl_b = esi;
                if fl_a == fl_b { pc = 0x50D755; continue; }
                pc = 0x50D71D;
                continue;
            }
            0x50D71D => {
                ecx = self.m.r32(edi.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                eax = self.m.r32(edx.wrapping_add(0xD778));
                fl_a = eax; fl_b = 0xFFFFFFFF;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x50D74B; continue; }
                pc = 0x50D72E;
                continue;
            }
            0x50D72E => {
                fl_a = self.m.r32(edi.wrapping_add(0x104)); fl_b = 0;
                if fl_a == fl_b { pc = 0x50D74B; continue; }
                pc = 0x50D737;
                continue;
            }
            0x50D737 => {
                fl_a = eax; fl_b = 0x15;
                eax = self.m.r32(edi);
                edx = self.m.r32(eax.wrapping_add(0x38));
                ecx = edi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x50D747; continue; }
                pc = 0x50D743;
                continue;
            }
            0x50D743 => {
                { let v = 0x7F; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x50D753;
                continue;
            }
            0x50D747 => {
                { let v = 0x7E; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x50D753;
                continue;
            }
            0x50D74B => {
                eax = self.m.r32(edi);
                edx = self.m.r32(eax.wrapping_add(0x38));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                pc = 0x50D753;
                continue;
            }
            0x50D753 => {
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50D755);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50D755); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50D5D0, 0x50D755);
                pc = 0x50D755;
                continue;
            }
            0x50D755 => {
                eax = self.m.r32(edi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x5CC));
                let addo = self.m.r32(eax.wrapping_add(0x45EC));
                ecx = ecx.wrapping_add(self.m.r32(eax.wrapping_add(0x45EC)));
                fl_a = ecx; fl_b = addo;
                edx = 0;
                fl_a = 0; fl_b = 0;
                ecx = ecx.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                ecx = ecx.wrapping_add(0x3C6EF35F);
                fl_a = ecx; fl_b = addo;
                self.m.w32(eax.wrapping_add(0x45EC), (ecx));
                eax = (ecx & 0xFF);
                ecx = 3;
                { let n = ((edx as u64) << 32) | eax as u64; let d = ecx as u64; if d == 0 { return Err(Gap::Insn(0x50D780)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                eax = self.m.r32(edi.wrapping_add(0xFC));
                ecx = eax;
                fl_c = ((ecx as u64) >> (32 - 4)) as u32 & 1;
                ecx = ecx.wrapping_shl(4 & 31);
                fl_a = ecx; fl_b = 0;
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                eax = self.m.r32(edi.wrapping_add(0x2C));
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edx.wrapping_add(ecx.wrapping_mul(4));
                ecx = self.m.r32(eax.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x778C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50D7A9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_515020(&mut r) { self.gen_bt.push(0x50D7A9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50D5D0, 0x50D7A9);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x50D7B4 => {
                eax = self.m.r32(edi.wrapping_add(0x44));
                let addo = 0xFFFFFF87;
                eax = eax.wrapping_add(0xFFFFFF87);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0x10;
                if fl_a > fl_b { pc = 0x50D7DF; continue; }
                pc = 0x50D7BF;
                continue;
            }
            0x50D7BF => {
                edx = (self.m.r8(eax.wrapping_add(0x50D7F0)) as u32);
                pc = self.m.r32(edx.wrapping_mul(4).wrapping_add(0x50D7E8));
                continue;
            }
            0x50D7CD => {
                eax = self.m.r32(esp.wrapping_add(0x10));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50D7DA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ff720(&mut r) { self.gen_bt.push(0x50D7DA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50D5D0, 0x50D7DA);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x50D7DF => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x50d810 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_50d810(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x50D810, 0);
        let mut pc = 0x50D810u32;
        loop {
            match pc {
            0x50D810 => {
                eax = ecx;
                pc = 0x516990;
                continue;
            }
            0x516990 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(8));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                eax = self.m.r32(ebx.wrapping_add(0x30));
                fl_a = eax; fl_b = 0xB;
                if fl_a == fl_b { pc = 0x5169A5; continue; }
                pc = 0x5169A0;
                continue;
            }
            0x5169A0 => {
                fl_a = eax; fl_b = 0xC;
                if fl_a != fl_b { pc = 0x5169B2; continue; }
                pc = 0x5169A5;
                continue;
            }
            0x5169A5 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5169AA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_515530(&mut r) { self.gen_bt.push(0x5169AA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50D810, 0x5169AA);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x516A7F; continue; }
                pc = 0x5169B2;
                continue;
            }
            0x5169B2 => {
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                ecx = self.m.r32(edx.wrapping_add(0xD778));
                fl_a = ecx; fl_b = 0x1E8;
                eax = self.m.r32(esi.wrapping_add(0x90));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esi.wrapping_add(0x94));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5169E8; continue; }
                pc = 0x5169D3;
                continue;
            }
            0x5169D3 => {
                fl_a = ecx; fl_b = 0x1E9;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5169E4; continue; }
                pc = 0x5169DB;
                continue;
            }
            0x5169DB => {
                fl_a = self.m.r32(esi.wrapping_add(0x104)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5169E8; continue; }
                pc = 0x5169E4;
                continue;
            }
            0x5169E4 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5169ED;
                continue;
            }
            0x5169E8 => {
                ecx = 3;
                pc = 0x5169ED;
                continue;
            }
            0x5169ED => {
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                ecx = ecx ^ edx;
                fl_a = ecx; fl_b = 0;
                fl_a = ecx; fl_b = edx;
                ecx = ecx.wrapping_sub(edx);
                eax = edi;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 0xF;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_c = (((eax as i32) >> (4 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (4 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x23; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x516A11);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_515020(&mut r) { self.gen_bt.push(0x516A11); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50D810, 0x516A11);
                eax = ebx;
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x516A1A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_501980(&mut r) { self.gen_bt.push(0x516A1A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50D810, 0x516A1A);
                fl_a = self.m.r32(esi.wrapping_add(0x2D8)); fl_b = 0;
                ecx = self.m.r32(esi.wrapping_add(0x90));
                edi = self.m.r32(esi.wrapping_add(0x94));
                if fl_a == fl_b { pc = 0x516A7E; continue; }
                pc = 0x516A2F;
                continue;
            }
            0x516A2F => {
                edx = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(edx.wrapping_add(0x24));
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = 0x2D;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x516A58; continue; }
                pc = 0x516A3E;
                continue;
            }
            0x516A3E => {
                eax = ecx;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ebx = eax;
                ebx = ebx ^ edx;
                fl_a = ebx; fl_b = 0;
                fl_a = ebx; fl_b = edx;
                ebx = ebx.wrapping_sub(edx);
                eax = edi;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                let addo = eax;
                ebx = ebx.wrapping_add(eax);
                fl_a = ebx; fl_b = addo;
                fl_a = ebx; fl_b = 0x100000;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x516A7E; continue; }
                pc = 0x516A58;
                continue;
            }
            0x516A58 => {
                edx = self.m.r32(esi);
                eax = self.m.r32(edx.wrapping_add(0x44));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x516A65);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x516A65); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50D810, 0x516A65);
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = self.m.r32(edx.wrapping_add(0xD97C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x516A7E; continue; }
                pc = 0x516A74;
                continue;
            }
            0x516A74 => {
                self.m.w32(esi.wrapping_add(0x2D8), (0));
                pc = 0x516A7E;
                continue;
            }
            0x516A7E => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x516A7F;
                continue;
            }
            0x516A7F => {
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

    /// WA 0x50d820 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_50d820(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x50D820, 0);
        let mut pc = 0x50D820u32;
        loop {
            match pc {
            0x50D820 => {
                edx = self.m.r32(esp.wrapping_add(4));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50D82C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_516a90(&mut r) { self.gen_bt.push(0x50D82C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50D820, 0x50D82C);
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

    /// WA 0x50d830 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_50d830(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x50D830, 0);
        let mut pc = 0x50D830u32;
        loop {
            match pc {
            0x50D830 => {
                eax = self.m.r32(esi.wrapping_add(0x10));
                eax = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(eax.wrapping_add(0xD9B4)); fl_b = 0;
                if fl_a == fl_b { pc = 0x50D90C; continue; }
                pc = 0x50D843;
                continue;
            }
            0x50D843 => {
                ecx = (((self.m.r8(eax.wrapping_add(0xD9B1)) as u32) as u8 as i8 as i32) as u32);
                fl_a = ecx; fl_b = 2;
                ecx = ecx.wrapping_sub(2);
                fl_a = ecx; fl_b = 0x21;
                if fl_a < fl_b { pc = 0x50D90C; continue; }
                pc = 0x50D856;
                continue;
            }
            0x50D856 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x50D860;
                continue;
            }
            0x50D860 => {
                eax = self.m.r32(esi.wrapping_add(0x20));
                edx = self.m.r32(esi.wrapping_add(0x10));
                edx = self.m.r32(edx.wrapping_add(0x54C));
                ecx = self.m.r32(esi.wrapping_add(0x14));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                eax = eax & 0xFFFFFFFE;
                fl_a = eax; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x20), (eax));
                ecx = (self.m.r16(ecx.wrapping_add(eax.wrapping_mul(1))) as u32);
                let addo = 2;
                eax = eax.wrapping_add(2);
                fl_a = eax; fl_b = addo;
                fl_a = (((ecx & 0xFFFF) & (ecx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                self.m.w32(esi.wrapping_add(0x20), (eax));
                if fl_a != 0 { pc = 0x50D88B; continue; }
                pc = 0x50D887;
                continue;
            }
            0x50D887 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x50D899;
                continue;
            }
            0x50D88B => {
                ecx = (ecx & 0xFFFF);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = 2;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50D899);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x50D899); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50D830, 0x50D899);
                pc = 0x50D899;
                continue;
            }
            0x50D899 => {
                self.m.w32(edi.wrapping_add(0x774320), (eax));
                eax = self.m.r32(esi.wrapping_add(0x20));
                edx = self.m.r32(esi.wrapping_add(0x10));
                edx = self.m.r32(edx.wrapping_add(0x54C));
                ecx = self.m.r32(esi.wrapping_add(0x14));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                eax = eax & 0xFFFFFFFE;
                fl_a = eax; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x20), (eax));
                ecx = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                let addo = 2;
                eax = eax.wrapping_add(2);
                fl_a = eax; fl_b = addo;
                fl_a = (((ecx & 0xFFFF) & (ecx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                self.m.w32(esi.wrapping_add(0x20), (eax));
                if fl_a != 0 { pc = 0x50D8CA; continue; }
                pc = 0x50D8C6;
                continue;
            }
            0x50D8C6 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x50D8D8;
                continue;
            }
            0x50D8CA => {
                ecx = (ecx & 0xFFFF);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = 2;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50D8D8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x50D8D8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50D830, 0x50D8D8);
                pc = 0x50D8D8;
                continue;
            }
            0x50D8D8 => {
                self.m.w32(edi.wrapping_add(0x774324), (eax));
                eax = self.m.r32(esi.wrapping_add(0x20));
                edx = self.m.r32(esi.wrapping_add(0x14));
                let addo = 3;
                eax = eax.wrapping_add(3);
                fl_a = eax; fl_b = addo;
                eax = eax & 0xFFFFFFFC;
                fl_a = eax; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x20), (eax));
                ecx = self.m.r32(eax.wrapping_add(edx.wrapping_mul(1)));
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                self.m.w32(esi.wrapping_add(0x20), (eax));
                self.m.w32(edi.wrapping_add(0x774328), (ecx));
                let addo = 0xC;
                edi = edi.wrapping_add(0xC);
                fl_a = edi; fl_b = addo;
                fl_a = edi; fl_b = 0x258;
                if fl_a < fl_b { pc = 0x50D860; continue; }
                pc = 0x50D90B;
                continue;
            }
            0x50D90B => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x50D90C;
                continue;
            }
            0x50D90C => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x50d910 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_50d910(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x50D910, 0);
        let mut pc = 0x50D910u32;
        loop {
            match pc {
            0x50D910 => {
                eax = self.m.r32(ecx.wrapping_add(0x10));
                eax = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(eax.wrapping_add(0xD9B4)); fl_b = 0;
                if fl_a == fl_b { pc = 0x50D99C; continue; }
                pc = 0x50D91F;
                continue;
            }
            0x50D91F => {
                edx = (((self.m.r8(eax.wrapping_add(0xD9B1)) as u32) as u8 as i8 as i32) as u32);
                fl_a = edx; fl_b = 2;
                edx = edx.wrapping_sub(2);
                fl_a = edx; fl_b = 0x21;
                if fl_a < fl_b { pc = 0x50D99C; continue; }
                pc = 0x50D92E;
                continue;
            }
            0x50D92E => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ecx.wrapping_add(0x14);
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x50D934;
                continue;
            }
            0x50D934 => {
                ecx = self.m.r32(esi.wrapping_add(0x774320));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x50D953; continue; }
                pc = 0x50D93E;
                continue;
            }
            0x50D93E => {
                edx = (edx & !0xFFFF) | (((self.m.r16(ecx.wrapping_add(0xFC)) as u32)) & 0xFFFF);
                fl_c = (((((edx & 0xFFFF)) & 0xFFFF) as u64) >> (16 - 4)) as u32 & 1;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF).wrapping_shl(4 & 31)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                let addo = (((self.m.r16(ecx.wrapping_add(0x100)) as u32)) & 0xFFFF);
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF).wrapping_add((self.m.r16(ecx.wrapping_add(0x100)) as u32))) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = addo;
                ecx = (edx & 0xFFFF);
                pc = 0x50D953;
                continue;
            }
            0x50D953 => {
                ecx = (ecx & 0xFFFF);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50D95C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546070(&mut r) { self.gen_bt.push(0x50D95C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50D910, 0x50D95C);
                ecx = self.m.r32(esi.wrapping_add(0x774324));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x50D97B; continue; }
                pc = 0x50D966;
                continue;
            }
            0x50D966 => {
                edx = (edx & !0xFFFF) | (((self.m.r16(ecx.wrapping_add(0xFC)) as u32)) & 0xFFFF);
                fl_c = (((((edx & 0xFFFF)) & 0xFFFF) as u64) >> (16 - 4)) as u32 & 1;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF).wrapping_shl(4 & 31)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                let addo = (((self.m.r16(ecx.wrapping_add(0x100)) as u32)) & 0xFFFF);
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF).wrapping_add((self.m.r16(ecx.wrapping_add(0x100)) as u32))) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = addo;
                ecx = (edx & 0xFFFF);
                pc = 0x50D97B;
                continue;
            }
            0x50D97B => {
                ecx = (ecx & 0xFFFF);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50D984);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546070(&mut r) { self.gen_bt.push(0x50D984); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50D910, 0x50D984);
                edx = self.m.r32(esi.wrapping_add(0x774328));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50D990);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460b0(&mut r) { self.gen_bt.push(0x50D990); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50D910, 0x50D990);
                let addo = 0xC;
                esi = esi.wrapping_add(0xC);
                fl_a = esi; fl_b = addo;
                fl_a = esi; fl_b = 0x258;
                if fl_a < fl_b { pc = 0x50D934; continue; }
                pc = 0x50D99B;
                continue;
            }
            0x50D99B => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x50D99C;
                continue;
            }
            0x50D99C => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x50d9a0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_50d9a0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x50D9A0, 0);
        let mut pc = 0x50D9A0u32;
        loop {
            match pc {
            0x50D9A0 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                fl_a = esp; fl_b = 0xC;
                esp = esp.wrapping_sub(0xC);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                edx = self.m.r32(edi.wrapping_add(0x2C));
                eax = self.m.r32(edx.wrapping_add(0x24));
                fl_a = self.m.r32(eax.wrapping_add(0xD9B4)); fl_b = 0;
                if fl_a != fl_b { pc = 0x50D9D5; continue; }
                pc = 0x50D9BD;
                continue;
            }
            0x50D9BD => {
                ecx = self.m.r32(ebp.wrapping_add(0xC));
                edx = self.m.r32(ebp.wrapping_add(8));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50D9CC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_50dc00(&mut r) { self.gen_bt.push(0x50D9CC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50D9A0, 0x50D9CC);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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
            0x50D9D5 => {
                ecx = self.m.r32(eax.wrapping_add(0xD9B4));
                self.m.w32(edi.wrapping_add(0x6C), (ecx));
                eax = self.m.r32(edx.wrapping_add(0x24));
                ecx = self.m.r32(eax.wrapping_add(0xD9B4));
                eax = self.m.r32(edi.wrapping_add(0x44));
                fl_a = eax; fl_b = 0x79;
                self.m.w32(edi.wrapping_add(0x70), (ecx));
                if fl_a == fl_b { pc = 0x50DB9F; continue; }
                pc = 0x50D9F6;
                continue;
            }
            0x50D9F6 => {
                fl_a = eax; fl_b = 0x7D;
                if fl_a == fl_b { pc = 0x50DB9F; continue; }
                pc = 0x50D9FF;
                continue;
            }
            0x50D9FF => {
                fl_a = eax; fl_b = 0x6E;
                if fl_a == fl_b { pc = 0x50DB9F; continue; }
                pc = 0x50DA08;
                continue;
            }
            0x50DA08 => {
                fl_a = eax; fl_b = 0x6C;
                if fl_a == fl_b { pc = 0x50DB9F; continue; }
                pc = 0x50DA11;
                continue;
            }
            0x50DA11 => {
                eax = self.m.r32(edx.wrapping_add(0x24));
                ecx = (ecx & !0xFF) | (((self.m.r8(eax.wrapping_add(0xD9B1)) as u32)) & 0xFF);
                ebx = self.m.r32(ebp.wrapping_add(8));
                esi = (((ecx & 0xFF) as u8 as i8 as i32) as u32);
                fl_a = esi; fl_b = 2;
                esi = esi.wrapping_sub(2);
                fl_a = esi; fl_b = 0x21;
                self.m.w8(esp.wrapping_add(0x13), ((ecx & 0xFF)) as u8);
                if fl_a < fl_b { pc = 0x50DAE7; continue; }
                pc = 0x50DA30;
                continue;
            }
            0x50DA30 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x20)); fl_b = 0x12;
                if fl_a != fl_b { pc = 0x50DAE7; continue; }
                pc = 0x50DA3A;
                continue;
            }
            0x50DA3A => {
                esi = esi | 0xFFFFFFFF;
                fl_a = esi; fl_b = 0;
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = ((0x23) & 0xFF);
                if (fl_a as u8 as i8) < (fl_b as u8 as i8) { pc = 0x50DA53; continue; }
                pc = 0x50DA42;
                continue;
            }
            0x50DA42 => {
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = 0x3B;
                self.m.w32(esp.wrapping_add(0x14), (0x32));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x50DA5B; continue; }
                pc = 0x50DA53;
                continue;
            }
            0x50DA53 => {
                self.m.w32(esp.wrapping_add(0x14), (0x14));
                pc = 0x50DA5B;
                continue;
            }
            0x50DA5B => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = ecx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x50DAA6; continue; }
                pc = 0x50DA63;
                continue;
            }
            0x50DA63 => {
                eax = 0x774328;
                pc = 0x50DA68;
                continue;
            }
            0x50DA68 => {
                fl_a = self.m.r32(eax.wrapping_sub(8)); fl_b = edi;
                if fl_a != fl_b { pc = 0x50DA83; continue; }
                pc = 0x50DA6D;
                continue;
            }
            0x50DA6D => {
                fl_a = self.m.r32(eax.wrapping_sub(4)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x50DA83; continue; }
                pc = 0x50DA72;
                continue;
            }
            0x50DA72 => {
                ebx = self.m.r32(edx.wrapping_add(0x5CC));
                fl_a = ebx; fl_b = 1;
                ebx = ebx.wrapping_sub(1);
                fl_a = self.m.r32(eax); fl_b = ebx;
                if fl_a == fl_b { pc = 0x50DB33; continue; }
                pc = 0x50DA83;
                continue;
            }
            0x50DA83 => {
                fl_a = esi; fl_b = 0xFFFFFFFF;
                if fl_a != fl_b { pc = 0x50DA97; continue; }
                pc = 0x50DA88;
                continue;
            }
            0x50DA88 => {
                ebx = self.m.r32(edx.wrapping_add(0x5CC));
                fl_a = ebx; fl_b = 1;
                ebx = ebx.wrapping_sub(1);
                fl_a = self.m.r32(eax); fl_b = ebx;
                if fl_a >= fl_b { pc = 0x50DA97; continue; }
                pc = 0x50DA95;
                continue;
            }
            0x50DA95 => {
                esi = ecx;
                pc = 0x50DA97;
                continue;
            }
            0x50DA97 => {
                ebx = self.m.r32(ebp.wrapping_add(8));
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 0xC;
                eax = eax.wrapping_add(0xC);
                fl_a = eax; fl_b = addo;
                fl_a = ecx; fl_b = self.m.r32(esp.wrapping_add(0x14));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x50DA68; continue; }
                pc = 0x50DAA6;
                continue;
            }
            0x50DAA6 => {
                eax = esi.wrapping_add(esi.wrapping_mul(2));
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                self.m.w32(eax.wrapping_add(0x774320), (edi));
                self.m.w32(eax.wrapping_add(0x774324), (ebx));
                ecx = self.m.r32(edi.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x5CC));
                self.m.w32(eax.wrapping_add(0x774328), (edx));
                ecx = self.m.r32(edi.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = (((self.m.r8(edx.wrapping_add(0xD9B3)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x50DAE7; continue; }
                pc = 0x50DAD7;
                continue;
            }
            0x50DAD7 => {
                fl_a = self.m.r32(ebp.wrapping_add(0xC)); fl_b = 4;
                if fl_a == fl_b { pc = 0x50DAE7; continue; }
                pc = 0x50DADD;
                continue;
            }
            0x50DADD => {
                self.m.w32(eax.wrapping_add(0x774320), (0));
                pc = 0x50DAE7;
                continue;
            }
            0x50DAE7 => {
                eax = self.m.r32(edi.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(0x8148)); fl_b = 0;
                if fl_a == fl_b { pc = 0x50DB1E; continue; }
                pc = 0x50DAF3;
                continue;
            }
            0x50DAF3 => {
                eax = self.m.r32(edi.wrapping_add(0x94));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ecx = eax;
                eax = self.m.r32(edi.wrapping_add(0x90));
                ecx = ecx ^ edx;
                fl_a = ecx; fl_b = 0;
                fl_a = ecx; fl_b = edx;
                ecx = ecx.wrapping_sub(edx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 3;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_c = (((eax as i32) >> (2 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (2 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x6F; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50DB1E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ff020(&mut r) { self.gen_bt.push(0x50DB1E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50D9A0, 0x50DB1E);
                pc = 0x50DB1E;
                continue;
            }
            0x50DB1E => {
                edx = self.m.r32(ebp.wrapping_add(0xC));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50DB2A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ffed0(&mut r) { self.gen_bt.push(0x50DB2A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50D9A0, 0x50DB2A);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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
            0x50DB33 => {
                eax = self.m.r32(ebp.wrapping_add(0xC));
                fl_a = eax; fl_b = 4;
                ecx = self.m.r32(edi.wrapping_add(0x90));
                edx = self.m.r32(edi.wrapping_add(0x94));
                if fl_a == fl_b { pc = 0x50DB78; continue; }
                pc = 0x50DB47;
                continue;
            }
            0x50DB47 => {
                fl_a = eax; fl_b = 2;
                if fl_a != fl_b { pc = 0x50DB53; continue; }
                pc = 0x50DB4C;
                continue;
            }
            0x50DB4C => {
                fl_a = (((self.m.r8(esp.wrapping_add(0x13)) as u32)) & 0xFF); fl_b = ((0x23) & 0xFF);
                if (fl_a as u8 as i8) >= (fl_b as u8 as i8) { pc = 0x50DB78; continue; }
                pc = 0x50DB53;
                continue;
            }
            0x50DB53 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edx & edx; fl_b = 0;
                eax = (eax & !0xFF) | ((((fl_a as i32) <= 0) as u32) & 0xFF);
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                eax = eax & 0x20000;
                fl_a = eax; fl_b = 0;
                let addo = 0xFFFF0000;
                eax = eax.wrapping_add(0xFFFF0000);
                fl_a = eax; fl_b = addo;
                let addo = eax;
                { let v = (self.m.r32(edi.wrapping_add(0x88)).wrapping_add(eax)); self.m.w32(edi.wrapping_add(0x88), v); }
                fl_a = self.m.r32(edi.wrapping_add(0x88)); fl_b = addo;
                eax = (eax & !0xFF) | ((1) & 0xFF);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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
            0x50DB78 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx & ecx; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) <= 0) as u32) & 0xFF);
                eax = (eax & !0xFF) | ((1) & 0xFF);
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                edx = edx & 0x20000;
                fl_a = edx; fl_b = 0;
                let addo = 0xFFFF0000;
                edx = edx.wrapping_add(0xFFFF0000);
                fl_a = edx; fl_b = addo;
                let addo = edx;
                { let v = (self.m.r32(edi.wrapping_add(0x84)).wrapping_add(edx)); self.m.w32(edi.wrapping_add(0x84), v); }
                fl_a = self.m.r32(edi.wrapping_add(0x84)); fl_b = addo;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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
            0x50DB9F => {
                eax = self.m.r32(ebp.wrapping_add(0xC));
                ecx = self.m.r32(ebp.wrapping_add(8));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edi;
                self.m.w32(edi.wrapping_add(0x6C), (0x9999));
                self.m.w32(edi.wrapping_add(0x70), (0));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50DBBC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_50dc00(&mut r) { self.gen_bt.push(0x50DBBC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50D9A0, 0x50DBBC);
                ecx = self.m.r32(edi.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                edx = self.m.r32(edx.wrapping_add(0xD9B4));
                self.m.w32(edi.wrapping_add(0x6C), (edx));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                edx = self.m.r32(edx.wrapping_add(0xD9B4));
                self.m.w32(edi.wrapping_add(0x70), (edx));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = (((self.m.r8(edx.wrapping_add(0xD9B3)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x50DBF0; continue; }
                pc = 0x50DBE3;
                continue;
            }
            0x50DBE3 => {
                ecx = edx;
                fl_a = (((self.m.r8(ecx.wrapping_add(0xD9B1)) as u32)) & 0xFF); fl_b = ((0x23) & 0xFF);
                if (fl_a as u8 as i8) >= (fl_b as u8 as i8) { pc = 0x50DBF0; continue; }
                pc = 0x50DBEE;
                continue;
            }
            0x50DBEE => {
                eax = (eax & !0xFF) | ((1) & 0xFF);
                pc = 0x50DBF0;
                continue;
            }
            0x50DBF0 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

    /// WA 0x50dc00 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_50dc00(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x50DC00, 0);
        let mut pc = 0x50DC00u32;
        loop {
            match pc {
            0x50DC00 => {
                fl_a = esp; fl_b = 0x424;
                esp = esp.wrapping_sub(0x424);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x42C));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                fl_a = self.m.r32(esi.wrapping_add(0x44)); fl_b = 0x86;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a != fl_b { pc = 0x50DC74; continue; }
                pc = 0x50DC1C;
                continue;
            }
            0x50DC1C => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(0x45E0)); fl_b = 0;
                if fl_a != fl_b { pc = 0x50DC55; continue; }
                pc = 0x50DC28;
                continue;
            }
            0x50DC28 => {
                eax = self.m.r32(esi.wrapping_add(0x94));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ecx = eax;
                eax = self.m.r32(esi.wrapping_add(0x90));
                ecx = ecx ^ edx;
                fl_a = ecx; fl_b = 0;
                fl_a = ecx; fl_b = edx;
                ecx = ecx.wrapping_sub(edx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 3;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_c = (((eax as i32) >> (2 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (2 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x6A; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50DC55);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ff020(&mut r) { self.gen_bt.push(0x50DC55); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50DC00, 0x50DC55);
                pc = 0x50DC55;
                continue;
            }
            0x50DC55 => {
                edx = self.m.r32(esp.wrapping_add(0x43C));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50DC65);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ffed0(&mut r) { self.gen_bt.push(0x50DC65); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50DC00, 0x50DC65);
                pc = 0x50DC65;
                continue;
            }
            0x50DC65 => {
                eax = (eax & !0xFF) | ((1) & 0xFF);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x424;
                esp = esp.wrapping_add(0x424);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x50DC74 => {
                eax = self.m.r32(ebx.wrapping_add(0x30));
                fl_a = eax; fl_b = 0xB;
                if fl_a == fl_b { pc = 0x50DC81; continue; }
                pc = 0x50DC7C;
                continue;
            }
            0x50DC7C => {
                fl_a = eax; fl_b = 0xC;
                if fl_a != fl_b { pc = 0x50DC8A; continue; }
                pc = 0x50DC81;
                continue;
            }
            0x50DC81 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50DC86);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_515530(&mut r) { self.gen_bt.push(0x50DC86); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50DC00, 0x50DC86);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x50DC65; continue; }
                pc = 0x50DC8A;
                continue;
            }
            0x50DC8A => {
                eax = self.m.r32(esi.wrapping_add(0x84));
                ecx = self.m.r32(esi.wrapping_add(0x88));
                self.m.w32(esp.wrapping_add(0x18), (eax));
                eax = self.m.r32(esi.wrapping_add(0x90));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edi = eax;
                edi = edi ^ edx;
                fl_a = edi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x1C), (ecx));
                ecx = self.m.r32(esi.wrapping_add(0x94));
                fl_a = edi; fl_b = edx;
                edi = edi.wrapping_sub(edx);
                eax = ecx;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ebp = eax;
                ebp = ebp ^ edx;
                fl_a = ebp; fl_b = 0;
                fl_a = ebp; fl_b = edx;
                ebp = ebp.wrapping_sub(edx);
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(0x44)); fl_b = 0x73;
                edx = edi.wrapping_add(ebp.wrapping_mul(1));
                self.m.w32(esp.wrapping_add(0x10), (ecx));
                self.m.w32(esp.wrapping_add(0x14), (edx));
                self.m.w32(esi.wrapping_add(0x250), (ebx));
                self.m.w32(esi.wrapping_add(0x254), (ebx));
                self.m.w32(esi.wrapping_add(0x258), (ebx));
                if fl_a != fl_b { pc = 0x50DCF7; continue; }
                pc = 0x50DCDF;
                continue;
            }
            0x50DCDF => {
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x38));
                { let v = 0x80; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50DCED);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50DCED); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50DC00, 0x50DCED);
                self.m.w32(esi.wrapping_add(0x150), (1));
                pc = 0x50DCF7;
                continue;
            }
            0x50DCF7 => {
                ecx = self.m.r32(esi.wrapping_add(0x44));
                eax = ecx.wrapping_sub(0x6C);
                fl_a = eax; fl_b = 0x1D;
                if fl_a > fl_b { pc = 0x50E3BA; continue; }
                pc = 0x50DD06;
                continue;
            }
            0x50DD06 => {
                eax = (self.m.r8(eax.wrapping_add(0x50E4D4)) as u32);
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x50E4C0));
                continue;
            }
            0x50DD14 => {
                eax = self.m.r32(esp.wrapping_add(0x43C));
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                if fl_a == fl_b { pc = 0x50DECF; continue; }
                pc = 0x50DD24;
                continue;
            }
            0x50DD24 => {
                fl_a = eax; fl_b = 2;
                eax = eax.wrapping_sub(2);
                if fl_a == fl_b { pc = 0x50DD90; continue; }
                pc = 0x50DD29;
                continue;
            }
            0x50DD29 => {
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = 0xFFFF0000;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x50E3BA; continue; }
                pc = 0x50DD37;
                continue;
            }
            0x50DD37 => {
                eax = self.m.r32(esp.wrapping_add(0x1C));
                ecx = self.m.r32(esp.wrapping_add(0x18));
                let addo = 0x10000;
                eax = eax.wrapping_add(0x10000);
                fl_a = eax; fl_b = addo;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50DD4A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5018f0(&mut r) { self.gen_bt.push(0x50DD4A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50DC00, 0x50DD4A);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x50E3BA; continue; }
                pc = 0x50DD52;
                continue;
            }
            0x50DD52 => {
                eax = self.m.r32(esi.wrapping_add(0x44));
                fl_a = eax; fl_b = 0x79;
                if fl_a == fl_b { pc = 0x50DD64; continue; }
                pc = 0x50DD5A;
                continue;
            }
            0x50DD5A => {
                fl_a = eax; fl_b = 0x7E;
                if fl_a == fl_b { pc = 0x50DD64; continue; }
                pc = 0x50DD5F;
                continue;
            }
            0x50DD5F => {
                fl_a = eax; fl_b = 0x7D;
                if fl_a != fl_b { pc = 0x50DD6F; continue; }
                pc = 0x50DD64;
                continue;
            }
            0x50DD64 => {
                edx = self.m.r32(esi);
                eax = self.m.r32(edx.wrapping_add(0x38));
                { let v = 0x7A; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50DD6F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50DD6F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50DC00, 0x50DD6F);
                pc = 0x50DD6F;
                continue;
            }
            0x50DD6F => {
                self.m.w32(esi.wrapping_add(0x90), (ebx));
                self.m.w32(esi.wrapping_add(0x94), (ebx));
                self.m.w32(esi.wrapping_add(0x98), (ebx));
                eax = (eax & !0xFF) | ((1) & 0xFF);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x424;
                esp = esp.wrapping_add(0x424);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x50DD90 => {
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = (((self.m.r8(edx.wrapping_add(0xD970)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x50DE97; continue; }
                pc = 0x50DDA2;
                continue;
            }
            0x50DDA2 => {
                eax = self.m.r32(esp.wrapping_add(0x1C));
                ecx = self.m.r32(esp.wrapping_add(0x18));
                let addo = 0x10000;
                eax = eax.wrapping_add(0x10000);
                fl_a = eax; fl_b = addo;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50DDB5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5018f0(&mut r) { self.gen_bt.push(0x50DDB5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50DC00, 0x50DDB5);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x50DE97; continue; }
                pc = 0x50DDBD;
                continue;
            }
            0x50DDBD => {
                let addo = 1;
                { let v = (self.m.r32(esi.wrapping_add(0x3CC)).wrapping_add(1)); self.m.w32(esi.wrapping_add(0x3CC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x3CC)); fl_b = addo;
                edi = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(edi.wrapping_add(0x24));
                fl_a = self.m.r32(eax.wrapping_add(0xEF38)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x50E3BA; continue; }
                pc = 0x50DDD6;
                continue;
            }
            0x50DDD6 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50DDDB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53f100(&mut r) { self.gen_bt.push(0x50DDDB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50DC00, 0x50DDDB);
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                eax = self.m.r32(edx.wrapping_add(0xEF38));
                { let v = 0x664488; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x64946C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50DDF3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50DDF3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50DC00, 0x50DDF3);
                edi = self.m.r32(esi.wrapping_add(0x3CC));
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                { let v = 0x731; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50DE06);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_593180(&mut r) { self.gen_bt.push(0x50DE06); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50DC00, 0x50DE06);
                fl_a = (((self.m.r8(0x6B39C2) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                ebp = self.m.r32(edx.wrapping_add(0xEF38));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x664490; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a != fl_b { pc = 0x50DE30; continue; }
                pc = 0x50DE21;
                continue;
            }
            0x50DE21 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x64946C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50DE28);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50DE28); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50DC00, 0x50DE28);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                pc = 0x50E3BA;
                continue;
            }
            0x50DE30 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x3FFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x779428; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50DE41);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d12f1(&mut r) { self.gen_bt.push(0x50DE41); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50DC00, 0x50DE41);
                eax = self.m.r32(0x7A0ED8);
                let addo = 0x18;
                esp = esp.wrapping_add(0x18);
                fl_a = esp; fl_b = addo;
                fl_a = eax; fl_b = ebx;
                if fl_a != fl_b { pc = 0x50DE5D; continue; }
                pc = 0x50DE4D;
                continue;
            }
            0x50DE4D => {
                let tgt = self.m.r32(0x61A2EC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50DE53);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50DE53); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50DC00, 0x50DE53);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50DE58);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_592280(&mut r) { self.gen_bt.push(0x50DE58); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50DC00, 0x50DE58);
                self.m.w32(0x7A0ED8, (eax));
                pc = 0x50DE5D;
                continue;
            }
            0x50DE5D => {
                fl_a = (((self.m.r8(0x779428) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                ecx = 0x779428;
                if fl_a == fl_b { pc = 0x50DE83; continue; }
                pc = 0x50DE6A;
                continue;
            }
            0x50DE6A => {
                pc = 0x50DE70;
                continue;
            }
            0x50DE70 => {
                edx = (self.m.r8(ecx) as u32);
                edx = (edx & !0xFF) | (((self.m.r8(edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x100)) as u32)) & 0xFF);
                self.m.w8(ecx, ((edx & 0xFF)) as u8);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = (((self.m.r8(ecx) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a != fl_b { pc = 0x50DE70; continue; }
                pc = 0x50DE83;
                continue;
            }
            0x50DE83 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x779428; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x649468);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50DE8F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50DE8F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50DC00, 0x50DE8F);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                pc = 0x50E3BA;
                continue;
            }
            0x50DE97 => {
                fl_a = self.m.r32(esi.wrapping_add(0x44)); fl_b = 0x6C;
                if fl_a == fl_b { pc = 0x50DEA8; continue; }
                pc = 0x50DE9D;
                continue;
            }
            0x50DE9D => {
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x38));
                { let v = 0x7A; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50DEA8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50DEA8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50DC00, 0x50DEA8);
                pc = 0x50DEA8;
                continue;
            }
            0x50DEA8 => {
                self.m.w32(esi.wrapping_add(0x90), (ebx));
                self.m.w32(esi.wrapping_add(0x94), (ebx));
                self.m.w32(esi.wrapping_add(0x98), (ebx));
                self.m.w32(esi.wrapping_add(0x3CC), (ebx));
                eax = (eax & !0xFF) | ((1) & 0xFF);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x424;
                esp = esp.wrapping_add(0x424);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x50DECF => {
                fl_a = ecx; fl_b = 0x79;
                if fl_a != fl_b { pc = 0x50DEE5; continue; }
                pc = 0x50DED4;
                continue;
            }
            0x50DED4 => {
                eax = self.m.r32(esp.wrapping_add(0x438));
                fl_a = self.m.r32(eax.wrapping_add(0x30)); fl_b = 2;
                if fl_a == fl_b { pc = 0x50E3BA; continue; }
                pc = 0x50DEE5;
                continue;
            }
            0x50DEE5 => {
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                self.m.w32(esi.wrapping_add(0x98), (ebx));
                self.m.w32(esi.wrapping_add(0x90), (ebx));
                self.m.w32(esi.wrapping_add(0x94), (ebx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50DEFF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53f320(&mut r) { self.gen_bt.push(0x50DEFF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50DC00, 0x50DEFF);
                eax = eax & 0xFF;
                fl_a = eax; fl_b = 0;
                edx = 0;
                fl_a = 0; fl_b = 0;
                ecx = 3;
                { let n = ((edx as u64) << 32) | eax as u64; let d = ecx as u64; if d == 0 { return Err(Gap::Insn(0x50DF0B)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                eax = self.m.r32(esi.wrapping_add(0xFC));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                fl_c = ((ecx as u64) >> (32 - 4)) as u32 & 1;
                ecx = ecx.wrapping_shl(4 & 31);
                fl_a = ecx; fl_b = 0;
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                eax = self.m.r32(esi.wrapping_add(0x2C));
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = esi;
                let addo = 0x26;
                edx = edx.wrapping_add(0x26);
                fl_a = edx; fl_b = addo;
                edx = edx.wrapping_add(ecx.wrapping_mul(4));
                ecx = self.m.r32(eax.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x76F4));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50DF38);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_515020(&mut r) { self.gen_bt.push(0x50DF38); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50DC00, 0x50DF38);
                eax = (eax & !0xFF) | ((1) & 0xFF);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x424;
                esp = esp.wrapping_add(0x424);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x50DF47 => {
                fl_a = edi; fl_b = self.m.r32(esi.wrapping_add(0x240));
                self.m.w32(esi.wrapping_add(0x3CC), (ebx));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x50DF5B; continue; }
                pc = 0x50DF55;
                continue;
            }
            0x50DF55 => {
                self.m.w32(esi.wrapping_add(0x240), (edi));
                pc = 0x50DF5B;
                continue;
            }
            0x50DF5B => {
                fl_a = ebp; fl_b = self.m.r32(esi.wrapping_add(0x244));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x50DF69; continue; }
                pc = 0x50DF63;
                continue;
            }
            0x50DF63 => {
                self.m.w32(esi.wrapping_add(0x244), (ebp));
                pc = 0x50DF69;
                continue;
            }
            0x50DF69 => {
                eax = self.m.r32(esp.wrapping_add(0x14));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ecx = eax;
                ecx = ecx ^ edx;
                fl_a = ecx; fl_b = 0;
                fl_a = ecx; fl_b = edx;
                ecx = ecx.wrapping_sub(edx);
                eax = 0x2AAAAAAB;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = edx;
                fl_c = (eax >> (31 - 1)) & 1;
                eax = (eax >> (0x1F & 31));
                fl_a = eax; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                let addo = eax;
                { let v = (self.m.r32(esi.wrapping_add(0x210)).wrapping_add(eax)); self.m.w32(esi.wrapping_add(0x210), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x210)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0x210));
                fl_a = eax; fl_b = 0x10000;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x50DF9F; continue; }
                pc = 0x50DF95;
                continue;
            }
            0x50DF95 => {
                self.m.w32(esi.wrapping_add(0x210), (0x10000));
                pc = 0x50DF9F;
                continue;
            }
            0x50DF9F => {
                eax = self.m.r32(esp.wrapping_add(0x43C));
                fl_a = eax; fl_b = 1;
                if fl_a == fl_b { pc = 0x50DFB0; continue; }
                pc = 0x50DFAB;
                continue;
            }
            0x50DFAB => {
                fl_a = eax; fl_b = 3;
                if fl_a != fl_b { pc = 0x50DFBD; continue; }
                pc = 0x50DFB0;
                continue;
            }
            0x50DFB0 => {
                ecx = self.m.r32(esp.wrapping_add(0x438));
                fl_a = self.m.r32(ecx.wrapping_add(0x30)); fl_b = 2;
                if fl_a != fl_b { pc = 0x50DFBF; continue; }
                pc = 0x50DFBD;
                continue;
            }
            0x50DFBD => {
                ebp = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x50DFBF;
                continue;
            }
            0x50DFBF => {
                edi = self.m.r32(esi.wrapping_add(0x2C));
                edx = self.m.r32(edi.wrapping_add(0x24));
                eax = self.m.r32(edx.wrapping_add(0xD778));
                fl_a = eax; fl_b = 0x14;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x50DFDC; continue; }
                pc = 0x50DFD0;
                continue;
            }
            0x50DFD0 => {
                fl_a = self.m.r32(esi.wrapping_add(0x15C)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x50E19F; continue; }
                pc = 0x50DFDC;
                continue;
            }
            0x50DFDC => {
                fl_a = eax; fl_b = 0x1D;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x50DFF6; continue; }
                pc = 0x50DFE1;
                continue;
            }
            0x50DFE1 => {
                ecx = self.m.r32(edi.wrapping_add(0x528));
                edx = 0xFFF80001;
                fl_a = edx; fl_b = self.m.r32(ecx.wrapping_add(0x22C));
                edx = edx.wrapping_sub(self.m.r32(ecx.wrapping_add(0x22C)));
                let addo = edx;
                ebp = ebp.wrapping_add(edx);
                fl_a = ebp; fl_b = addo;
                pc = 0x50E009;
                continue;
            }
            0x50DFF6 => {
                fl_a = eax; fl_b = 9;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x50E003; continue; }
                pc = 0x50DFFB;
                continue;
            }
            0x50DFFB => {
                fl_a = ebp; fl_b = 0x80000;
                ebp = ebp.wrapping_sub(0x80000);
                pc = 0x50E009;
                continue;
            }
            0x50E003 => {
                fl_a = ebp; fl_b = 0x70000;
                ebp = ebp.wrapping_sub(0x70000);
                pc = 0x50E009;
                continue;
            }
            0x50E009 => {
                fl_a = eax; fl_b = 0xE0;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x50E034; continue; }
                pc = 0x50E010;
                continue;
            }
            0x50E010 => {
                eax = self.m.r32(esi.wrapping_add(0x15C));
                { let p = (eax as i32 as i64) * (ebp as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                ecx = 0x38E38E39;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                self.m.w32(esp.wrapping_add(0x20), (eax));
                eax = edx;
                fl_c = (((eax as i32) >> (2 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (2 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                pc = 0x50E064;
                continue;
            }
            0x50E034 => {
                ecx = self.m.r32(esi.wrapping_add(0x15C));
                edx = 0;
                fl_a = 0; fl_b = 0;
                ecx = ecx.wrapping_mul(ebp);
                fl_a = eax; fl_b = 0x13;
                edx = (edx & !0xFF) | ((((fl_a as i32) < (fl_b as i32)) as u32) & 0xFF);
                eax = 0x38E38E39;
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                edx = edx & 0x120000;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                fl_c = (((ecx as i32) >> (16 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (0x10 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                fl_c = (((edx as i32) >> (2 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (2 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = edx;
                fl_c = (eax >> (31 - 1)) & 1;
                eax = (eax >> (0x1F & 31));
                fl_a = eax; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                pc = 0x50E064;
                continue;
            }
            0x50E064 => {
                fl_a = eax; fl_b = 1;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x50E19F; continue; }
                pc = 0x50E06D;
                continue;
            }
            0x50E06D => {
                fl_a = self.m.r32(edi.wrapping_add(0x45D8)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x50E167; continue; }
                pc = 0x50E079;
                continue;
            }
            0x50E079 => {
                edx = self.m.r32(edi.wrapping_add(0x5F0));
                edx = edx.wrapping_mul(eax);
                eax = self.m.r32(edi.wrapping_add(0x24));
                fl_a = (((self.m.r8(eax.wrapping_add(0xD94A)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x50E093; continue; }
                pc = 0x50E08D;
                continue;
            }
            0x50E08D => {
                let addo = edx;
                { let v = (self.m.r32(esi.wrapping_add(0x188)).wrapping_add(edx)); self.m.w32(esi.wrapping_add(0x188), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x188)); fl_b = addo;
                pc = 0x50E093;
                continue;
            }
            0x50E093 => {
                fl_a = edx; fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x50E167; continue; }
                pc = 0x50E09B;
                continue;
            }
            0x50E09B => {
                ecx = self.m.r32(esi.wrapping_add(0x100));
                eax = self.m.r32(esi.wrapping_add(0xFC));
                ecx = ecx.wrapping_mul(0x9C);
                eax = eax.wrapping_mul(0x51C);
                let addo = edi;
                ecx = ecx.wrapping_add(edi);
                fl_a = ecx; fl_b = addo;
                ebp = eax.wrapping_add(ecx.wrapping_mul(1));
                eax = self.m.r32(ebp.wrapping_add(0x40EC));
                fl_a = eax; fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x50E167; continue; }
                pc = 0x50E0C6;
                continue;
            }
            0x50E0C6 => {
                ecx = eax;
                fl_a = ecx; fl_b = edx;
                ecx = ecx.wrapping_sub(edx);
                if (fl_a.wrapping_sub(fl_b) as i32) >= 0 { pc = 0x50E0CE; continue; }
                pc = 0x50E0CC;
                continue;
            }
            0x50E0CC => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x50E0CE;
                continue;
            }
            0x50E0CE => {
                edx = self.m.r32(edi.wrapping_add(0x24));
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                fl_a = (((self.m.r8(edx.wrapping_add(0xD94A)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a != fl_b { pc = 0x50E0E1; continue; }
                pc = 0x50E0DB;
                continue;
            }
            0x50E0DB => {
                let addo = eax;
                { let v = (self.m.r32(esi.wrapping_add(0x188)).wrapping_add(eax)); self.m.w32(esi.wrapping_add(0x188), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x188)); fl_b = addo;
                pc = 0x50E0E1;
                continue;
            }
            0x50E0E1 => {
                let addo = eax;
                { let v = (self.m.r32(ebp.wrapping_add(0x40E4)).wrapping_add(eax)); self.m.w32(ebp.wrapping_add(0x40E4), v); }
                fl_a = self.m.r32(ebp.wrapping_add(0x40E4)); fl_b = addo;
                edx = self.m.r32(esi.wrapping_add(0x100));
                edi = self.m.r32(esi.wrapping_add(0xFC));
                edx = edx.wrapping_mul(0x9C);
                edi = edi.wrapping_mul(0x51C);
                let addo = edi;
                edx = edx.wrapping_add(edi);
                fl_a = edx; fl_b = addo;
                edi = self.m.r32(esi.wrapping_add(0x2C));
                self.m.w32(edx.wrapping_add(edi.wrapping_mul(1)).wrapping_add(0x40EC), (ecx));
                fl_a = self.m.r32(esi.wrapping_add(0x184)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x50E119; continue; }
                pc = 0x50E113;
                continue;
            }
            0x50E113 => {
                self.m.w32(esi.wrapping_add(0x180), (ebx));
                pc = 0x50E119;
                continue;
            }
            0x50E119 => {
                fl_a = eax; fl_b = ebx;
                if fl_a == fl_b { pc = 0x50E167; continue; }
                pc = 0x50E11D;
                continue;
            }
            0x50E11D => {
                ecx = self.m.r32(esi.wrapping_add(0xFC));
                edx = self.m.r32(esi.wrapping_add(0x100));
                self.m.w32(esp.wrapping_add(0x30), (eax));
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(0x44)); fl_b = 0x6D;
                self.m.w32(esp.wrapping_add(0x28), (ecx));
                eax = (eax & !0xFF) | (((fl_a != fl_b) as u32) & 0xFF);
                ecx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x2C), (edx));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx.wrapping_add(0x14);
                self.m.w32(esp.wrapping_add(0x38), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50E14D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x50E14D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50DC00, 0x50E14D);
                fl_a = eax; fl_b = ebx;
                if fl_a == fl_b { pc = 0x50E167; continue; }
                pc = 0x50E151;
                continue;
            }
            0x50E151 => {
                edx = self.m.r32(eax);
                edx = self.m.r32(edx.wrapping_add(8));
                ecx = esp.wrapping_add(0x28);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x408; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x48; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50E167);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50E167); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50DC00, 0x50E167);
                pc = 0x50E167;
                continue;
            }
            0x50E167 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                edx = self.m.r32(esp.wrapping_add(0x1C));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(eax.wrapping_add(0x45DC)); fl_b = ebx;
                { let v = 0x1999; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = (ecx & !0xFF) | (((fl_a != fl_b) as u32) & 0xFF);
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x70000;
                edx = edx.wrapping_add(0x70000);
                fl_a = edx; fl_b = addo;
                eax = 0xE0000;
                let addo = 0x76;
                ecx = ecx.wrapping_add(0x76);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x24));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50E19F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547c30(&mut r) { self.gen_bt.push(0x50E19F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50DC00, 0x50E19F);
                pc = 0x50E19F;
                continue;
            }
            0x50E19F => {
                eax = self.m.r32(esp.wrapping_add(0x438));
                fl_a = self.m.r32(eax.wrapping_add(0x30)); fl_b = 1;
                if fl_a != fl_b { pc = 0x50E2E6; continue; }
                pc = 0x50E1B0;
                continue;
            }
            0x50E1B0 => {
                eax = 0x66666667;
                { let p = (eax as i32 as i64) * (self.m.r32(esp.wrapping_add(0x10)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                fl_c = (((edx as i32) >> (3 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (3 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = edx;
                fl_c = (eax >> (31 - 1)) & 1;
                eax = (eax >> (0x1F & 31));
                fl_a = eax; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = self.m.r32(esi.wrapping_add(0x240)); fl_b = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x50E2E6; continue; }
                pc = 0x50E1D4;
                continue;
            }
            0x50E1D4 => {
                edi = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(edi.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 0x1F;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x50E1F1; continue; }
                pc = 0x50E1E3;
                continue;
            }
            0x50E1E3 => {
                edx = self.m.r32(edi.wrapping_add(0x528));
                eax = self.m.r32(edx.wrapping_add(0x22C));
                pc = 0x50E1F3;
                continue;
            }
            0x50E1F1 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x50E1F3;
                continue;
            }
            0x50E1F3 => {
                let addo = 0x80000;
                eax = eax.wrapping_add(0x80000);
                fl_a = eax; fl_b = addo;
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = eax;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x50E2E6; continue; }
                pc = 0x50E202;
                continue;
            }
            0x50E202 => {
                eax = self.m.r32(esp.wrapping_add(0x43C));
                fl_a = eax; fl_b = 4;
                if fl_a == fl_b { pc = 0x50E217; continue; }
                pc = 0x50E20E;
                continue;
            }
            0x50E20E => {
                fl_a = eax; fl_b = 2;
                if fl_a != fl_b { pc = 0x50E2B0; continue; }
                pc = 0x50E217;
                continue;
            }
            0x50E217 => {
                fl_a = self.m.r32(ecx.wrapping_add(0xEF38)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x50E2B0; continue; }
                pc = 0x50E223;
                continue;
            }
            0x50E223 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50E228);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53f100(&mut r) { self.gen_bt.push(0x50E228); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50DC00, 0x50E228);
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                edx = self.m.r32(ecx.wrapping_add(0xEF38));
                { let v = 0x664488; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x64946C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50E240);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50E240); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50DC00, 0x50E240);
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                edi = self.m.r32(ecx.wrapping_add(0xEF38));
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                { let v = 0x732; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50E259);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_593180(&mut r) { self.gen_bt.push(0x50E259); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50DC00, 0x50E259);
                fl_a = (((self.m.r8(0x6B39C2) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a != fl_b { pc = 0x50E265; continue; }
                pc = 0x50E261;
                continue;
            }
            0x50E261 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x50E28F;
                continue;
            }
            0x50E265 => {
                { let v = 0x3FFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x779428; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50E275);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d34f0(&mut r) { self.gen_bt.push(0x50E275); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50DC00, 0x50E275);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50E27D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_592300(&mut r) { self.gen_bt.push(0x50E27D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50DC00, 0x50E27D);
                ecx = eax;
                eax = 0x779428;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50E289);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_439400(&mut r) { self.gen_bt.push(0x50E289); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50DC00, 0x50E289);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x779428; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x50E28F;
                continue;
            }
            0x50E28F => {
                let tgt = self.m.r32(0x649468);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50E295);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50E295); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50DC00, 0x50E295);
                edx = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(edx.wrapping_add(0x24));
                ecx = self.m.r32(eax.wrapping_add(0xEF38));
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xA; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x6492D4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50E2AD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50E2AD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50DC00, 0x50E2AD);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                pc = 0x50E2B0;
                continue;
            }
            0x50E2B0 => {
                edx = self.m.r32(esi);
                eax = self.m.r32(edx.wrapping_add(0x38));
                { let v = 0x76; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                self.m.w32(esi.wrapping_add(0x23C), (1));
                self.m.w32(esi.wrapping_add(0x98), (ebx));
                self.m.w32(esi.wrapping_add(0x90), (ebx));
                self.m.w32(esi.wrapping_add(0x94), (ebx));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50E2D7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50E2D7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50DC00, 0x50E2D7);
                eax = (eax & !0xFF) | ((1) & 0xFF);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x424;
                esp = esp.wrapping_add(0x424);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x50E2E6 => {
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = 0x30000;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x50E3BA; continue; }
                pc = 0x50E2F4;
                continue;
            }
            0x50E2F4 => {
                fl_a = self.m.r32(esi.wrapping_add(0x1A0)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x50E3BA; continue; }
                pc = 0x50E300;
                continue;
            }
            0x50E300 => {
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50E308);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53f320(&mut r) { self.gen_bt.push(0x50E308); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50DC00, 0x50E308);
                eax = eax & 0xFF;
                fl_a = eax; fl_b = 0;
                edx = 0;
                fl_a = 0; fl_b = 0;
                ecx = 6;
                { let n = ((edx as u64) << 32) | eax as u64; let d = ecx as u64; if d == 0 { return Err(Gap::Insn(0x50E314)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                eax = self.m.r32(esi.wrapping_add(0xFC));
                ecx = eax;
                fl_c = ((ecx as u64) >> (32 - 4)) as u32 & 1;
                ecx = ecx.wrapping_shl(4 & 31);
                fl_a = ecx; fl_b = 0;
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                eax = self.m.r32(esi.wrapping_add(0x2C));
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = esi;
                let addo = 0x23;
                edx = edx.wrapping_add(0x23);
                fl_a = edx; fl_b = addo;
                edx = edx.wrapping_add(ecx.wrapping_mul(4));
                ecx = self.m.r32(eax.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x76F4));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50E342);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_515020(&mut r) { self.gen_bt.push(0x50E342); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50DC00, 0x50E342);
                self.m.w32(esi.wrapping_add(0x1A0), (0xC));
                pc = 0x50E3BA;
                continue;
            }
            0x50E34E => {
                eax = 0x66666667;
                { let p = (eax as i32 as i64) * (self.m.r32(esp.wrapping_add(0x14)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                fl_c = (((edx as i32) >> (2 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (2 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = edx;
                fl_c = (eax >> (31 - 1)) & 1;
                eax = (eax >> (0x1F & 31));
                fl_a = eax; fl_b = 0;
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x23; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50E36D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_515020(&mut r) { self.gen_bt.push(0x50E36D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50DC00, 0x50E36D);
                pc = 0x50E3BA;
                continue;
            }
            0x50E36F => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                ecx = self.m.r32(ecx.wrapping_add(0xD778));
                fl_a = ecx; fl_b = 0x5D;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x50E3BA; continue; }
                pc = 0x50E380;
                continue;
            }
            0x50E380 => {
                fl_a = self.m.r32(esp.wrapping_add(0x43C)); fl_b = 3;
                if fl_a != fl_b { pc = 0x50E3BA; continue; }
                pc = 0x50E38A;
                continue;
            }
            0x50E38A => {
                edx = self.m.r32(eax.wrapping_add(0x5CC));
                fl_a = edx; fl_b = self.m.r32(esi.wrapping_add(0x33C));
                edx = edx.wrapping_sub(self.m.r32(esi.wrapping_add(0x33C)));
                fl_a = edx; fl_b = 0xA;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x50E3BA; continue; }
                pc = 0x50E39B;
                continue;
            }
            0x50E39B => {
                fl_a = ecx; fl_b = 0xAF;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x50E3B0; continue; }
                pc = 0x50E3A3;
                continue;
            }
            0x50E3A3 => {
                eax = self.m.r32(esp.wrapping_add(0x438));
                fl_a = self.m.r32(eax.wrapping_add(0x30)); fl_b = 1;
                if fl_a == fl_b { pc = 0x50E3BA; continue; }
                pc = 0x50E3B0;
                continue;
            }
            0x50E3B0 => {
                self.m.w32(esi.wrapping_add(0x33C), (0xFFFFFFFF));
                pc = 0x50E3BA;
                continue;
            }
            0x50E3BA => {
                ebp = self.m.r32(esp.wrapping_add(0x43C));
                ecx = self.m.r32(esp.wrapping_add(0x438));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50E3D1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ffed0(&mut r) { self.gen_bt.push(0x50E3D1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50DC00, 0x50E3D1);
                ecx = self.m.r32(esi.wrapping_add(0x44));
                fl_a = ecx; fl_b = 0x7F;
                edi = self.m.r32(esi.wrapping_add(0x90));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x50E436; continue; }
                pc = 0x50E3DF;
                continue;
            }
            0x50E3DF => {
                fl_a = ecx; fl_b = 0x81;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x50E3EF; continue; }
                pc = 0x50E3E7;
                continue;
            }
            0x50E3E7 => {
                fl_a = ecx; fl_b = 0x89;
                if fl_a != fl_b { pc = 0x50E436; continue; }
                pc = 0x50E3EF;
                continue;
            }
            0x50E3EF => {
                fl_a = ebp; fl_b = 1;
                if fl_a != fl_b { pc = 0x50E402; continue; }
                pc = 0x50E3F4;
                continue;
            }
            0x50E3F4 => {
                edx = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(edx.wrapping_add(0x24));
                fl_a = (((self.m.r8(eax.wrapping_add(0xD966)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x50E436; continue; }
                pc = 0x50E402;
                continue;
            }
            0x50E402 => {
                eax = edi;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = eax; fl_b = 0x50000;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x50E423; continue; }
                pc = 0x50E410;
                continue;
            }
            0x50E410 => {
                edx = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(edx.wrapping_add(0x24));
                fl_a = (((self.m.r8(eax.wrapping_add(0xD965)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                eax = 0x80;
                if (fl_a as u8 as i8) >= (fl_b as u8 as i8) { pc = 0x50E428; continue; }
                pc = 0x50E423;
                continue;
            }
            0x50E423 => {
                eax = 0x7F;
                pc = 0x50E428;
                continue;
            }
            0x50E428 => {
                fl_a = ecx; fl_b = eax;
                if fl_a == fl_b { pc = 0x50E436; continue; }
                pc = 0x50E42C;
                continue;
            }
            0x50E42C => {
                edx = self.m.r32(esi);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(0x38));
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50E436);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50E436); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50DC00, 0x50E436);
                pc = 0x50E436;
                continue;
            }
            0x50E436 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x5CC));
                edx = ecx;
                fl_a = edx; fl_b = self.m.r32(esi.wrapping_add(0x1A4));
                edx = edx.wrapping_sub(self.m.r32(esi.wrapping_add(0x1A4)));
                fl_a = edx; fl_b = 0xA;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x50E48F; continue; }
                pc = 0x50E44C;
                continue;
            }
            0x50E44C => {
                edx = self.m.r32(esi.wrapping_add(0x44));
                fl_a = edx; fl_b = 0x79;
                if fl_a == fl_b { pc = 0x50E48F; continue; }
                pc = 0x50E454;
                continue;
            }
            0x50E454 => {
                fl_a = edx; fl_b = 0x7D;
                if fl_a == fl_b { pc = 0x50E48F; continue; }
                pc = 0x50E459;
                continue;
            }
            0x50E459 => {
                fl_a = edi; fl_b = 0xFFFF999A;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x50E471; continue; }
                pc = 0x50E461;
                continue;
            }
            0x50E461 => {
                self.m.w32(esi.wrapping_add(0x1A4), (ecx));
                self.m.w32(esi.wrapping_add(0x1A8), (0xFFFFFFFF));
                pc = 0x50E471;
                continue;
            }
            0x50E471 => {
                fl_a = edi; fl_b = 0x6666;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x50E48F; continue; }
                pc = 0x50E479;
                continue;
            }
            0x50E479 => {
                ecx = self.m.r32(eax.wrapping_add(0x5CC));
                self.m.w32(esi.wrapping_add(0x1A4), (ecx));
                self.m.w32(esi.wrapping_add(0x1A8), (1));
                pc = 0x50E48F;
                continue;
            }
            0x50E48F => {
                edx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 0x5D;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x50DC65; continue; }
                pc = 0x50E49F;
                continue;
            }
            0x50E49F => {
                eax = self.m.r32(esp.wrapping_add(0x438));
                fl_a = self.m.r32(eax.wrapping_add(0x30)); fl_b = 3;
                if fl_a != fl_b { pc = 0x50DC65; continue; }
                pc = 0x50E4B0;
                continue;
            }
            0x50E4B0 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = (eax & !0xFF) | ((0) & 0xFF);
                fl_a = 0; fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x424;
                esp = esp.wrapping_add(0x424);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x50e500 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_50e500(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x50E500, 0);
        let mut pc = 0x50E500u32;
        loop {
            match pc {
            0x50E500 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(ecx.wrapping_add(0x37C));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(ecx.wrapping_add(0x378));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ebx;
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                eax = esi;
                edx = 0xCCC;
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                edi = (edi >> 16) | (edx.wrapping_shl(16));
                fl_a = edi; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = esi;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = eax; fl_b = 0x20C;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x50E562; continue; }
                pc = 0x50E534;
                continue;
            }
            0x50E534 => {
                eax = edi;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = eax; fl_b = 0x20C;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x50E558; continue; }
                pc = 0x50E542;
                continue;
            }
            0x50E542 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edi & edi; fl_b = 0;
                eax = (eax & !0xFF) | ((((fl_a as i32) >= 0) as u32) & 0xFF);
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                eax = eax & 0xFFFFFBE8;
                fl_a = eax; fl_b = 0;
                let addo = 0x20C;
                eax = eax.wrapping_add(0x20C);
                fl_a = eax; fl_b = addo;
                edi = eax;
                pc = 0x50E558;
                continue;
            }
            0x50E558 => {
                let addo = edi;
                ebp = ebp.wrapping_add(edi);
                fl_a = ebp; fl_b = addo;
                self.m.w32(ecx.wrapping_add(0x378), (ebp));
                pc = 0x50E568;
                continue;
            }
            0x50E562 => {
                self.m.w32(ecx.wrapping_add(0x378), (ebx));
                pc = 0x50E568;
                continue;
            }
            0x50E568 => {
                ebx = self.m.r32(ecx.wrapping_add(0x384));
                ebp = self.m.r32(ecx.wrapping_add(0x380));
                esi = ebx;
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                eax = esi;
                edx = 0xCCC;
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                edi = eax;
                edi = (edi >> 16) | (edx.wrapping_shl(16));
                fl_a = edi; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = esi;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = eax; fl_b = 0x20C;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x50E5C9; continue; }
                pc = 0x50E598;
                continue;
            }
            0x50E598 => {
                eax = edi;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = eax; fl_b = 0x20C;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x50E5BC; continue; }
                pc = 0x50E5A6;
                continue;
            }
            0x50E5A6 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edi & edi; fl_b = 0;
                eax = (eax & !0xFF) | ((((fl_a as i32) >= 0) as u32) & 0xFF);
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                eax = eax & 0xFFFFFBE8;
                fl_a = eax; fl_b = 0;
                let addo = 0x20C;
                eax = eax.wrapping_add(0x20C);
                fl_a = eax; fl_b = addo;
                edi = eax;
                pc = 0x50E5BC;
                continue;
            }
            0x50E5BC => {
                let addo = edi;
                ebp = ebp.wrapping_add(edi);
                fl_a = ebp; fl_b = addo;
                self.m.w32(ecx.wrapping_add(0x380), (ebp));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x50E5C9 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ecx.wrapping_add(0x380), (ebx));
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

    /// WA 0x50e5e0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_50e5e0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x50E5E0, 0);
        let mut pc = 0x50E5E0u32;
        loop {
            match pc {
            0x50E5E0 => {
                fl_a = self.m.r32(eax.wrapping_add(0x104)); fl_b = 0;
                if fl_a == fl_b { pc = 0x50E628; continue; }
                pc = 0x50E5E9;
                continue;
            }
            0x50E5E9 => {
                fl_a = self.m.r32(eax.wrapping_add(0x108)); fl_b = 0;
                if fl_a != fl_b { pc = 0x50E628; continue; }
                pc = 0x50E5F2;
                continue;
            }
            0x50E5F2 => {
                ecx = self.m.r32(eax.wrapping_add(0xFC));
                edx = self.m.r32(eax.wrapping_add(0x100));
                ecx = ecx.wrapping_mul(0x51C);
                edx = edx.wrapping_mul(0x9C);
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                edx = self.m.r32(eax.wrapping_add(0x2C));
                fl_a = self.m.r32(ecx.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x4128)); fl_b = 0;
                if fl_a != fl_b { pc = 0x50E628; continue; }
                pc = 0x50E619;
                continue;
            }
            0x50E619 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50E61E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb580(&mut r) { self.gen_bt.push(0x50E61E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50E5E0, 0x50E61E);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x50E628; continue; }
                pc = 0x50E622;
                continue;
            }
            0x50E622 => {
                eax = 1;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x50E628 => {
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

    /// WA 0x50e630 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_50e630(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x50E630, 0);
        let mut pc = 0x50E630u32;
        loop {
            match pc {
            0x50E630 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(ecx.wrapping_add(0x38C));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(ecx.wrapping_add(0x388));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ebx;
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                eax = esi;
                edx = 0xCCC;
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                edi = (edi >> 16) | (edx.wrapping_shl(16));
                fl_a = edi; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = esi;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = eax; fl_b = 0x20C;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x50E692; continue; }
                pc = 0x50E664;
                continue;
            }
            0x50E664 => {
                eax = edi;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = eax; fl_b = 0x20C;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x50E688; continue; }
                pc = 0x50E672;
                continue;
            }
            0x50E672 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edi & edi; fl_b = 0;
                eax = (eax & !0xFF) | ((((fl_a as i32) >= 0) as u32) & 0xFF);
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                eax = eax & 0xFFFFFBE8;
                fl_a = eax; fl_b = 0;
                let addo = 0x20C;
                eax = eax.wrapping_add(0x20C);
                fl_a = eax; fl_b = addo;
                edi = eax;
                pc = 0x50E688;
                continue;
            }
            0x50E688 => {
                let addo = edi;
                ebp = ebp.wrapping_add(edi);
                fl_a = ebp; fl_b = addo;
                self.m.w32(ecx.wrapping_add(0x388), (ebp));
                pc = 0x50E698;
                continue;
            }
            0x50E692 => {
                self.m.w32(ecx.wrapping_add(0x388), (ebx));
                pc = 0x50E698;
                continue;
            }
            0x50E698 => {
                ebx = self.m.r32(ecx.wrapping_add(0x394));
                ebp = self.m.r32(ecx.wrapping_add(0x390));
                esi = ebx;
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                eax = esi;
                edx = 0xCCC;
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                edi = eax;
                edi = (edi >> 16) | (edx.wrapping_shl(16));
                fl_a = edi; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = esi;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = eax; fl_b = 0x20C;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x50E6F9; continue; }
                pc = 0x50E6C8;
                continue;
            }
            0x50E6C8 => {
                eax = edi;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = eax; fl_b = 0x20C;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x50E6EC; continue; }
                pc = 0x50E6D6;
                continue;
            }
            0x50E6D6 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edi & edi; fl_b = 0;
                eax = (eax & !0xFF) | ((((fl_a as i32) >= 0) as u32) & 0xFF);
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                eax = eax & 0xFFFFFBE8;
                fl_a = eax; fl_b = 0;
                let addo = 0x20C;
                eax = eax.wrapping_add(0x20C);
                fl_a = eax; fl_b = addo;
                edi = eax;
                pc = 0x50E6EC;
                continue;
            }
            0x50E6EC => {
                let addo = edi;
                ebp = ebp.wrapping_add(edi);
                fl_a = ebp; fl_b = addo;
                self.m.w32(ecx.wrapping_add(0x390), (ebp));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x50E6F9 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ecx.wrapping_add(0x390), (ebx));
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

    /// WA 0x50e710 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_50e710(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x50E710, 0);
        let mut pc = 0x50E710u32;
        loop {
            match pc {
            0x50E710 => {
                fl_a = esp; fl_b = 0x410;
                esp = esp.wrapping_sub(0x410);
                edx = self.m.r32(esi.wrapping_add(0x170));
                eax = self.m.r32(esi.wrapping_add(0xFC));
                ecx = self.m.r32(esi.wrapping_add(0x100));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(0x2CC)); fl_b = edi;
                self.m.w32(esi.wrapping_add(0x284), (edi));
                self.m.w32(esi.wrapping_add(0x288), (edi));
                self.m.w32(esp.wrapping_add(8), (eax));
                self.m.w32(esp.wrapping_add(0xC), (ecx));
                self.m.w32(esp.wrapping_add(0x10), (edx));
                self.m.w32(esi.wrapping_add(0x170), (edi));
                self.m.w32(esi.wrapping_add(0x36C), (edi));
                if fl_a == fl_b { pc = 0x50E75D; continue; }
                pc = 0x50E757;
                continue;
            }
            0x50E757 => {
                self.m.w32(esi.wrapping_add(0x2CC), (edi));
                pc = 0x50E75D;
                continue;
            }
            0x50E75D => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx.wrapping_add(0x14);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50E768);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x50E768); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50E710, 0x50E768);
                fl_a = eax; fl_b = edi;
                if fl_a == fl_b { pc = 0x50E782; continue; }
                pc = 0x50E76C;
                continue;
            }
            0x50E76C => {
                edx = self.m.r32(eax);
                edx = self.m.r32(edx.wrapping_add(8));
                ecx = esp.wrapping_add(8);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x408; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x4A; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50E782);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50E782); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50E710, 0x50E782);
                pc = 0x50E782;
                continue;
            }
            0x50E782 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x410;
                esp = esp.wrapping_add(0x410);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x50e790 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_50e790(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x50E790, 0);
        let mut pc = 0x50E790u32;
        loop {
            match pc {
            0x50E790 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(0x170)); fl_b = edi;
                if fl_a == fl_b { pc = 0x50E7F2; continue; }
                pc = 0x50E79B;
                continue;
            }
            0x50E79B => {
                eax = self.m.r32(esi.wrapping_add(0x44));
                fl_a = eax; fl_b = 0x67;
                if fl_a == fl_b { pc = 0x50E7B4; continue; }
                pc = 0x50E7A3;
                continue;
            }
            0x50E7A3 => {
                let addo = 0xFFFFFF98;
                eax = eax.wrapping_add(0xFFFFFF98);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0x22;
                if fl_a > fl_b { pc = 0x50E7BF; continue; }
                pc = 0x50E7AB;
                continue;
            }
            0x50E7AB => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50E7B0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_50e800(&mut r) { self.gen_bt.push(0x50E7B0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50E790, 0x50E7B0);
                fl_a = eax; fl_b = edi;
                if fl_a == fl_b { pc = 0x50E7BF; continue; }
                pc = 0x50E7B4;
                continue;
            }
            0x50E7B4 => {
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x38));
                { let v = 0x65; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50E7BF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50E7BF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50E790, 0x50E7BF);
                pc = 0x50E7BF;
                continue;
            }
            0x50E7BF => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                self.m.w32(esi.wrapping_add(0x36C), (edi));
                self.m.w32(esi.wrapping_add(0x170), (edi));
                self.m.w32(esi.wrapping_add(0x268), (edi));
                self.m.w32(esi.wrapping_add(0x284), (edi));
                self.m.w32(esi.wrapping_add(0x288), (edi));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 0x65;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x50E7F2; continue; }
                pc = 0x50E7EC;
                continue;
            }
            0x50E7EC => {
                self.m.w32(esi.wrapping_add(0x2CC), (edi));
                pc = 0x50E7F2;
                continue;
            }
            0x50E7F2 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x50e800 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_50e800(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x50E800, 0);
        let mut pc = 0x50E800u32;
        loop {
            match pc {
            0x50E800 => {
                ecx = (self.m.r8(eax.wrapping_add(0x50E820)) as u32);
                pc = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x50E818));
                continue;
            }
            0x50E80E => {
                eax = 1;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x50E814 => {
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

    /// WormEntity::SetState 0x50E850 (ECX = worm; state): WA own (g_50e850) for headful
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_50e850(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x50E850, 0);
        let mut pc = 0x50E850u32;
        loop {
            match pc {
            0x50E850 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                fl_a = esp; fl_b = 0x14;
                esp = esp.wrapping_sub(0x14);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = ecx;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(ebx.wrapping_add(0x2C));
                eax = self.m.r32(edi.wrapping_add(0x24));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((self.m.r8(eax.wrapping_add(0xD9CE)) as u32)) & 0xFF); fl_b = (((ecx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x50E8E1; continue; }
                pc = 0x50E86E;
                continue;
            }
            0x50E86E => {
                fl_a = self.m.r32(ebp.wrapping_add(8)); fl_b = 0x85;
                if fl_a != fl_b { pc = 0x50E8E1; continue; }
                pc = 0x50E877;
                continue;
            }
            0x50E877 => {
                fl_a = (((self.m.r8(ebx.wrapping_add(0x34C)) as u32)) & 0xFF); fl_b = (((ecx & 0xFF)) & 0xFF);
                if fl_a != fl_b { pc = 0x50E8E1; continue; }
                pc = 0x50E87F;
                continue;
            }
            0x50E87F => {
                fl_a = (((self.m.r8(eax.wrapping_add(0xD9B3)) as u32)) & 0xFF); fl_b = (((ecx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x50E8A9; continue; }
                pc = 0x50E887;
                continue;
            }
            0x50E887 => {
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = 0x82;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x50E8A9; continue; }
                pc = 0x50E893;
                continue;
            }
            0x50E893 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x90)); fl_b = ecx;
                if fl_a != fl_b { pc = 0x50E8A9; continue; }
                pc = 0x50E89B;
                continue;
            }
            0x50E89B => {
                eax = self.m.r32(ebx.wrapping_add(0x84));
                fl_a = eax; fl_b = self.m.r32(ebx.wrapping_add(0x344));
                if fl_a == fl_b { pc = 0x50E8E1; continue; }
                pc = 0x50E8A9;
                continue;
            }
            0x50E8A9 => {
                edx = self.m.r32(ebx.wrapping_add(0x344));
                eax = self.m.r32(ebx.wrapping_add(0x348));
                self.m.w32(ebx.wrapping_add(0x84), (edx));
                self.m.w32(ebx.wrapping_add(0x88), (eax));
                self.m.w32(ebx.wrapping_add(0xBC), (ecx));
                self.m.w32(ebx.wrapping_add(0x90), (ecx));
                self.m.w32(ebx.wrapping_add(0x94), (ecx));
                self.m.w8(ebx.wrapping_add(0x34C), (1) as u8);
                self.m.w32(ebp.wrapping_add(8), (0x65));
                pc = 0x50E8E1;
                continue;
            }
            0x50E8E1 => {
                eax = self.m.r32(ebx.wrapping_add(0x44));
                fl_a = eax; fl_b = 0x78;
                self.m.w32(esp.wrapping_add(0x10), (eax));
                if fl_a != fl_b { pc = 0x50EA99; continue; }
                pc = 0x50E8F1;
                continue;
            }
            0x50E8F1 => {
                fl_a = self.m.r32(ebp.wrapping_add(8)); fl_b = eax;
                if fl_a == fl_b { pc = 0x50EA99; continue; }
                pc = 0x50E8FA;
                continue;
            }
            0x50E8FA => {
                eax = self.m.r32(ebx.wrapping_add(0x220));
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x50E908; continue; }
                pc = 0x50E904;
                continue;
            }
            0x50E904 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x50E90D;
                continue;
            }
            0x50E908 => {
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                ecx = eax;
                pc = 0x50E90D;
                continue;
            }
            0x50E90D => {
                fl_a = self.m.r32(ebx.wrapping_add(0x104)); fl_b = 0;
                esi = ecx;
                if fl_a == fl_b { pc = 0x50E929; continue; }
                pc = 0x50E918;
                continue;
            }
            0x50E918 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x1C0)); fl_b = 0;
                if fl_a == fl_b { pc = 0x50E929; continue; }
                pc = 0x50E921;
                continue;
            }
            0x50E921 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x18), (edx));
                pc = 0x50E92F;
                continue;
            }
            0x50E929 => {
                edx = ecx;
                self.m.w32(esp.wrapping_add(0x18), (ecx));
                pc = 0x50E92F;
                continue;
            }
            0x50E92F => {
                eax = self.m.r32(edi.wrapping_add(0x510));
                eax = (self.m.r8(eax.wrapping_add(0x7098)) as u32);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x50E94A; continue; }
                pc = 0x50E940;
                continue;
            }
            0x50E940 => {
                esi = eax;
                fl_a = esi; fl_b = ecx;
                esi = esi.wrapping_sub(ecx);
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                self.m.w32(esp.wrapping_add(0x18), (eax));
                pc = 0x50E94A;
                continue;
            }
            0x50E94A => {
                ecx = self.m.r32(edi.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xEF38)); fl_b = 0;
                if fl_a == fl_b { pc = 0x50EA73; continue; }
                pc = 0x50E95A;
                continue;
            }
            0x50E95A => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50E95F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53f100(&mut r) { self.gen_bt.push(0x50E95F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50E850, 0x50E95F);
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                eax = self.m.r32(edx.wrapping_add(0x24));
                ecx = self.m.r32(eax.wrapping_add(0xEF38));
                { let v = 0x664488; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x64946C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50E977);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50E977); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50E850, 0x50E977);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                fl_a = self.m.r32(ebx.wrapping_add(0x104)); fl_b = 0;
                if fl_a == fl_b { pc = 0x50E991; continue; }
                pc = 0x50E983;
                continue;
            }
            0x50E983 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x1C0)); fl_b = 0;
                edx = 0x664498;
                if fl_a != fl_b { pc = 0x50E996; continue; }
                pc = 0x50E991;
                continue;
            }
            0x50E991 => {
                edx = 0x6644A0;
                pc = 0x50E996;
                continue;
            }
            0x50E996 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0;
                fl_a = 0; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x20));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                fl_a = 0; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50E9AA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5978a0(&mut r) { self.gen_bt.push(0x50E9AA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50E850, 0x50E9AA);
                edi = self.m.r32(ebx.wrapping_add(0x2C));
                esi = eax;
                eax = self.m.r32(ebx.wrapping_add(0xFC));
                let addo = 0x18;
                esp = esp.wrapping_add(0x18);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50E9BD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53f190(&mut r) { self.gen_bt.push(0x50E9BD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50E850, 0x50E9BD);
                fl_a = (((self.m.r8(0x6B39C2) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(edx.wrapping_add(0x24));
                edi = self.m.r32(ecx.wrapping_add(0xEF38));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 5;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = 0x6FB;
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a != fl_b { pc = 0x50E9FA; continue; }
                pc = 0x50E9E0;
                continue;
            }
            0x50E9E0 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50E9E5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5978f0(&mut r) { self.gen_bt.push(0x50E9E5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50E850, 0x50E9E5);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x6644A4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x64946C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50E9F5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50E9F5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50E850, 0x50E9F5);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x50EA73;
                continue;
            }
            0x50E9FA => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50E9FF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5978f0(&mut r) { self.gen_bt.push(0x50E9FF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50E850, 0x50E9FF);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x6644A4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x3FFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x779428; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50EA19);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d12f1(&mut r) { self.gen_bt.push(0x50EA19); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50E850, 0x50EA19);
                esi = self.m.r32(0x7A0ED8);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x50EA39; continue; }
                pc = 0x50EA26;
                continue;
            }
            0x50EA26 => {
                let tgt = self.m.r32(0x61A2EC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50EA2C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50EA2C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50E850, 0x50EA2C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50EA31);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_592280(&mut r) { self.gen_bt.push(0x50EA31); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50E850, 0x50EA31);
                esi = eax;
                self.m.w32(0x7A0ED8, (esi));
                pc = 0x50EA39;
                continue;
            }
            0x50EA39 => {
                fl_a = (((self.m.r8(0x779428) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                ecx = 0x779428;
                if fl_a == fl_b { pc = 0x50EA64; continue; }
                pc = 0x50EA47;
                continue;
            }
            0x50EA47 => {
                pc = 0x50EA50;
                continue;
            }
            0x50EA50 => {
                edx = (self.m.r8(ecx) as u32);
                eax = (eax & !0xFF) | (((self.m.r8(edx.wrapping_add(esi.wrapping_mul(1)).wrapping_add(0x100)) as u32)) & 0xFF);
                self.m.w8(ecx, ((eax & 0xFF)) as u8);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = (((self.m.r8(ecx) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x50EA50; continue; }
                pc = 0x50EA64;
                continue;
            }
            0x50EA64 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x779428; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x649468);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50EA70);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50EA70); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50E850, 0x50EA70);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                pc = 0x50EA73;
                continue;
            }
            0x50EA73 => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(esp.wrapping_add(0x18));
                let addo = ecx;
                { let v = (self.m.r32(eax.wrapping_add(0x8144)).wrapping_add(ecx)); self.m.w32(eax.wrapping_add(0x8144), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x8144)); fl_b = addo;
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                eax = self.m.r32(edx.wrapping_add(0x24));
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = 0x4E;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x50EA99; continue; }
                pc = 0x50EA8F;
                continue;
            }
            0x50EA8F => {
                self.m.w32(ebx.wrapping_add(0x19C), (1));
                pc = 0x50EA99;
                continue;
            }
            0x50EA99 => {
                ecx = self.m.r32(ebx.wrapping_add(0x368));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0xC));
                eax = esp.wrapping_add(0x1C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x18);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50EAB0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50EAB0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50E850, 0x50EAB0);
                ecx = self.m.r32(esp.wrapping_add(0x10));
                eax = ecx;
                fl_a = eax; fl_b = 0x71;
                eax = eax.wrapping_sub(0x71);
                if fl_a == fl_b { pc = 0x50EB6B; continue; }
                pc = 0x50EABF;
                continue;
            }
            0x50EABF => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                if fl_a == fl_b { pc = 0x50EADC; continue; }
                pc = 0x50EAC4;
                continue;
            }
            0x50EAC4 => {
                fl_a = eax; fl_b = 3;
                eax = eax.wrapping_sub(3);
                if fl_a == fl_b { pc = 0x50EADC; continue; }
                pc = 0x50EAC9;
                continue;
            }
            0x50EAC9 => {
                fl_a = ecx; fl_b = 0x78;
                if fl_a != fl_b { pc = 0x50EADC; continue; }
                pc = 0x50EACE;
                continue;
            }
            0x50EACE => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(ebx.wrapping_add(0x230), (eax));
                self.m.w32(ebx.wrapping_add(0x22C), (eax));
                pc = 0x50EADC;
                continue;
            }
            0x50EADC => {
                edi = self.m.r32(ebp.wrapping_add(8));
                fl_a = edi; fl_b = 0x86;
                if fl_a != fl_b { pc = 0x50EB77; continue; }
                pc = 0x50EAEB;
                continue;
            }
            0x50EAEB => {
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x18; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ebx;
                self.m.w32(ebx.wrapping_add(0x40), (0));
                self.m.w32(ebx.wrapping_add(0x70), (0x9999));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50EB09);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_515020(&mut r) { self.gen_bt.push(0x50EB09); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50E850, 0x50EB09);
                edi = self.m.r32(ebp.wrapping_add(8));
                ecx = self.m.r32(esp.wrapping_add(0x10));
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x50EB12;
                continue;
            }
            0x50EB12 => {
                fl_a = ecx; fl_b = 0x79;
                if fl_a != fl_b { pc = 0x50EB1E; continue; }
                pc = 0x50EB17;
                continue;
            }
            0x50EB17 => {
                self.m.w32(ebx.wrapping_add(0x40), (1));
                pc = 0x50EB1E;
                continue;
            }
            0x50EB1E => {
                fl_a = edi; fl_b = 0x6C;
                if fl_a != fl_b { pc = 0x50EBD0; continue; }
                pc = 0x50EB27;
                continue;
            }
            0x50EB27 => {
                { let v = (self.m.r32(ebx.wrapping_add(0x34)) & 0xFFFFFFFB); self.m.w32(ebx.wrapping_add(0x34), v); }
                fl_a = self.m.r32(ebx.wrapping_add(0x34)); fl_b = 0;
                pc = 0x50EB2B;
                continue;
            }
            0x50EB2B => {
                fl_a = ecx; fl_b = 0x7D;
                if fl_a != fl_b { pc = 0x50EB33; continue; }
                pc = 0x50EB30;
                continue;
            }
            0x50EB30 => {
                self.m.w32(ebx.wrapping_add(0x5C), (esi));
                pc = 0x50EB33;
                continue;
            }
            0x50EB33 => {
                fl_a = edi; fl_b = 0x6D;
                if fl_a == fl_b { pc = 0x50EC0B; continue; }
                pc = 0x50EB3C;
                continue;
            }
            0x50EB3C => {
                fl_a = edi; fl_b = 0x75;
                if fl_a == fl_b { pc = 0x50EC0B; continue; }
                pc = 0x50EB45;
                continue;
            }
            0x50EB45 => {
                fl_a = ecx; fl_b = 0x6D;
                if fl_a == fl_b { pc = 0x50EB53; continue; }
                pc = 0x50EB4A;
                continue;
            }
            0x50EB4A => {
                fl_a = ecx; fl_b = 0x75;
                if fl_a != fl_b { pc = 0x50EC1C; continue; }
                pc = 0x50EB53;
                continue;
            }
            0x50EB53 => {
                edx = self.m.r32(ebx.wrapping_add(0x274));
                self.m.w32(ebx.wrapping_add(0x48), (esi));
                self.m.w32(ebx.wrapping_add(0x3C), (1));
                self.m.w32(ebx.wrapping_add(0x34), (edx));
                pc = 0x50EC1C;
                continue;
            }
            0x50EB6B => {
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50EB72);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51ac50(&mut r) { self.gen_bt.push(0x50EB72); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50E850, 0x50EB72);
                pc = 0x50EADC;
                continue;
            }
            0x50EB77 => {
                ecx = self.m.r32(esp.wrapping_add(0x10));
                fl_a = ecx; fl_b = 0x86;
                if fl_a != fl_b { pc = 0x50EBC2; continue; }
                pc = 0x50EB83;
                continue;
            }
            0x50EB83 => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                edx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 0x98;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x50EB9D; continue; }
                pc = 0x50EB95;
                continue;
            }
            0x50EB95 => {
                fl_a = edi; fl_b = 0x85;
                if fl_a == fl_b { pc = 0x50EBC2; continue; }
                pc = 0x50EB9D;
                continue;
            }
            0x50EB9D => {
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x19; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ebx;
                self.m.w32(ebx.wrapping_add(0x40), (1));
                self.m.w32(ebx.wrapping_add(0x70), (0));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50EBBB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_515020(&mut r) { self.gen_bt.push(0x50EBBB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50E850, 0x50EBBB);
                edi = self.m.r32(ebp.wrapping_add(8));
                ecx = self.m.r32(esp.wrapping_add(0x10));
                pc = 0x50EBC2;
                continue;
            }
            0x50EBC2 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edi; fl_b = 0x79;
                if fl_a != fl_b { pc = 0x50EB12; continue; }
                pc = 0x50EBCD;
                continue;
            }
            0x50EBCD => {
                self.m.w32(ebx.wrapping_add(0x40), (esi));
                pc = 0x50EBD0;
                continue;
            }
            0x50EBD0 => {
                fl_a = ecx; fl_b = 0x6C;
                if fl_a != fl_b { pc = 0x50EBD9; continue; }
                pc = 0x50EBD5;
                continue;
            }
            0x50EBD5 => {
                { let v = (self.m.r32(ebx.wrapping_add(0x34)) | 4); self.m.w32(ebx.wrapping_add(0x34), v); }
                fl_a = self.m.r32(ebx.wrapping_add(0x34)); fl_b = 0;
                pc = 0x50EBD9;
                continue;
            }
            0x50EBD9 => {
                fl_a = edi; fl_b = 0x7D;
                if fl_a != fl_b { pc = 0x50EB2B; continue; }
                pc = 0x50EBE2;
                continue;
            }
            0x50EBE2 => {
                eax = self.m.r32(ebx.wrapping_add(0x36C));
                ecx = self.m.r32(eax.wrapping_add(0x38));
                fl_c = ((ecx as u64) >> (32 - 16)) as u32 & 1;
                ecx = ecx.wrapping_shl(0x10 & 31);
                fl_a = ecx; fl_b = 0;
                eax = 0x51EB851F;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                fl_c = (((edx as i32) >> (5 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (5 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                ecx = edx;
                fl_c = (ecx >> (31 - 1)) & 1;
                ecx = (ecx >> (0x1F & 31));
                fl_a = ecx; fl_b = 0;
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                self.m.w32(ebx.wrapping_add(0x5C), (ecx));
                ecx = self.m.r32(esp.wrapping_add(0x10));
                pc = 0x50EB45;
                continue;
            }
            0x50EC0B => {
                self.m.w32(ebx.wrapping_add(0x48), (1));
                self.m.w32(ebx.wrapping_add(0x3C), (esi));
                self.m.w32(ebx.wrapping_add(0x34), (0x400000));
                pc = 0x50EC1C;
                continue;
            }
            0x50EC1C => {
                eax = edi;
                fl_a = eax; fl_b = 0x7B;
                eax = eax.wrapping_sub(0x7B);
                if fl_a == fl_b { pc = 0x50ECFB; continue; }
                pc = 0x50EC27;
                continue;
            }
            0x50EC27 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                if fl_a == fl_b { pc = 0x50ECA8; continue; }
                pc = 0x50EC2C;
                continue;
            }
            0x50EC2C => {
                fl_a = self.m.r32(ebx.wrapping_add(0xBC)); fl_b = esi;
                if fl_a == fl_b { pc = 0x50EC8D; continue; }
                pc = 0x50EC34;
                continue;
            }
            0x50EC34 => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                edx = (self.m.r8(ecx.wrapping_add(0xD926)) as u32);
                ecx = ebx;
                self.m.w32(ebx.wrapping_add(0x15C), (edx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50EC4E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_500cc0(&mut r) { self.gen_bt.push(0x50EC4E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50E850, 0x50EC4E);
                ecx = self.m.r32(esp.wrapping_add(0x10));
                pc = 0x50EC52;
                continue;
            }
            0x50EC52 => {
                fl_a = edi; fl_b = 0x7D;
                if fl_a != fl_b { pc = 0x50ECBF; continue; }
                pc = 0x50EC57;
                continue;
            }
            0x50EC57 => {
                self.m.w32(ebx.wrapping_add(0x58), (0xCCCC));
                pc = 0x50EC5E;
                continue;
            }
            0x50EC5E => {
                fl_a = ecx; fl_b = 0x6F;
                if fl_a != fl_b { pc = 0x50EC73; continue; }
                pc = 0x50EC63;
                continue;
            }
            0x50EC63 => {
                self.m.w32(ebx.wrapping_add(0x48), (esi));
                self.m.w32(ebx.wrapping_add(0x3C), (1));
                self.m.w32(ebx.wrapping_add(0x208), (esi));
                pc = 0x50EC73;
                continue;
            }
            0x50EC73 => {
                eax = edi.wrapping_sub(0x6C);
                fl_a = eax; fl_b = 0x1D;
                if fl_a > fl_b { pc = 0x50ED36; continue; }
                pc = 0x50EC7F;
                continue;
            }
            0x50EC7F => {
                ecx = (self.m.r8(eax.wrapping_add(0x50F44C)) as u32);
                pc = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x50F438));
                continue;
            }
            0x50EC8D => {
                fl_a = self.m.r32(ebx.wrapping_add(0x44)); fl_b = 0x78;
                if fl_a != fl_b { pc = 0x50EC52; continue; }
                pc = 0x50EC93;
                continue;
            }
            0x50EC93 => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                edx = self.m.r32(eax.wrapping_add(0x24));
                eax = (self.m.r8(edx.wrapping_add(0xD926)) as u32);
                self.m.w32(ebx.wrapping_add(0x15C), (eax));
                pc = 0x50EC52;
                continue;
            }
            0x50ECA8 => {
                self.m.w32(ebx.wrapping_add(0x2D8), (esi));
                pc = 0x50ECAE;
                continue;
            }
            0x50ECAE => {
                self.m.w32(ebx.wrapping_add(0x80), (0x3AE1));
                self.m.w32(ebx.wrapping_add(0x78), (0xFEB8));
                pc = 0x50ECBF;
                continue;
            }
            0x50ECBF => {
                fl_a = edi; fl_b = 0x6F;
                self.m.w32(ebx.wrapping_add(0x58), (0x10000));
                if fl_a != fl_b { pc = 0x50EC5E; continue; }
                pc = 0x50ECCB;
                continue;
            }
            0x50ECCB => {
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 0xD9;
                self.m.w32(ebx.wrapping_add(0x3C), (esi));
                eax = (eax & !0xFF) | ((((fl_a as i32) < (fl_b as i32)) as u32) & 0xFF);
                self.m.w32(ebx.wrapping_add(0x90), (esi));
                self.m.w32(ebx.wrapping_add(0x94), (esi));
                eax = eax.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(1);
                self.m.w32(ebx.wrapping_add(0x48), (eax));
                pc = 0x50EC73;
                continue;
            }
            0x50ECFB => {
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                self.m.w32(ebx.wrapping_add(0x2D8), (esi));
                eax = self.m.r32(edx.wrapping_add(0x510));
                fl_a = (((self.m.r8(eax.wrapping_add(0x434A)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x50ECAE; continue; }
                pc = 0x50ED13;
                continue;
            }
            0x50ED13 => {
                self.m.w32(ebx.wrapping_add(0x80), (0x2147));
                self.m.w32(ebx.wrapping_add(0x78), (0xFC28));
                pc = 0x50ECBF;
                continue;
            }
            0x50ED26 => {
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x50ED4D;
                continue;
            }
            0x50ED2A => {
                { let v = 5; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x50ED4D;
                continue;
            }
            0x50ED2E => {
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x50ED4D;
                continue;
            }
            0x50ED32 => {
                { let v = 6; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x50ED4D;
                continue;
            }
            0x50ED36 => {
                eax = edi.wrapping_sub(0x68);
                fl_a = eax; fl_b = 0x22;
                if fl_a > fl_b { pc = 0x50ED4B; continue; }
                pc = 0x50ED3E;
                continue;
            }
            0x50ED3E => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50ED43);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_50e800(&mut r) { self.gen_bt.push(0x50ED43); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50E850, 0x50ED43);
                fl_a = eax; fl_b = esi;
                if fl_a == fl_b { pc = 0x50ED4B; continue; }
                pc = 0x50ED47;
                continue;
            }
            0x50ED47 => {
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x50ED4D;
                continue;
            }
            0x50ED4B => {
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x50ED4D;
                continue;
            }
            0x50ED4D => {
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50ED54);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_502410(&mut r) { self.gen_bt.push(0x50ED54); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50E850, 0x50ED54);
                fl_a = edi; fl_b = 0x76;
                if fl_a == fl_b { pc = 0x50ED5F; continue; }
                pc = 0x50ED59;
                continue;
            }
            0x50ED59 => {
                self.m.w32(ebx.wrapping_add(0x23C), (esi));
                pc = 0x50ED5F;
                continue;
            }
            0x50ED5F => {
                fl_a = edi; fl_b = 0x82;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x50ED81; continue; }
                pc = 0x50ED67;
                continue;
            }
            0x50ED67 => {
                fl_a = edi; fl_b = 0x83;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x50ED77; continue; }
                pc = 0x50ED6F;
                continue;
            }
            0x50ED6F => {
                fl_a = edi; fl_b = 0x85;
                if fl_a != fl_b { pc = 0x50ED81; continue; }
                pc = 0x50ED77;
                continue;
            }
            0x50ED77 => {
                self.m.w32(ebx.wrapping_add(0x140), (1));
                pc = 0x50ED81;
                continue;
            }
            0x50ED81 => {
                eax = edi.wrapping_sub(0x6F);
                fl_a = eax; fl_b = 0xF;
                if fl_a > fl_b { pc = 0x50ED97; continue; }
                pc = 0x50ED89;
                continue;
            }
            0x50ED89 => {
                edx = (self.m.r8(eax.wrapping_add(0x50F474)) as u32);
                pc = self.m.r32(edx.wrapping_mul(4).wrapping_add(0x50F46C));
                continue;
            }
            0x50ED97 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x104)); fl_b = esi;
                if fl_a != fl_b { pc = 0x50EDA5; continue; }
                pc = 0x50ED9F;
                continue;
            }
            0x50ED9F => {
                self.m.w32(ebx.wrapping_add(0x154), (esi));
                pc = 0x50EDA5;
                continue;
            }
            0x50EDA5 => {
                eax = edi.wrapping_sub(0x64);
                fl_a = eax; fl_b = 0x27;
                if fl_a > fl_b { pc = 0x50F308; continue; }
                pc = 0x50EDB1;
                continue;
            }
            0x50EDB1 => {
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x50F484));
                continue;
            }
            0x50EDB8 => {
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50EDBF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51a3b0(&mut r) { self.gen_bt.push(0x50EDBF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50E850, 0x50EDBF);
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x50F308;
                continue;
            }
            0x50EDC6 => {
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50EDCD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_519e50(&mut r) { self.gen_bt.push(0x50EDCD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50E850, 0x50EDCD);
                pc = 0x50F308;
                continue;
            }
            0x50EDD2 => {
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50EDD9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51a710(&mut r) { self.gen_bt.push(0x50EDD9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50E850, 0x50EDD9);
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x50F308;
                continue;
            }
            0x50EDE0 => {
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50EDE7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51a7b0(&mut r) { self.gen_bt.push(0x50EDE7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50E850, 0x50EDE7);
                pc = 0x50F308;
                continue;
            }
            0x50EDEC => {
                ecx = self.m.r32(ebx.wrapping_add(0x368));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x14));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50EDF9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50EDF9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50E850, 0x50EDF9);
                ecx = self.m.r32(ebx.wrapping_add(0x368));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x1C));
                { let v = 0x177; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50EE0B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50EE0B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50E850, 0x50EE0B);
                pc = 0x50F308;
                continue;
            }
            0x50EE10 => {
                ecx = self.m.r32(ebx.wrapping_add(0x368));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x14));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50EE1D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50EE1D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50E850, 0x50EE1D);
                ecx = self.m.r32(ebx.wrapping_add(0x368));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x1C));
                { let v = 0x95; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50EE2F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50EE2F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50E850, 0x50EE2F);
                pc = 0x50F308;
                continue;
            }
            0x50EE34 => {
                ecx = self.m.r32(ebx.wrapping_add(0x368));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x14));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50EE41);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50EE41); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50E850, 0x50EE41);
                ecx = self.m.r32(ebx.wrapping_add(0x368));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x1C));
                { let v = 0x94; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50EE53);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50EE53); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50E850, 0x50EE53);
                self.m.w32(ebx.wrapping_add(0x8C), (esi));
                pc = 0x50F308;
                continue;
            }
            0x50EE5E => {
                ecx = self.m.r32(ebx.wrapping_add(0x368));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x14));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50EE6B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50EE6B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50E850, 0x50EE6B);
                ecx = self.m.r32(ebx.wrapping_add(0x368));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x1C));
                { let v = 0x201; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50EE7D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50EE7D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50E850, 0x50EE7D);
                pc = 0x50F308;
                continue;
            }
            0x50EE82 => {
                ecx = self.m.r32(ebx.wrapping_add(0x368));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x14));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50EE8F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50EE8F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50E850, 0x50EE8F);
                ecx = self.m.r32(ebx.wrapping_add(0x368));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x1C));
                { let v = 0x1FE; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50EEA1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50EEA1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50E850, 0x50EEA1);
                pc = 0x50F308;
                continue;
            }
            0x50EEA6 => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 0xFFFFFFFF;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x50EED1; continue; }
                pc = 0x50EEB5;
                continue;
            }
            0x50EEB5 => {
                eax = self.m.r32(ebx.wrapping_add(0x1E0));
                fl_a = eax; fl_b = self.m.r32(ebx.wrapping_add(0x1DC));
                eax = eax.wrapping_sub(self.m.r32(ebx.wrapping_add(0x1DC)));
                if fl_a == fl_b { pc = 0x50EED1; continue; }
                pc = 0x50EEC3;
                continue;
            }
            0x50EEC3 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x330)); fl_b = esi;
                if fl_a != fl_b { pc = 0x50EED1; continue; }
                pc = 0x50EECB;
                continue;
            }
            0x50EECB => {
                self.m.w32(ebx.wrapping_add(0x1A8), (eax));
                pc = 0x50EED1;
                continue;
            }
            0x50EED1 => {
                ecx = self.m.r32(ebx.wrapping_add(0x368));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x14));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50EEDE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50EEDE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50E850, 0x50EEDE);
                { let v = 0x10D; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x50F2FB;
                continue;
            }
            0x50EEE8 => {
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50EEEF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_513980(&mut r) { self.gen_bt.push(0x50EEEF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50E850, 0x50EEEF);
                pc = 0x50F308;
                continue;
            }
            0x50EEF4 => {
                ecx = self.m.r32(ebx.wrapping_add(0x368));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x14));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50EF01);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50EF01); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50E850, 0x50EF01);
                fl_a = self.m.r32(ebx.wrapping_add(0x2A0)); fl_b = esi;
                ecx = self.m.r32(ebx.wrapping_add(0x368));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x1C));
                if fl_a == fl_b { pc = 0x50EF1B; continue; }
                pc = 0x50EF14;
                continue;
            }
            0x50EF14 => {
                { let v = 0x117; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x50EF20;
                continue;
            }
            0x50EF1B => {
                { let v = 0x1FC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x50EF20;
                continue;
            }
            0x50EF20 => {
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50EF22);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50EF22); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50E850, 0x50EF22);
                fl_a = self.m.r32(ebx.wrapping_add(0x29C)); fl_b = esi;
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ebx;
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x50EF59; continue; }
                pc = 0x50EF33;
                continue;
            }
            0x50EF33 => {
                ecx = self.m.r32(ebx.wrapping_add(0xFC));
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = ecx.wrapping_mul(0xF0);
                eax = self.m.r32(ecx.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x7758));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50EF4F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_515020(&mut r) { self.gen_bt.push(0x50EF4F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50E850, 0x50EF4F);
                edi = self.m.r32(ebp.wrapping_add(8));
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x50F308;
                continue;
            }
            0x50EF59 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x2A0)); fl_b = esi;
                if fl_a == fl_b { pc = 0x50EF72; continue; }
                pc = 0x50EF61;
                continue;
            }
            0x50EF61 => {
                { let v = 0x3F; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50EF68);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_515020(&mut r) { self.gen_bt.push(0x50EF68); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50E850, 0x50EF68);
                edi = self.m.r32(ebp.wrapping_add(8));
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x50F308;
                continue;
            }
            0x50EF72 => {
                ecx = self.m.r32(ebx.wrapping_add(0xFC));
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = ecx.wrapping_mul(0xF0);
                eax = self.m.r32(ecx.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x775C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50EF8E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_515020(&mut r) { self.gen_bt.push(0x50EF8E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50E850, 0x50EF8E);
                edi = self.m.r32(ebp.wrapping_add(8));
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x50F308;
                continue;
            }
            0x50EF98 => {
                ecx = self.m.r32(ebx.wrapping_add(0x368));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x14));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50EFA5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50EFA5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50E850, 0x50EFA5);
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = 0x7D;
                esi = self.m.r32(ebx.wrapping_add(0x94));
                if fl_a != fl_b { pc = 0x50EFB9; continue; }
                pc = 0x50EFB2;
                continue;
            }
            0x50EFB2 => {
                { let v = 0x121; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x50EFE4;
                continue;
            }
            0x50EFB9 => {
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = 0x180;
                if fl_a != fl_b { pc = 0x50EFCA; continue; }
                pc = 0x50EFC3;
                continue;
            }
            0x50EFC3 => {
                { let v = 0x181; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x50EFE4;
                continue;
            }
            0x50EFCA => {
                eax = esi;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = eax; fl_b = 0x60000;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x50EFDF; continue; }
                pc = 0x50EFD8;
                continue;
            }
            0x50EFD8 => {
                { let v = 0x110; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x50EFE4;
                continue;
            }
            0x50EFDF => {
                { let v = 0x113; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x50EFE4;
                continue;
            }
            0x50EFE4 => {
                ecx = self.m.r32(ebx.wrapping_add(0x368));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x1C));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50EFF1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50EFF1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50E850, 0x50EFF1);
                eax = esi;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 7;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = (((eax as i32) >> (3 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (3 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x23; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50F00D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_515020(&mut r) { self.gen_bt.push(0x50F00D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50E850, 0x50F00D);
                edi = self.m.r32(ebp.wrapping_add(8));
                self.m.w32(ebx.wrapping_add(0x19C), (1));
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x50F308;
                continue;
            }
            0x50F021 => {
                ecx = self.m.r32(ebx.wrapping_add(0x368));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x14));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50F02E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50F02E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50E850, 0x50F02E);
                fl_a = self.m.r32(ebx.wrapping_add(0x23C)); fl_b = esi;
                if fl_a == fl_b { pc = 0x50F084; continue; }
                pc = 0x50F036;
                continue;
            }
            0x50F036 => {
                ecx = self.m.r32(ebx.wrapping_add(0x368));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x1C));
                { let v = 0x124; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50F048);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50F048); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50E850, 0x50F048);
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50F057);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53f320(&mut r) { self.gen_bt.push(0x50F057); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50E850, 0x50F057);
                edx = 0;
                fl_a = 0; fl_b = 0;
                eax = eax & 0xFF;
                fl_a = eax; fl_b = 0;
                ecx = 6;
                { let n = ((edx as u64) << 32) | eax as u64; let d = ecx as u64; if d == 0 { return Err(Gap::Insn(0x50F063)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                edi = ebx;
                let addo = 8;
                edx = edx.wrapping_add(8);
                fl_a = edx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50F070);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_515020(&mut r) { self.gen_bt.push(0x50F070); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50E850, 0x50F070);
                edi = self.m.r32(ebp.wrapping_add(8));
                self.m.w32(ebx.wrapping_add(0x19C), (1));
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x50F308;
                continue;
            }
            0x50F084 => {
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = 0x7F;
                if fl_a != fl_b { pc = 0x50F0B0; continue; }
                pc = 0x50F08B;
                continue;
            }
            0x50F08B => {
                fl_a = self.m.r32(ebx.wrapping_add(0x244)); fl_b = 0x80000;
                ecx = self.m.r32(ebx.wrapping_add(0x368));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x1C));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x50F0A9; continue; }
                pc = 0x50F0A2;
                continue;
            }
            0x50F0A2 => {
                { let v = 0x12A; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x50F0AE;
                continue;
            }
            0x50F0A9 => {
                { let v = 0x127; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x50F0AE;
                continue;
            }
            0x50F0AE => {
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50F0B0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50F0B0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50E850, 0x50F0B0);
                pc = 0x50F0B0;
                continue;
            }
            0x50F0B0 => {
                edi = self.m.r32(ebp.wrapping_add(8));
                self.m.w32(ebx.wrapping_add(0x19C), (1));
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x50F308;
                continue;
            }
            0x50F0C4 => {
                ecx = self.m.r32(esp.wrapping_add(0x14));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50F0D0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_516b40(&mut r) { self.gen_bt.push(0x50F0D0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50E850, 0x50F0D0);
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x50F308;
                continue;
            }
            0x50F0D7 => {
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = 0x8B;
                if fl_a == fl_b { pc = 0x50F308; continue; }
                pc = 0x50F0E5;
                continue;
            }
            0x50F0E5 => {
                edx = self.m.r32(esp.wrapping_add(0x14));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50F0F1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_516ca0(&mut r) { self.gen_bt.push(0x50F0F1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50E850, 0x50F0F1);
                edi = self.m.r32(ebp.wrapping_add(8));
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x50F308;
                continue;
            }
            0x50F0FB => {
                ecx = self.m.r32(ebx.wrapping_add(0x368));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x14));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50F108);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50F108); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50E850, 0x50F108);
                ecx = self.m.r32(ebx.wrapping_add(0x368));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x1C));
                { let v = 0x89; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50F11A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50F11A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50E850, 0x50F11A);
                pc = 0x50F308;
                continue;
            }
            0x50F11F => {
                ecx = self.m.r32(ebx.wrapping_add(0x368));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x14));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50F12C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50F12C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50E850, 0x50F12C);
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = 0x86;
                ecx = self.m.r32(ebx.wrapping_add(0x368));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x1C));
                if fl_a != fl_b { pc = 0x50F148; continue; }
                pc = 0x50F141;
                continue;
            }
            0x50F141 => {
                { let v = 0x273; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x50F14D;
                continue;
            }
            0x50F148 => {
                { let v = 0x280; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x50F14D;
                continue;
            }
            0x50F14D => {
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50F14F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50F14F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50E850, 0x50F14F);
                edx = 9;
                ecx = ebx;
                self.m.w32(ebx.wrapping_add(0x34), (0x400000));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50F162);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547d80(&mut r) { self.gen_bt.push(0x50F162); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50E850, 0x50F162);
                eax = self.m.r32(ebx.wrapping_add(0xFC));
                ecx = self.m.r32(ebx.wrapping_add(0x100));
                eax = eax.wrapping_mul(0x51C);
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = ecx.wrapping_mul(0x9C);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                eax = self.m.r32(eax.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x40EC));
                fl_a = eax; fl_b = esi;
                if fl_a == fl_b { pc = 0x50F197; continue; }
                pc = 0x50F18A;
                continue;
            }
            0x50F18A => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50F195);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_50f580(&mut r) { self.gen_bt.push(0x50F195); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50E850, 0x50F195);
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x50F197;
                continue;
            }
            0x50F197 => {
                eax = ebx.wrapping_add(0x31B);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebx.wrapping_add(0x188));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50F1A9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_565ad0(&mut r) { self.gen_bt.push(0x50F1A9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50E850, 0x50F1A9);
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 0x4D;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x50F1C0; continue; }
                pc = 0x50F1B8;
                continue;
            }
            0x50F1B8 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x13C)); fl_b = esi;
                if fl_a != fl_b { pc = 0x50F1C7; continue; }
                pc = 0x50F1C0;
                continue;
            }
            0x50F1C0 => {
                let addo = 1;
                { let v = (self.m.r32(eax.wrapping_add(0x7374)).wrapping_add(1)); self.m.w32(eax.wrapping_add(0x7374), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x7374)); fl_b = addo;
                pc = 0x50F1C7;
                continue;
            }
            0x50F1C7 => {
                self.m.w32(ebx.wrapping_add(0x13C), (1));
                pc = 0x50F308;
                continue;
            }
            0x50F1D6 => {
                ecx = self.m.r32(ebx.wrapping_add(0x368));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x14));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50F1E3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50F1E3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50E850, 0x50F1E3);
                ecx = self.m.r32(ebx.wrapping_add(0x368));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x1C));
                { let v = 0x1FA; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50F1F5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50F1F5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50E850, 0x50F1F5);
                self.m.w32(ebx.wrapping_add(0x200), (esi));
                pc = 0x50F1FB;
                continue;
            }
            0x50F1FB => {
                self.m.w32(ebx.wrapping_add(0x90), (esi));
                self.m.w32(ebx.wrapping_add(0x94), (esi));
                self.m.w32(ebx.wrapping_add(0x98), (esi));
                self.m.w32(ebx.wrapping_add(0x48), (1));
                pc = 0x50F308;
                continue;
            }
            0x50F219 => {
                ecx = self.m.r32(ebx.wrapping_add(0x368));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x14));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50F226);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50F226); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50E850, 0x50F226);
                ecx = self.m.r32(ebx.wrapping_add(0x368));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x1C));
                { let v = 0x280; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50F238);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50F238); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50E850, 0x50F238);
                self.m.w32(ebx.wrapping_add(0x34), (2));
                pc = 0x50F1FB;
                continue;
            }
            0x50F241 => {
                edi = self.m.r32(esp.wrapping_add(0x10));
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50F24C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_517100(&mut r) { self.gen_bt.push(0x50F24C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50E850, 0x50F24C);
                edi = self.m.r32(ebp.wrapping_add(8));
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x50F308;
                continue;
            }
            0x50F256 => {
                ecx = self.m.r32(ebx.wrapping_add(0x36C));
                eax = self.m.r32(ecx.wrapping_add(0x30));
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                self.m.w8(ebx.wrapping_add(0x339), (0) as u8);
                pc = 0x50F308;
                continue;
            }
            0x50F26E => {
                edx = self.m.r32(esp.wrapping_add(0x1C));
                eax = self.m.r32(esp.wrapping_add(0x14));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50F27F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_517850(&mut r) { self.gen_bt.push(0x50F27F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50E850, 0x50F27F);
                pc = 0x50F308;
                continue;
            }
            0x50F284 => {
                edi = self.m.r32(esp.wrapping_add(0x1C));
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50F28F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_517f00(&mut r) { self.gen_bt.push(0x50F28F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50E850, 0x50F28F);
                edi = self.m.r32(ebp.wrapping_add(8));
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x50F308;
                continue;
            }
            0x50F296 => {
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                edi = self.m.r32(esp.wrapping_add(0x14));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50F2A6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5181d0(&mut r) { self.gen_bt.push(0x50F2A6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50E850, 0x50F2A6);
                edi = self.m.r32(ebp.wrapping_add(8));
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x50F308;
                continue;
            }
            0x50F2AD => {
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50F2B4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_518340(&mut r) { self.gen_bt.push(0x50F2B4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50E850, 0x50F2B4);
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x50F308;
                continue;
            }
            0x50F2B8 => {
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50F2BF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_518a50(&mut r) { self.gen_bt.push(0x50F2BF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50E850, 0x50F2BF);
                pc = 0x50F308;
                continue;
            }
            0x50F2C1 => {
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50F2C8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_519d80(&mut r) { self.gen_bt.push(0x50F2C8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50E850, 0x50F2C8);
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x50F308;
                continue;
            }
            0x50F2CC => {
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50F2D3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51a750(&mut r) { self.gen_bt.push(0x50F2D3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50E850, 0x50F2D3);
                pc = 0x50F308;
                continue;
            }
            0x50F2D5 => {
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50F2DC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5186a0(&mut r) { self.gen_bt.push(0x50F2DC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50E850, 0x50F2DC);
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x50F308;
                continue;
            }
            0x50F2E0 => {
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50F2E7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5196d0(&mut r) { self.gen_bt.push(0x50F2E7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50E850, 0x50F2E7);
                pc = 0x50F308;
                continue;
            }
            0x50F2E9 => {
                ecx = self.m.r32(ebx.wrapping_add(0x368));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x14));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50F2F6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50F2F6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50E850, 0x50F2F6);
                { let v = 0x190; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x50F2FB;
                continue;
            }
            0x50F2FB => {
                ecx = self.m.r32(ebx.wrapping_add(0x368));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x1C));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50F308);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50F308); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50E850, 0x50F308);
                pc = 0x50F308;
                continue;
            }
            0x50F308 => {
                ecx = self.m.r32(ebx.wrapping_add(0xFC));
                edx = self.m.r32(ebx.wrapping_add(0x100));
                ecx = ecx.wrapping_mul(0x51C);
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                edx = edx.wrapping_mul(0x9C);
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                edx = self.m.r32(esp.wrapping_add(0x10));
                self.m.w32(ebx.wrapping_add(0x44), (edi));
                self.m.w32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x4090), (edi));
                eax = edx.wrapping_sub(0x68);
                fl_a = eax; fl_b = 0x22;
                if fl_a > fl_b { pc = 0x50F37E; continue; }
                pc = 0x50F33B;
                continue;
            }
            0x50F33B => {
                ecx = (self.m.r8(eax.wrapping_add(0x50F52C)) as u32);
                pc = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x50F524));
                continue;
            }
            0x50F349 => {
                eax = edi.wrapping_sub(0x68);
                fl_a = eax; fl_b = 0x22;
                if fl_a > fl_b { pc = 0x50F35A; continue; }
                pc = 0x50F351;
                continue;
            }
            0x50F351 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50F356);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_50e800(&mut r) { self.gen_bt.push(0x50F356); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50E850, 0x50F356);
                fl_a = eax; fl_b = esi;
                if fl_a != fl_b { pc = 0x50F37E; continue; }
                pc = 0x50F35A;
                continue;
            }
            0x50F35A => {
                eax = self.m.r32(ebx.wrapping_add(0x284));
                fl_a = eax; fl_b = self.m.r32(ebx.wrapping_add(0x288));
                if fl_a != fl_b { pc = 0x50F37E; continue; }
                pc = 0x50F368;
                continue;
            }
            0x50F368 => {
                fl_a = edx; fl_b = 0x70;
                if fl_a == fl_b { pc = 0x50F37E; continue; }
                pc = 0x50F36D;
                continue;
            }
            0x50F36D => {
                fl_a = self.m.r32(ebx.wrapping_add(0x2CC)); fl_b = esi;
                if fl_a != fl_b { pc = 0x50F37E; continue; }
                pc = 0x50F375;
                continue;
            }
            0x50F375 => {
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50F37C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_50e710(&mut r) { self.gen_bt.push(0x50F37C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50E850, 0x50F37C);
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x50F37E;
                continue;
            }
            0x50F37E => {
                ecx = self.m.r32(ebx.wrapping_add(0x44));
                eax = ecx.wrapping_sub(0x68);
                fl_a = eax; fl_b = 0x22;
                if fl_a > fl_b { pc = 0x50F397; continue; }
                pc = 0x50F389;
                continue;
            }
            0x50F389 => {
                edx = (self.m.r8(eax.wrapping_add(0x50F558)) as u32);
                pc = self.m.r32(edx.wrapping_mul(4).wrapping_add(0x50F550));
                continue;
            }
            0x50F397 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x258)); fl_b = esi;
                if fl_a != fl_b { pc = 0x50F3D4; continue; }
                pc = 0x50F39F;
                continue;
            }
            0x50F39F => {
                fl_a = self.m.r32(ebx.wrapping_add(0x2CC)); fl_b = esi;
                if fl_a != fl_b { pc = 0x50F3D4; continue; }
                pc = 0x50F3A7;
                continue;
            }
            0x50F3A7 => {
                eax = self.m.r32(ebx.wrapping_add(0xFC));
                ecx = self.m.r32(ebx.wrapping_add(0x100));
                eax = eax.wrapping_mul(0x51C);
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = ecx.wrapping_mul(0x9C);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                self.m.w32(eax.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x4128), (esi));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x50F3D4 => {
                fl_a = ecx; fl_b = 0x74;
                if fl_a == fl_b { pc = 0x50F405; continue; }
                pc = 0x50F3D9;
                continue;
            }
            0x50F3D9 => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = 0xFFFFFFF4;
                fl_a = self.m.r32(eax.wrapping_add(0x5DC)); fl_b = ecx;
                edx = 0xC;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x50F3F4; continue; }
                pc = 0x50F3EE;
                continue;
            }
            0x50F3EE => {
                self.m.w32(eax.wrapping_add(0x5DC), (edx));
                pc = 0x50F3F4;
                continue;
            }
            0x50F3F4 => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(0x7E48)); fl_b = ecx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x50F405; continue; }
                pc = 0x50F3FF;
                continue;
            }
            0x50F3FF => {
                self.m.w32(eax.wrapping_add(0x7E48), (edx));
                pc = 0x50F405;
                continue;
            }
            0x50F405 => {
                eax = self.m.r32(ebx.wrapping_add(0xFC));
                ecx = self.m.r32(ebx.wrapping_add(0x100));
                eax = eax.wrapping_mul(0x51C);
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = ecx.wrapping_mul(0x9C);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(eax.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x4128), (1));
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x50f580 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_50f580(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x50F580, 0);
        let mut pc = 0x50F580u32;
        loop {
            match pc {
            0x50F580 => {
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                fl_a = esp; fl_b = 0x40C;
                esp = esp.wrapping_sub(0x40C);
                fl_a = self.m.r32(ecx.wrapping_add(0x45D8)); fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == fl_b { pc = 0x50F5A2; continue; }
                pc = 0x50F594;
                continue;
            }
            0x50F594 => {
                fl_a = self.m.r32(esp.wrapping_add(0x418)); fl_b = 0;
                if fl_a == fl_b { pc = 0x50F698; continue; }
                pc = 0x50F5A2;
                continue;
            }
            0x50F5A2 => {
                eax = eax.wrapping_mul(self.m.r32(esp.wrapping_add(0x41C)));
                ebx = eax;
                eax = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = (((self.m.r8(eax.wrapping_add(0xD94A)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x50F5BE; continue; }
                pc = 0x50F5B8;
                continue;
            }
            0x50F5B8 => {
                let addo = ebx;
                { let v = (self.m.r32(esi.wrapping_add(0x188)).wrapping_add(ebx)); self.m.w32(esi.wrapping_add(0x188), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x188)); fl_b = addo;
                pc = 0x50F5BE;
                continue;
            }
            0x50F5BE => {
                fl_a = ebx & ebx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x50F698; continue; }
                pc = 0x50F5C6;
                continue;
            }
            0x50F5C6 => {
                edx = self.m.r32(esi.wrapping_add(0xFC));
                eax = self.m.r32(esi.wrapping_add(0x100));
                edx = edx.wrapping_mul(0x51C);
                eax = eax.wrapping_mul(0x9C);
                let addo = ecx;
                edx = edx.wrapping_add(ecx);
                fl_a = edx; fl_b = addo;
                edi = eax.wrapping_add(edx.wrapping_mul(1));
                eax = self.m.r32(edi.wrapping_add(0x40EC));
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x50F698; continue; }
                pc = 0x50F5F1;
                continue;
            }
            0x50F5F1 => {
                edx = eax;
                fl_a = edx; fl_b = ebx;
                edx = edx.wrapping_sub(ebx);
                if (fl_a.wrapping_sub(fl_b) as i32) >= 0 { pc = 0x50F5F9; continue; }
                pc = 0x50F5F7;
                continue;
            }
            0x50F5F7 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x50F5F9;
                continue;
            }
            0x50F5F9 => {
                ecx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = (((self.m.r8(ecx.wrapping_add(0xD94A)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x50F60D; continue; }
                pc = 0x50F607;
                continue;
            }
            0x50F607 => {
                let addo = eax;
                { let v = (self.m.r32(esi.wrapping_add(0x188)).wrapping_add(eax)); self.m.w32(esi.wrapping_add(0x188), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x188)); fl_b = addo;
                pc = 0x50F60D;
                continue;
            }
            0x50F60D => {
                let addo = eax;
                { let v = (self.m.r32(edi.wrapping_add(0x40E4)).wrapping_add(eax)); self.m.w32(edi.wrapping_add(0x40E4), v); }
                fl_a = self.m.r32(edi.wrapping_add(0x40E4)); fl_b = addo;
                ecx = self.m.r32(esi.wrapping_add(0xFC));
                edi = self.m.r32(esi.wrapping_add(0x100));
                ecx = ecx.wrapping_mul(0x51C);
                edi = edi.wrapping_mul(0x9C);
                let addo = edi;
                ecx = ecx.wrapping_add(edi);
                fl_a = ecx; fl_b = addo;
                edi = self.m.r32(esi.wrapping_add(0x2C));
                self.m.w32(ecx.wrapping_add(edi.wrapping_mul(1)).wrapping_add(0x40EC), (edx));
                fl_a = self.m.r32(esi.wrapping_add(0x184)); fl_b = 0;
                if fl_a == fl_b { pc = 0x50F64A; continue; }
                pc = 0x50F640;
                continue;
            }
            0x50F640 => {
                self.m.w32(esi.wrapping_add(0x180), (0));
                pc = 0x50F64A;
                continue;
            }
            0x50F64A => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x50F698; continue; }
                pc = 0x50F64E;
                continue;
            }
            0x50F64E => {
                edx = self.m.r32(esi.wrapping_add(0xFC));
                ecx = self.m.r32(esi.wrapping_add(0x100));
                self.m.w32(esp.wrapping_add(8), (edx));
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(0x44)); fl_b = 0x6D;
                self.m.w32(esp.wrapping_add(0xC), (ecx));
                edx = (edx & !0xFF) | (((fl_a != fl_b) as u32) & 0xFF);
                ecx = 0;
                fl_a = 0; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x14), (eax));
                self.m.w32(esp.wrapping_add(0x18), (edx));
                edx = ecx.wrapping_add(0x14);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50F67E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x50F67E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50F580, 0x50F67E);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x50F698; continue; }
                pc = 0x50F682;
                continue;
            }
            0x50F682 => {
                edx = self.m.r32(eax);
                edx = self.m.r32(edx.wrapping_add(8));
                ecx = esp.wrapping_add(8);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x408; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x48; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50F698);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50F698); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50F580, 0x50F698);
                pc = 0x50F698;
                continue;
            }
            0x50F698 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x40C;
                esp = esp.wrapping_add(0x40C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x50f6b0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_50f6b0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x50F6B0, 0);
        let mut pc = 0x50F6B0u32;
        loop {
            match pc {
            0x50F6B0 => {
                eax = 0;
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60B748; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x10));
                ecx = self.m.r32(eax.wrapping_add(0xFC));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = 0x15;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50F6DC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x50F6DC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50F6B0, 0x50F6DC);
                { let v = 0x13C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50F6E8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x50F6E8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50F6B0, 0x50F6E8);
                { let v = 0x11C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50F6F7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x50F6F7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50F6B0, 0x50F6F7);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x18), (esi));
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x10), (0));
                if fl_a == 0 { pc = 0x50F715; continue; }
                pc = 0x50F70A;
                continue;
            }
            0x50F70A => {
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50F715);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5045c0(&mut r) { self.gen_bt.push(0x50F715); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50F6B0, 0x50F715);
                pc = 0x50F715;
                continue;
            }
            0x50F715 => {
                ecx = self.m.r32(esp.wrapping_add(8));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x50f730 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_50f730(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x50F730, 0);
        let mut pc = 0x50F730u32;
        loop {
            match pc {
            0x50F730 => {
                fl_a = esp; fl_b = 0x40C;
                esp = esp.wrapping_sub(0x40C);
                ecx = self.m.r32(esi.wrapping_add(0x100));
                eax = self.m.r32(esi.wrapping_add(0xFC));
                self.m.w32(esp.wrapping_add(4), (ecx));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx.wrapping_add(0x14);
                self.m.w32(esp.wrapping_add(4), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50F755);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x50F755); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50F730, 0x50F755);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x50F76E; continue; }
                pc = 0x50F759;
                continue;
            }
            0x50F759 => {
                edx = self.m.r32(eax);
                edx = self.m.r32(edx.wrapping_add(8));
                ecx = esp;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x408; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x47; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50F76E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50F76E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50F730, 0x50F76E);
                pc = 0x50F76E;
                continue;
            }
            0x50F76E => {
                fl_a = self.m.r32(esi.wrapping_add(0x1C4)); fl_b = 1;
                if fl_a != fl_b { pc = 0x50F799; continue; }
                pc = 0x50F777;
                continue;
            }
            0x50F777 => {
                eax = self.m.r32(esi.wrapping_add(0x84));
                ecx = self.m.r32(esi.wrapping_add(0x88));
                self.m.w32(esi.wrapping_add(0x1C4), (2));
                self.m.w32(esi.wrapping_add(0x1CC), (eax));
                self.m.w32(esi.wrapping_add(0x1D0), (ecx));
                pc = 0x50F799;
                continue;
            }
            0x50F799 => {
                fl_a = self.m.r32(esi.wrapping_add(0x1BC)); fl_b = 0;
                if fl_a != fl_b { pc = 0x50F7DE; continue; }
                pc = 0x50F7A2;
                continue;
            }
            0x50F7A2 => {
                eax = self.m.r32(esi.wrapping_add(0xFC));
                ecx = self.m.r32(esi.wrapping_add(0x100));
                eax = eax.wrapping_mul(0x51C);
                edx = self.m.r32(esi.wrapping_add(0x2C));
                ecx = ecx.wrapping_mul(0x9C);
                let addo = 0x4628;
                edx = edx.wrapping_add(0x4628);
                fl_a = edx; fl_b = addo;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                let addo = 1;
                { let v = (self.m.r32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x564)).wrapping_add(1)); self.m.w32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x564), v); }
                fl_a = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x564)); fl_b = addo;
                eax = ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x564);
                self.m.w32(esi.wrapping_add(0x1BC), (1));
                pc = 0x50F7DE;
                continue;
            }
            0x50F7DE => {
                let addo = 0x40C;
                esp = esp.wrapping_add(0x40C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x50f7f0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_50f7f0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x50F7F0, 0);
        let mut pc = 0x50F7F0u32;
        loop {
            match pc {
            0x50F7F0 => {
                fl_a = self.m.r32(esi.wrapping_add(0x44)); fl_b = 0x67;
                if fl_a != fl_b { pc = 0x50F801; continue; }
                pc = 0x50F7F6;
                continue;
            }
            0x50F7F6 => {
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x38));
                { let v = 0x65; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50F801);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50F801); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50F7F0, 0x50F801);
                pc = 0x50F801;
                continue;
            }
            0x50F801 => {
                self.m.w32(esi.wrapping_add(0x28C), (0));
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x50f810 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_50f810(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x50F810, 0);
        let mut pc = 0x50F810u32;
        loop {
            match pc {
            0x50F810 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(ecx.wrapping_add(0x380));
                fl_a = ebp & ebp; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == 0 { pc = 0x50F8EC; continue; }
                pc = 0x50F822;
                continue;
            }
            0x50F822 => {
                edi = self.m.r32(ecx.wrapping_add(0x384));
                fl_a = edi; fl_b = ebp;
                edi = edi.wrapping_sub(ebp);
                eax = edi;
                edx = 0xCCC;
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                esi = eax;
                esi = (esi >> 16) | (edx.wrapping_shl(16));
                fl_a = esi; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = edi;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = eax; fl_b = 0x20C;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x50F870; continue; }
                pc = 0x50F84A;
                continue;
            }
            0x50F84A => {
                eax = esi;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = eax; fl_b = 0x20C;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x50F872; continue; }
                pc = 0x50F858;
                continue;
            }
            0x50F858 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                eax = (eax & !0xFF) | ((((fl_a as i32) >= 0) as u32) & 0xFF);
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                eax = eax & 0xFFFFFBE8;
                fl_a = eax; fl_b = 0;
                let addo = 0x20C;
                eax = eax.wrapping_add(0x20C);
                fl_a = eax; fl_b = addo;
                esi = eax;
                pc = 0x50F872;
                continue;
            }
            0x50F870 => {
                esi = edi;
                pc = 0x50F872;
                continue;
            }
            0x50F872 => {
                edi = self.m.r32(ecx.wrapping_add(0x2C));
                edx = self.m.r32(edi.wrapping_add(0x77D4));
                fl_c = ((edx as u64) >> (32 - 16)) as u32 & 1;
                edx = edx.wrapping_shl(0x10 & 31);
                fl_a = edx; fl_b = 0;
                eax = 0x51EB851F;
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                fl_c = (((edx as i32) >> (4 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (4 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = edx;
                fl_c = (eax >> (31 - 1)) & 1;
                eax = (eax >> (0x1F & 31));
                fl_a = eax; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                ebx = edi;
                edx = self.m.r32(ebx.wrapping_add(0x5EC));
                fl_a = 0; fl_b = edx;
                edx = 0u32.wrapping_sub(edx);
                edx = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                edx = edx & 6;
                fl_a = edx; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x14;
                edx = edx.wrapping_add(0x14);
                fl_a = edx; fl_b = addo;
                let addo = self.m.r32(ecx.wrapping_add(0x10C));
                edx = edx.wrapping_add(self.m.r32(ecx.wrapping_add(0x10C)));
                fl_a = edx; fl_b = addo;
                eax = esi;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let p = (eax as i32 as i64) * (self.m.r32(ebx.wrapping_add(0x8154)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                esi = eax;
                eax = self.m.r32(ecx.wrapping_add(0x88));
                ecx = self.m.r32(ecx.wrapping_add(0x84));
                let addo = 0x1800000;
                eax = eax.wrapping_add(0x1800000);
                fl_a = eax; fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                let addo = ebp;
                esi = esi.wrapping_add(ebp);
                fl_a = esi; fl_b = addo;
                { let p = (eax as i32 as i64) * (esi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(edi.wrapping_add(0x524));
                fl_a = eax; fl_b = 0x1D00000;
                eax = eax.wrapping_sub(0x1D00000);
                { let v = 0x30000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50F8EC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_542060(&mut r) { self.gen_bt.push(0x50F8EC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50F810, 0x50F8EC);
                pc = 0x50F8EC;
                continue;
            }
            0x50F8EC => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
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

    /// WA 0x50f900 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_50f900(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x50F900, 0);
        let mut pc = 0x50F900u32;
        loop {
            match pc {
            0x50F900 => {
                fl_a = esp; fl_b = 0x38;
                esp = esp.wrapping_sub(0x38);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x40));
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ebx.wrapping_add(0x88));
                self.m.w32(esp.wrapping_add(0x24), (0));
                ecx = self.m.r32(eax.wrapping_add(0x779C));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(ebx.wrapping_add(0x84));
                edx = ecx.wrapping_sub(0x100000);
                fl_a = edi; fl_b = edx;
                self.m.w32(esp.wrapping_add(0x20), (edi));
                self.m.w32(esp.wrapping_add(0x24), (esi));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x50F95E; continue; }
                pc = 0x50F93A;
                continue;
            }
            0x50F93A => {
                edx = self.m.r32(eax.wrapping_add(0x77A0));
                let addo = 0x100000;
                edx = edx.wrapping_add(0x100000);
                fl_a = edx; fl_b = addo;
                fl_a = edi; fl_b = edx;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x50F95E; continue; }
                pc = 0x50F94A;
                continue;
            }
            0x50F94A => {
                edx = self.m.r32(eax.wrapping_add(0x77A4));
                fl_a = edx; fl_b = 0x100000;
                edx = edx.wrapping_sub(0x100000);
                fl_a = esi; fl_b = edx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x50FAFB; continue; }
                pc = 0x50F95E;
                continue;
            }
            0x50F95E => {
                edx = self.m.r32(ebx.wrapping_add(0x158));
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x50F97E; continue; }
                pc = 0x50F968;
                continue;
            }
            0x50F968 => {
                edx = self.m.r32(eax.wrapping_add(0x3608));
                fl_a = edx; fl_b = 0x100;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x50F985; continue; }
                pc = 0x50F976;
                continue;
            }
            0x50F976 => {
                edx = self.m.r32(eax.wrapping_add(0x3604));
                pc = 0x50F985;
                continue;
            }
            0x50F97E => {
                edx = self.m.r32(eax.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x2600));
                pc = 0x50F985;
                continue;
            }
            0x50F985 => {
                self.m.w32(esp.wrapping_add(0x4C), (edx));
                edx = self.m.r32(ebx.wrapping_add(0x90));
                self.m.w32(esp.wrapping_add(0x1C), (edx));
                edx = self.m.r32(ebx.wrapping_add(0x94));
                let addo = 0x300000;
                ecx = ecx.wrapping_add(0x300000);
                fl_a = ecx; fl_b = addo;
                fl_a = edi; fl_b = ecx;
                self.m.w32(esp.wrapping_add(0x18), (edx));
                ebp = edi;
                self.m.w32(esp.wrapping_add(0x14), (esi));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x50F9AF; continue; }
                pc = 0x50F9AD;
                continue;
            }
            0x50F9AD => {
                ebp = ecx;
                pc = 0x50F9AF;
                continue;
            }
            0x50F9AF => {
                ecx = self.m.r32(eax.wrapping_add(0x77A0));
                let addo = 0xFFD00000;
                ecx = ecx.wrapping_add(0xFFD00000);
                fl_a = ecx; fl_b = addo;
                fl_a = ebp; fl_b = ecx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x50F9C1; continue; }
                pc = 0x50F9BF;
                continue;
            }
            0x50F9BF => {
                ebp = ecx;
                pc = 0x50F9C1;
                continue;
            }
            0x50F9C1 => {
                eax = self.m.r32(eax.wrapping_add(0x77A4));
                let addo = 0x300000;
                eax = eax.wrapping_add(0x300000);
                fl_a = eax; fl_b = addo;
                fl_a = esi; fl_b = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x50F9D4; continue; }
                pc = 0x50F9D0;
                continue;
            }
            0x50F9D0 => {
                self.m.w32(esp.wrapping_add(0x14), (eax));
                pc = 0x50F9D4;
                continue;
            }
            0x50F9D4 => {
                eax = self.m.r32(esp.wrapping_add(0x1C));
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x50F9E0; continue; }
                pc = 0x50F9DC;
                continue;
            }
            0x50F9DC => {
                fl_a = edx & edx; fl_b = 0;
                if fl_a == 0 { pc = 0x50F9FC; continue; }
                pc = 0x50F9E0;
                continue;
            }
            0x50F9E0 => {
                edi = edx;
                fl_a = 0; fl_b = edi;
                edi = 0u32.wrapping_sub(edi);
                esi = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50F9EB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_575730(&mut r) { self.gen_bt.push(0x50F9EB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50F900, 0x50F9EB);
                edi = self.m.r32(esp.wrapping_add(0x20));
                esi = self.m.r32(esp.wrapping_add(0x24));
                ecx = 0x8000;
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                pc = 0x50FA00;
                continue;
            }
            0x50F9FC => {
                ecx = self.m.r32(esp.wrapping_add(0x28));
                pc = 0x50FA00;
                continue;
            }
            0x50FA00 => {
                eax = self.m.r32(ebx.wrapping_add(0x10C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x50));
                let addo = 0x20;
                eax = eax.wrapping_add(0x20);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x1C));
                edx = ecx.wrapping_mul(4).wrapping_add(0xD0001);
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(ecx.wrapping_add(0x524));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50FA2A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_542060(&mut r) { self.gen_bt.push(0x50FA2A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50F900, 0x50FA2A);
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                fl_a = edi; fl_b = ebp;
                edi = edi.wrapping_sub(ebp);
                self.m.w32(esp.wrapping_add(0x30), (edi));
                edi = self.m.r32(esp.wrapping_add(0x14));
                fl_a = esi; fl_b = edi;
                esi = esi.wrapping_sub(edi);
                eax = esp.wrapping_add(0x30);
                self.m.w32(esp.wrapping_add(0x34), (esi));
                ecx = self.m.r32(edx.wrapping_add(0x5C4));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50FA4A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50FA4A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50F900, 0x50FA4A);
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                ecx = eax;
                eax = 0x66666667;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                fl_c = (((edx as i32) >> (2 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (2 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = edx;
                fl_c = (eax >> (31 - 1)) & 1;
                eax = (eax >> (0x1F & 31));
                fl_a = eax; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                edx = esp.wrapping_add(0x38);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50FA6A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_565ad0(&mut r) { self.gen_bt.push(0x50FA6A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50F900, 0x50FA6A);
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x7324));
                eax = self.m.r32(eax.wrapping_add(0x7328));
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x2C);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x34);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(ebx.wrapping_add(0x360));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 6; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x50);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50FA9D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb070(&mut r) { self.gen_bt.push(0x50FA9D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50F900, 0x50FA9D);
                edx = self.m.r32(esp.wrapping_add(0x1C));
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                esi = eax;
                eax = self.m.r32(esp.wrapping_add(0x18));
                self.m.w32(esp.wrapping_add(0x30), (edx));
                edx = esp.wrapping_add(0x30);
                self.m.w32(esp.wrapping_add(0x34), (eax));
                eax = self.m.r32(ecx.wrapping_add(0x5C4));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50FABF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50FABF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50F900, 0x50FABF);
                ecx = self.m.r32(esp.wrapping_add(0x28));
                edx = self.m.r32(esp.wrapping_add(0x2C));
                eax = self.m.r32(esp.wrapping_add(0x34));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x38));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = ((eax as u64) >> (32 - 5)) as u32 & 1;
                eax = eax.wrapping_shl(5 & 31);
                fl_a = eax; fl_b = 0;
                fl_c = ((ecx as u64) >> (32 - 5)) as u32 & 1;
                ecx = ecx.wrapping_shl(5 & 31);
                fl_a = ecx; fl_b = 0;
                edx = edi;
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                eax = self.m.r32(esp.wrapping_add(0x58));
                fl_a = ebp; fl_b = ecx;
                ebp = ebp.wrapping_sub(ecx);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax.wrapping_mul(4).wrapping_add(0xD0000);
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(eax.wrapping_add(0x524));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50FAFB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_542200(&mut r) { self.gen_bt.push(0x50FAFB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50F900, 0x50FAFB);
                pc = 0x50FAFB;
                continue;
            }
            0x50FAFB => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x38;
                esp = esp.wrapping_add(0x38);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x50fb10 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_50fb10(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x50FB10, 0);
        let mut pc = 0x50FB10u32;
        loop {
            match pc {
            0x50FB10 => {
                eax = self.m.r32(esi.wrapping_add(0x39C));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = esi.wrapping_add(0x398);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x1999;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50FB29);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546a90(&mut r) { self.gen_bt.push(0x50FB29); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50FB10, 0x50FB29);
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(edi); fl_b = eax;
                if fl_a == fl_b { pc = 0x50FB43; continue; }
                pc = 0x50FB2F;
                continue;
            }
            0x50FB2F => {
                fl_a = self.m.r32(esi.wrapping_add(0x104)); fl_b = eax;
                if fl_a == fl_b { pc = 0x50FB43; continue; }
                pc = 0x50FB37;
                continue;
            }
            0x50FB37 => {
                self.m.w32(esi.wrapping_add(0x38C), (eax));
                self.m.w32(esi.wrapping_add(0x394), (eax));
                pc = 0x50FB43;
                continue;
            }
            0x50FB43 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x50fb50 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_50fb50(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x50FB50, 0);
        let mut pc = 0x50FB50u32;
        loop {
            match pc {
            0x50FB50 => {
                fl_a = esp; fl_b = 0x18;
                esp = esp.wrapping_sub(0x18);
                eax = self.m.r32(esi.wrapping_add(0x398));
                fl_a = eax & eax; fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esi.wrapping_add(0x1B0));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x10), (ebp));
                self.m.w32(esp.wrapping_add(0x14), (eax));
                if fl_a == 0 { pc = 0x50FCC8; continue; }
                pc = 0x50FB72;
                continue;
            }
            0x50FB72 => {
                fl_a = self.m.r32(esi.wrapping_add(0x374)); fl_b = 0;
                if fl_a == fl_b { pc = 0x50FCC8; continue; }
                pc = 0x50FB7F;
                continue;
            }
            0x50FB7F => {
                fl_a = self.m.r32(esi.wrapping_add(0x28C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x50FCC8; continue; }
                pc = 0x50FB8C;
                continue;
            }
            0x50FB8C => {
                eax = self.m.r32(esi.wrapping_add(0x1A8));
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x14);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x28F;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50FBA5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546a90(&mut r) { self.gen_bt.push(0x50FBA5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50FB50, 0x50FBA5);
                eax = self.m.r32(esp.wrapping_add(0x10));
                edi = self.m.r32(esi.wrapping_add(0x2C));
                ebx = self.m.r32(edi.wrapping_add(0x8154));
                fl_a = eax; fl_b = ebp;
                eax = eax.wrapping_sub(ebp);
                { let p = (eax as i32 as i64) * (ebx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = ebp;
                eax = eax.wrapping_add(ebp);
                fl_a = eax; fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = self.m.r32(esi.wrapping_add(0x39C));
                self.m.w32(esp.wrapping_add(0x10), (eax));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x18);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x1999;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50FBD9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546a90(&mut r) { self.gen_bt.push(0x50FBD9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50FB50, 0x50FBD9);
                ecx = self.m.r32(esi.wrapping_add(0x398));
                eax = self.m.r32(esp.wrapping_add(0x14));
                ebp = self.m.r32(esi.wrapping_add(0x88));
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                { let p = (eax as i32 as i64) * (ebx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                ebx = eax;
                eax = self.m.r32(esi.wrapping_add(0x158));
                let addo = ecx;
                ebx = ebx.wrapping_add(ecx);
                fl_a = ebx; fl_b = addo;
                ecx = self.m.r32(esi.wrapping_add(0x84));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x20), (ecx));
                if (fl_a as i32) >= 0 { pc = 0x50FC25; continue; }
                pc = 0x50FC0C;
                continue;
            }
            0x50FC0C => {
                eax = self.m.r32(edi.wrapping_add(0x3608));
                fl_a = eax; fl_b = 0x100;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x50FC2C; continue; }
                pc = 0x50FC19;
                continue;
            }
            0x50FC19 => {
                edx = self.m.r32(edi.wrapping_add(0x3604));
                self.m.w32(esp.wrapping_add(0x14), (edx));
                pc = 0x50FC30;
                continue;
            }
            0x50FC25 => {
                eax = self.m.r32(edi.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x2600));
                pc = 0x50FC2C;
                continue;
            }
            0x50FC2C => {
                self.m.w32(esp.wrapping_add(0x14), (eax));
                pc = 0x50FC30;
                continue;
            }
            0x50FC30 => {
                ecx = self.m.r32(edi.wrapping_add(0x77D4));
                eax = 0x51EB851F;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                fl_c = (((edx as i32) >> (3 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (3 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                ecx = edx;
                fl_c = (ecx >> (31 - 1)) & 1;
                ecx = (ecx >> (0x1F & 31));
                fl_a = ecx; fl_b = 0;
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                fl_a = (((ecx & 0xFF) & 1) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x50FC54; continue; }
                pc = 0x50FC4C;
                continue;
            }
            0x50FC4C => {
                eax = self.m.r32(edi.wrapping_add(0x7324));
                pc = 0x50FC5A;
                continue;
            }
            0x50FC54 => {
                eax = self.m.r32(edi.wrapping_add(0x732C));
                pc = 0x50FC5A;
                continue;
            }
            0x50FC5A => {
                edi = self.m.r32(edi.wrapping_add(0x7328));
                edx = esp.wrapping_add(0x1C);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esi.wrapping_add(0x370));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x374));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x2C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50FC7E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_540290(&mut r) { self.gen_bt.push(0x50FC7E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50FB50, 0x50FC7E);
                edx = self.m.r32(esp.wrapping_add(0x18));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x24));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x20));
                ecx = ebx.wrapping_add(ebx.wrapping_mul(4));
                let addo = ecx;
                ecx = ecx.wrapping_add(ecx);
                fl_a = ecx; fl_b = addo;
                let addo = ecx;
                ecx = ecx.wrapping_add(ecx);
                fl_a = ecx; fl_b = addo;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = self.m.r32(esp.wrapping_add(0x30));
                eax = eax.wrapping_add(self.m.r32(esp.wrapping_add(0x30)));
                fl_a = eax; fl_b = addo;
                fl_a = ebp; fl_b = ecx;
                ebp = ebp.wrapping_sub(ecx);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x28));
                ecx = eax.wrapping_mul(4).wrapping_add(0xD00FF);
                eax = self.m.r32(esi.wrapping_add(0x2C));
                fl_a = ebp; fl_b = 0x80000;
                ebp = ebp.wrapping_sub(0x80000);
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(eax.wrapping_add(0x524));
                edx = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50FCC8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_542200(&mut r) { self.gen_bt.push(0x50FCC8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50FB50, 0x50FCC8);
                pc = 0x50FCC8;
                continue;
            }
            0x50FCC8 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x18;
                esp = esp.wrapping_add(0x18);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x50fcd0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_50fcd0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x50FCD0, 0);
        let mut pc = 0x50FCD0u32;
        loop {
            match pc {
            0x50FCD0 => {
                fl_a = esp; fl_b = 0x10;
                esp = esp.wrapping_sub(0x10);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                eax = esp.wrapping_add(8);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x14);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x14);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x10);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50FCEE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_512e80(&mut r) { self.gen_bt.push(0x50FCEE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50FCD0, 0x50FCEE);
                eax = self.m.r32(esi.wrapping_add(0xFC));
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                eax = eax.wrapping_mul(0x51C);
                fl_a = (((self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x4628)) as u32) & 8) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x50FD0F; continue; }
                pc = 0x50FD07;
                continue;
            }
            0x50FD07 => {
                { let v = (self.m.r32(esp.wrapping_add(4)) | 0x200000); self.m.w32(esp.wrapping_add(4), v); }
                fl_a = self.m.r32(esp.wrapping_add(4)); fl_b = 0;
                pc = 0x50FD0F;
                continue;
            }
            0x50FD0F => {
                fl_a = self.m.r32(esi.wrapping_add(0x148)); fl_b = 0;
                if fl_a == fl_b { pc = 0x50FD20; continue; }
                pc = 0x50FD18;
                continue;
            }
            0x50FD18 => {
                { let v = (self.m.r32(esp.wrapping_add(4)) | 0x400000); self.m.w32(esp.wrapping_add(4), v); }
                fl_a = self.m.r32(esp.wrapping_add(4)); fl_b = 0;
                pc = 0x50FD20;
                continue;
            }
            0x50FD20 => {
                eax = self.m.r32(esi.wrapping_add(0x158));
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x50FD3F; continue; }
                pc = 0x50FD2A;
                continue;
            }
            0x50FD2A => {
                eax = self.m.r32(ecx.wrapping_add(0x3608));
                fl_a = eax; fl_b = 0x100;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x50FD46; continue; }
                pc = 0x50FD37;
                continue;
            }
            0x50FD37 => {
                eax = self.m.r32(ecx.wrapping_add(0x3604));
                pc = 0x50FD46;
                continue;
            }
            0x50FD3F => {
                eax = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x2600));
                pc = 0x50FD46;
                continue;
            }
            0x50FD46 => {
                esi = self.m.r32(esi.wrapping_add(0x44));
                edx = esi.wrapping_sub(0x68);
                fl_a = edx; fl_b = 0x22;
                if fl_a > fl_b { pc = 0x50FD68; continue; }
                pc = 0x50FD51;
                continue;
            }
            0x50FD51 => {
                edx = (self.m.r8(edx.wrapping_add(0x50FD9C)) as u32);
                pc = self.m.r32(edx.wrapping_mul(4).wrapping_add(0x50FD94));
                continue;
            }
            0x50FD5F => {
                eax = eax.wrapping_mul(4).wrapping_add(0xC0000);
                pc = 0x50FD6F;
                continue;
            }
            0x50FD68 => {
                eax = eax.wrapping_mul(4).wrapping_add(0xD0000);
                pc = 0x50FD6F;
                continue;
            }
            0x50FD6F => {
                edx = self.m.r32(esp.wrapping_add(8));
                ecx = self.m.r32(ecx.wrapping_add(0x524));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(8));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x14));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x20));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50FD8E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_542060(&mut r) { self.gen_bt.push(0x50FD8E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50FCD0, 0x50FD8E);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

    /// WA 0x50fdc0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_50fdc0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x50FDC0, 0);
        let mut pc = 0x50FDC0u32;
        loop {
            match pc {
            0x50FDC0 => {
                fl_a = esp; fl_b = 0x128;
                esp = esp.wrapping_sub(0x128);
                eax = self.m.r32(esi.wrapping_add(0x10C));
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                edx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (eax));
                eax = self.m.r32(ecx.wrapping_add(0x24));
                self.m.w32(esp.wrapping_add(4), (eax));
                fl_a = self.m.r32(eax.wrapping_add(0xF380)); fl_b = edx;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = (edx & !0xFF) | (((fl_a != fl_b) as u32) & 0xFF);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = (((self.m.r8(eax.wrapping_add(0xD99D)) as u32)) & 0xFF); fl_b = ((1) & 0xFF);
                edx = self.m.r32(edx.wrapping_mul(4).wrapping_add(0x6A900C));
                self.m.w32(esp.wrapping_add(0x2C), (edx));
                if fl_a != fl_b { pc = 0x50FE07; continue; }
                pc = 0x50FDFF;
                continue;
            }
            0x50FDFF => {
                self.m.w32(esp.wrapping_add(0x20), (7));
                pc = 0x50FE07;
                continue;
            }
            0x50FE07 => {
                ebp = self.m.r32(ecx.wrapping_add(0x7644));
                eax = self.m.r32(esi.wrapping_add(0x104));
                fl_a = 0; fl_b = ebp;
                ebp = 0u32.wrapping_sub(ebp);
                ebp = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                ebp = ebp & 0x4000000;
                fl_a = ebp; fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x50FE4D; continue; }
                pc = 0x50FE21;
                continue;
            }
            0x50FE21 => {
                fl_a = self.m.r32(esi.wrapping_add(0x108)); fl_b = 0;
                if fl_a != fl_b { pc = 0x50FE4D; continue; }
                pc = 0x50FE2A;
                continue;
            }
            0x50FE2A => {
                edx = self.m.r32(ecx.wrapping_add(0x77D4));
                eax = 0x51EB851F;
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                fl_c = (((edx as i32) >> (3 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (3 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = edx;
                fl_c = (eax >> (31 - 1)) & 1;
                eax = (eax >> (0x1F & 31));
                fl_a = eax; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_a = (((eax & 0xFF) & 1) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x50FE4D; continue; }
                pc = 0x50FE45;
                continue;
            }
            0x50FE45 => {
                self.m.w32(esp.wrapping_add(0x20), (6));
                pc = 0x50FE4D;
                continue;
            }
            0x50FE4D => {
                fl_a = self.m.r32(esi.wrapping_add(0x148)); fl_b = 0;
                edx = self.m.r32(ecx.wrapping_add(0x7324));
                self.m.w32(esp.wrapping_add(0x24), (edx));
                if fl_a == fl_b { pc = 0x50FE85; continue; }
                pc = 0x50FE60;
                continue;
            }
            0x50FE60 => {
                edx = self.m.r32(ecx.wrapping_add(0x77D4));
                eax = 0x51EB851F;
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                fl_c = (((edx as i32) >> (3 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (3 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = edx;
                fl_c = (eax >> (31 - 1)) & 1;
                eax = (eax >> (0x1F & 31));
                fl_a = eax; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_a = (((eax & 0xFF) & 1) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x50FE85; continue; }
                pc = 0x50FE7B;
                continue;
            }
            0x50FE7B => {
                edx = self.m.r32(ecx.wrapping_add(0x7314));
                self.m.w32(esp.wrapping_add(0x24), (edx));
                pc = 0x50FE85;
                continue;
            }
            0x50FE85 => {
                eax = self.m.r32(esi.wrapping_add(0x158));
                fl_a = eax & eax; fl_b = 0;
                ebx = self.m.r32(esi.wrapping_add(0x84));
                edi = self.m.r32(esi.wrapping_add(0x88));
                self.m.w32(esp.wrapping_add(0x1C), (ebx));
                self.m.w32(esp.wrapping_add(0x28), (edi));
                if (fl_a as i32) >= 0 { pc = 0x50FEC2; continue; }
                pc = 0x50FEA3;
                continue;
            }
            0x50FEA3 => {
                eax = self.m.r32(ecx.wrapping_add(0x3608));
                fl_a = eax; fl_b = 0x100;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x50FEB6; continue; }
                pc = 0x50FEB0;
                continue;
            }
            0x50FEB0 => {
                self.m.w32(esp.wrapping_add(0x18), (eax));
                pc = 0x50FECD;
                continue;
            }
            0x50FEB6 => {
                eax = self.m.r32(ecx.wrapping_add(0x3604));
                self.m.w32(esp.wrapping_add(0x18), (eax));
                pc = 0x50FECD;
                continue;
            }
            0x50FEC2 => {
                ecx = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x2600));
                self.m.w32(esp.wrapping_add(0x18), (ecx));
                pc = 0x50FECD;
                continue;
            }
            0x50FECD => {
                fl_a = self.m.r32(esi.wrapping_add(0x44)); fl_b = 0x78;
                if fl_a != fl_b { pc = 0x50FF95; continue; }
                pc = 0x50FED7;
                continue;
            }
            0x50FED7 => {
                edx = self.m.r32(esp.wrapping_add(0x10));
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 0x1E7;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x50FEF0; continue; }
                pc = 0x50FEE7;
                continue;
            }
            0x50FEE7 => {
                fl_a = self.m.r32(esi.wrapping_add(0x104)); fl_b = 0;
                if fl_a == fl_b { pc = 0x50FEFD; continue; }
                pc = 0x50FEF0;
                continue;
            }
            0x50FEF0 => {
                fl_a = self.m.r32(esi.wrapping_add(0x1C0)); fl_b = 0;
                if fl_a != fl_b { pc = 0x50FF95; continue; }
                pc = 0x50FEFD;
                continue;
            }
            0x50FEFD => {
                eax = self.m.r32(esi.wrapping_add(0x220));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x50FF95; continue; }
                pc = 0x50FF0B;
                continue;
            }
            0x50FF0B => {
                ecx = esp.wrapping_add(0x30);
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50FF18);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_565ad0(&mut r) { self.gen_bt.push(0x50FF18); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50FDC0, 0x50FF18);
                edx = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(edx.wrapping_add(0x7328));
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x14);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x2C));
                edx = esp.wrapping_add(0x1C);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x2C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esi.wrapping_add(0x358));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x48);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50FF4C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb070(&mut r) { self.gen_bt.push(0x50FF4C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50FDC0, 0x50FF4C);
                edx = self.m.r32(esp.wrapping_add(0x10));
                ecx = self.m.r32(esp.wrapping_add(0x14));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x28));
                ecx = eax.wrapping_mul(4).wrapping_add(0xD0100);
                eax = self.m.r32(esi.wrapping_add(0x2C));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(eax.wrapping_add(0x524));
                edx = edi.wrapping_sub(0x190000);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50FF79);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_542200(&mut r) { self.gen_bt.push(0x50FF79); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50FDC0, 0x50FF79);
                fl_a = self.m.r32(esi.wrapping_add(0x394)); fl_b = 0x10000;
                if fl_a != fl_b { pc = 0x50FF95; continue; }
                pc = 0x50FF85;
                continue;
            }
            0x50FF85 => {
                ecx = self.m.r32(esp.wrapping_add(0x2C));
                ecx = ecx.wrapping_mul(0xFFFF0000);
                let addo = ecx;
                edi = edi.wrapping_add(ecx);
                fl_a = edi; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x28), (edi));
                pc = 0x50FF95;
                continue;
            }
            0x50FF95 => {
                ebx = self.m.r32(esi.wrapping_add(0x390));
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x510247; continue; }
                pc = 0x50FFA3;
                continue;
            }
            0x50FFA3 => {
                ecx = self.m.r32(esi.wrapping_add(0x394));
                fl_a = ecx; fl_b = ebx;
                ecx = ecx.wrapping_sub(ebx);
                eax = ecx;
                edx = 0xCCC;
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                edi = eax;
                edi = (edi >> 16) | (edx.wrapping_shl(16));
                fl_a = edi; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = ecx;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = eax; fl_b = 0x20C;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x50FFF1; continue; }
                pc = 0x50FFCB;
                continue;
            }
            0x50FFCB => {
                eax = edi;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = eax; fl_b = 0x20C;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x50FFF3; continue; }
                pc = 0x50FFD9;
                continue;
            }
            0x50FFD9 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edi & edi; fl_b = 0;
                eax = (eax & !0xFF) | ((((fl_a as i32) >= 0) as u32) & 0xFF);
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                eax = eax & 0xFFFFFBE8;
                fl_a = eax; fl_b = 0;
                let addo = 0x20C;
                eax = eax.wrapping_add(0x20C);
                fl_a = eax; fl_b = addo;
                edi = eax;
                pc = 0x50FFF3;
                continue;
            }
            0x50FFF1 => {
                edi = ecx;
                pc = 0x50FFF3;
                continue;
            }
            0x50FFF3 => {
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                eax = edi;
                { let p = (eax as i32 as i64) * (self.m.r32(ecx.wrapping_add(0x8154)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                edi = eax;
                eax = self.m.r32(esp.wrapping_add(0x28));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                let addo = ebx;
                edi = edi.wrapping_add(ebx);
                fl_a = edi; fl_b = addo;
                let addo = 0x1800000;
                eax = eax.wrapping_add(0x1800000);
                fl_a = eax; fl_b = addo;
                { let p = (eax as i32 as i64) * (edi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                edi = eax;
                eax = self.m.r32(esi.wrapping_add(0xFC));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = eax;
                edx = edx.wrapping_mul(0x51C);
                fl_a = edi; fl_b = 0x1800000;
                edi = edi.wrapping_sub(0x1800000);
                fl_a = self.m.r32(edx.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x4618)); fl_b = 0;
                if fl_a != fl_b { pc = 0x510173; continue; }
                pc = 0x51003F;
                continue;
            }
            0x51003F => {
                edx = self.m.r32(ecx.wrapping_add(0x24));
                eax = eax.wrapping_mul(0xBB8);
                fl_a = (((self.m.r8(eax.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(0x766)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x510173; continue; }
                pc = 0x510056;
                continue;
            }
            0x510056 => {
                fl_a = (((self.m.r8(edx.wrapping_add(0xD99D)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                eax = esi.wrapping_add(0x2F0);
                ebx = esi.wrapping_add(0x301);
                if (fl_a as u8 as i8) <= (fl_b as u8 as i8) { pc = 0x510072; continue; }
                pc = 0x51006B;
                continue;
            }
            0x51006B => {
                eax = 0x661654;
                ebx = eax;
                pc = 0x510072;
                continue;
            }
            0x510072 => {
                fl_a = self.m.r32(ecx.wrapping_add(0x7640)); fl_b = 2;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5100F4; continue; }
                pc = 0x51007B;
                continue;
            }
            0x51007B => {
                ecx = self.m.r32(ecx.wrapping_add(0x7328));
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x14);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x1C);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x30));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esi.wrapping_add(0x350));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x34));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5100A8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb070(&mut r) { self.gen_bt.push(0x5100A8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50FDC0, 0x5100A8);
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                fl_a = self.m.r32(ecx.wrapping_add(0x45D8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5100C2; continue; }
                pc = 0x5100B4;
                continue;
            }
            0x5100B4 => {
                edx = self.m.r32(esp.wrapping_add(0x14));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edi.wrapping_sub(0x190000);
                pc = 0x5100D6;
                continue;
            }
            0x5100C2 => {
                ecx = self.m.r32(esp.wrapping_add(0x14));
                edx = self.m.r32(esp.wrapping_add(0x2C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x19;
                edx = edx.wrapping_add(0x19);
                fl_a = edx; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = ((edx as u64) >> (32 - 16)) as u32 & 1;
                edx = edx.wrapping_shl(0x10 & 31);
                fl_a = edx; fl_b = 0;
                eax = edi;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                pc = 0x5100D6;
                continue;
            }
            0x5100D6 => {
                ecx = self.m.r32(esp.wrapping_add(0x24));
                edx = self.m.r32(esp.wrapping_add(0x20));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x20));
                eax = edx.wrapping_mul(4).wrapping_add(0xD0101);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5100F4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547f00(&mut r) { self.gen_bt.push(0x5100F4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50FDC0, 0x5100F4);
                pc = 0x5100F4;
                continue;
            }
            0x5100F4 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(0x7640)); fl_b = 1;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x510173; continue; }
                pc = 0x510100;
                continue;
            }
            0x510100 => {
                eax = self.m.r32(eax.wrapping_add(0x7328));
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x14);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x2C));
                edx = esp.wrapping_add(0x1C);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x2C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x354));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51012D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb070(&mut r) { self.gen_bt.push(0x51012D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50FDC0, 0x51012D);
                edx = self.m.r32(esp.wrapping_add(0x14));
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                fl_a = self.m.r32(ecx.wrapping_add(0x45D8)); fl_b = 0;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x20));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x34));
                ecx = edi;
                if fl_a == fl_b { pc = 0x510151; continue; }
                pc = 0x510149;
                continue;
            }
            0x510149 => {
                let addo = 0x18;
                eax = eax.wrapping_add(0x18);
                fl_a = eax; fl_b = addo;
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                pc = 0x510157;
                continue;
            }
            0x510151 => {
                let addo = 0xC;
                eax = eax.wrapping_add(0xC);
                fl_a = eax; fl_b = addo;
                fl_c = ((eax as u64) >> (32 - 17)) as u32 & 1;
                eax = eax.wrapping_shl(0x11 & 31);
                fl_a = eax; fl_b = 0;
                pc = 0x510157;
                continue;
            }
            0x510157 => {
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                eax = self.m.r32(esp.wrapping_add(0x20));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax.wrapping_mul(4).wrapping_add(0xD0101);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x24));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x510173);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547f00(&mut r) { self.gen_bt.push(0x510173); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50FDC0, 0x510173);
                pc = 0x510173;
                continue;
            }
            0x510173 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(0x7640)); fl_b = 3;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x510247; continue; }
                pc = 0x510183;
                continue;
            }
            0x510183 => {
                fl_a = self.m.r32(eax.wrapping_add(0x45D8)); fl_b = 0;
                if fl_a != fl_b { pc = 0x510247; continue; }
                pc = 0x510190;
                continue;
            }
            0x510190 => {
                eax = self.m.r32(eax.wrapping_add(0x7328));
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x14);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x2C));
                ecx = esp.wrapping_add(0x1C);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esi.wrapping_add(0x35C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x34));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi.wrapping_add(0x312);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5101C3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb070(&mut r) { self.gen_bt.push(0x5101C3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50FDC0, 0x5101C3);
                ecx = self.m.r32(esi.wrapping_add(0xFC));
                edx = self.m.r32(esi.wrapping_add(0x2C));
                ebx = self.m.r32(edx.wrapping_add(0x24));
                self.m.w32(esp.wrapping_add(0x28), (eax));
                eax = ecx;
                eax = eax.wrapping_mul(0xBB8);
                fl_a = (((self.m.r8(eax.wrapping_add(ebx.wrapping_mul(1)).wrapping_sub(0x766)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x510219; continue; }
                pc = 0x5101E5;
                continue;
            }
            0x5101E5 => {
                ecx = ecx.wrapping_mul(0x51C);
                fl_a = self.m.r32(ecx.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x4618)); fl_b = 0;
                if fl_a != fl_b { pc = 0x510219; continue; }
                pc = 0x5101F5;
                continue;
            }
            0x5101F5 => {
                ecx = self.m.r32(esp.wrapping_add(0x14));
                edx = self.m.r32(esp.wrapping_add(0x28));
                eax = self.m.r32(esp.wrapping_add(0x1C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0xFFD80000;
                edi = edi.wrapping_add(0xFFD80000);
                fl_a = edi; fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx.wrapping_mul(4).wrapping_add(0xD0100);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x51023B;
                continue;
            }
            0x510219 => {
                eax = self.m.r32(esp.wrapping_add(0x14));
                ecx = self.m.r32(esp.wrapping_add(0x28));
                edx = self.m.r32(esp.wrapping_add(0x1C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x1C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0xFFE70000;
                edi = edi.wrapping_add(0xFFE70000);
                fl_a = edi; fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax.wrapping_mul(4).wrapping_add(0xD0100);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x51023B;
                continue;
            }
            0x51023B => {
                ecx = self.m.r32(esp.wrapping_add(0x24));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x510247);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547f00(&mut r) { self.gen_bt.push(0x510247); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50FDC0, 0x510247);
                pc = 0x510247;
                continue;
            }
            0x510247 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x128;
                esp = esp.wrapping_add(0x128);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

}
