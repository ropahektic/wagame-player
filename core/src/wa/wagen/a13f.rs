//! Part of wagen.rs (generated: do not edit).

use crate::wa::call::Regs;
use crate::wa::{Gap, Wa};

impl Wa {
    /// WA 0x4fc280 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4fc280(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FC280, 0);
        let mut pc = 0x4FC280u32;
        loop {
            match pc {
            0x4FC280 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                ecx = self.m.r32(eax.wrapping_add(0x240));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = (((self.m.r8(edx.wrapping_add(0xD9B1)) as u32)) & 0xFF); fl_b = ((0xA) & 0xFF);
                if fl_a != fl_b { pc = 0x4FC2A6; continue; }
                pc = 0x4FC295;
                continue;
            }
            0x4FC295 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0x4FC2F0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FC2A4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fc6d0(&mut r) { self.gen_bt.push(0x4FC2A4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FC280, 0x4FC2A4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4FC2A6 => {
                fl_a = self.m.r32(esi.wrapping_add(0xBC)); fl_b = 0;
                if fl_a == fl_b { pc = 0x4FC2D5; continue; }
                pc = 0x4FC2AF;
                continue;
            }
            0x4FC2AF => {
                eax = self.m.r32(eax.wrapping_add(0x22C));
                { let p = (eax as i32 as i64) * (self.m.r32(esi.wrapping_add(0x60)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x4FC2E4; continue; }
                pc = 0x4FC2C3;
                continue;
            }
            0x4FC2C3 => {
                let addo = eax;
                { let v = (self.m.r32(esi.wrapping_add(0x94)).wrapping_add(eax)); self.m.w32(esi.wrapping_add(0x94), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x94)); fl_b = addo;
                self.m.w32(esi.wrapping_add(0xB8), (1));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4FC2D5 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0x4FCB30;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FC2E4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fc6d0(&mut r) { self.gen_bt.push(0x4FC2E4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FC280, 0x4FC2E4);
                pc = 0x4FC2E4;
                continue;
            }
            0x4FC2E4 => {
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

    /// WA 0x4fc340 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4fc340(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FC340, 0);
        let mut pc = 0x4FC340u32;
        loop {
            match pc {
            0x4FC340 => {
                { let v = (self.m.r32(eax.wrapping_add(0x34)) & 0xBFFC4081); self.m.w32(eax.wrapping_add(0x34), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x34)); fl_b = 0;
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(eax.wrapping_add(0x20)); fl_b = 0x12;
                self.m.w32(eax.wrapping_add(0x60), (ecx));
                self.m.w32(eax.wrapping_add(0x5C), (ecx));
                self.m.w32(eax.wrapping_add(0x58), (0x10000));
                self.m.w32(eax.wrapping_add(0x90), (ecx));
                self.m.w32(eax.wrapping_add(0x94), (0x3C0000));
                if fl_a != fl_b { pc = 0x4FC372; continue; }
                pc = 0x4FC36C;
                continue;
            }
            0x4FC36C => {
                self.m.w32(eax.wrapping_add(0xBC), (ecx));
                pc = 0x4FC372;
                continue;
            }
            0x4FC372 => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4fc380 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4fc380(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FC380, 0);
        let mut pc = 0x4FC380u32;
        loop {
            match pc {
            0x4FC340 => {
                { let v = (self.m.r32(eax.wrapping_add(0x34)) & 0xBFFC4081); self.m.w32(eax.wrapping_add(0x34), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x34)); fl_b = 0;
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(eax.wrapping_add(0x20)); fl_b = 0x12;
                self.m.w32(eax.wrapping_add(0x60), (ecx));
                self.m.w32(eax.wrapping_add(0x5C), (ecx));
                self.m.w32(eax.wrapping_add(0x58), (0x10000));
                self.m.w32(eax.wrapping_add(0x90), (ecx));
                self.m.w32(eax.wrapping_add(0x94), (0x3C0000));
                if fl_a != fl_b { pc = 0x4FC372; continue; }
                pc = 0x4FC36C;
                continue;
            }
            0x4FC36C => {
                self.m.w32(eax.wrapping_add(0xBC), (ecx));
                pc = 0x4FC372;
                continue;
            }
            0x4FC372 => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4FC380 => {
                fl_a = esp; fl_b = 0x2C;
                esp = esp.wrapping_sub(0x2C);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                ebx = self.m.r32(esi.wrapping_add(0x34));
                fl_a = (((ebx & 0xFF) & 2) & 0xFF); fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                self.m.w32(esp.wrapping_add(0x28), (ebx));
                if fl_a != 0 { pc = 0x4FC3D7; continue; }
                pc = 0x4FC397;
                continue;
            }
            0x4FC397 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                ebx = ebx & 0xBFFC4081;
                fl_a = ebx; fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(0x20)); fl_b = 0x12;
                self.m.w32(esi.wrapping_add(0x60), (eax));
                self.m.w32(esi.wrapping_add(0x5C), (eax));
                self.m.w32(esi.wrapping_add(0x58), (0x10000));
                self.m.w32(esi.wrapping_add(0x90), (eax));
                self.m.w32(esi.wrapping_add(0x94), (0x3C0000));
                self.m.w32(esi.wrapping_add(0x34), (ebx));
                if fl_a != fl_b { pc = 0x4FC6BC; continue; }
                pc = 0x4FC3C9;
                continue;
            }
            0x4FC3C9 => {
                self.m.w32(esi.wrapping_add(0xBC), (eax));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x2C;
                esp = esp.wrapping_add(0x2C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4FC3D7 => {
                ebp = self.m.r32(esi.wrapping_add(0x20));
                fl_a = ebp; fl_b = 0x12;
                if fl_a != fl_b { pc = 0x4FC403; continue; }
                pc = 0x4FC3DF;
                continue;
            }
            0x4FC3DF => {
                eax = self.m.r32(edi.wrapping_add(0x240));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                edx = self.m.r32(ecx.wrapping_add(0xD9B4));
                self.m.w32(esi.wrapping_add(0x6C), (edx));
                eax = self.m.r32(edi.wrapping_add(0x240));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                edx = self.m.r32(ecx.wrapping_add(0xD9B4));
                self.m.w32(esi.wrapping_add(0x70), (edx));
                pc = 0x4FC403;
                continue;
            }
            0x4FC403 => {
                eax = self.m.r32(esi.wrapping_add(0x6C));
                ecx = self.m.r32(esi.wrapping_add(0x70));
                fl_a = eax; fl_b = ecx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4FC412; continue; }
                pc = 0x4FC40D;
                continue;
            }
            0x4FC40D => {
                self.m.w32(esi.wrapping_add(0x70), (eax));
                pc = 0x4FC415;
                continue;
            }
            0x4FC412 => {
                self.m.w32(esi.wrapping_add(0x6C), (ecx));
                pc = 0x4FC415;
                continue;
            }
            0x4FC415 => {
                eax = esp.wrapping_add(0x14);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x34);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x24);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FC42B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ffaf0(&mut r) { self.gen_bt.push(0x4FC42B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FC380, 0x4FC42B);
                fl_a = eax; fl_b = 1;
                if fl_a != fl_b { pc = 0x4FC456; continue; }
                pc = 0x4FC430;
                continue;
            }
            0x4FC430 => {
                fl_a = ebp; fl_b = 0x15;
                if fl_a == fl_b { pc = 0x4FC449; continue; }
                pc = 0x4FC435;
                continue;
            }
            0x4FC435 => {
                fl_a = ebp; fl_b = 0x1E;
                if fl_a == fl_b { pc = 0x4FC449; continue; }
                pc = 0x4FC43A;
                continue;
            }
            0x4FC43A => {
                fl_a = ebp; fl_b = 8;
                if fl_a == fl_b { pc = 0x4FC449; continue; }
                pc = 0x4FC43F;
                continue;
            }
            0x4FC43F => {
                fl_a = ebp; fl_b = 0xF;
                if fl_a == fl_b { pc = 0x4FC449; continue; }
                pc = 0x4FC444;
                continue;
            }
            0x4FC444 => {
                fl_a = ebp; fl_b = 0x12;
                if fl_a != fl_b { pc = 0x4FC456; continue; }
                pc = 0x4FC449;
                continue;
            }
            0x4FC449 => {
                eax = 0xFF7C;
                fl_a = self.m.r32(esi.wrapping_add(0x58)); fl_b = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4FC456; continue; }
                pc = 0x4FC453;
                continue;
            }
            0x4FC453 => {
                self.m.w32(esi.wrapping_add(0x58), (eax));
                pc = 0x4FC456;
                continue;
            }
            0x4FC456 => {
                ecx = self.m.r32(edi.wrapping_add(0x240));
                eax = self.m.r32(ecx.wrapping_add(0x77C0));
                ebp = self.m.r32(ecx.wrapping_add(0x77C4));
                ecx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xD9C8)); fl_b = 0;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4FC538; continue; }
                pc = 0x4FC478;
                continue;
            }
            0x4FC478 => {
                edx = self.m.r32(edi.wrapping_add(0x240));
                { let v = (f32::from_bits(self.m.r32(esp.wrapping_add(0x14))) as f64); self.fpu.push(v); }
                edx = self.m.r32(edx.wrapping_add(0x24));
                { let v = (self.fpu[self.fpu.len() - 1 - 0]).to_bits(); let a = esp.wrapping_add(0x30); self.m.w32(a, v as u32); self.m.w32(a.wrapping_add(4), (v >> 32) as u32); }
                self.fpu.pop();
                edx = (edx & !0xFF) | (((self.m.r8(edx.wrapping_add(0xD9B1)) as u32)) & 0xFF);
                ecx = 0;
                fl_a = 0; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w8(esp.wrapping_add(0x23), ((edx & 0xFF)) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FC4A0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db610(&mut r) { self.gen_bt.push(0x4FC4A0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FC380, 0x4FC4A0);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edx;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x2C), (eax));
                self.m.w32(esp.wrapping_add(0x30), (ecx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FC4B3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db610(&mut r) { self.gen_bt.push(0x4FC4B3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FC380, 0x4FC4B3);
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                ebx = (ebx & !0xFF) | (((self.m.r8(esp.wrapping_add(0x13)) as u32)) & 0xFF);
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                eax = self.m.r32(esp.wrapping_add(0x20));
                eax = eax.wrapping_add(edx).wrapping_add((fl_a < fl_b) as u32);
                self.m.w32(esp.wrapping_add(0x24), (eax));
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = ((0xA) & 0xFF);
                eax = (eax & !0xFF) | ((((fl_a as u8 as i8) >= (fl_b as u8 as i8)) as u32) & 0xFF);
                self.m.w32(esp.wrapping_add(0x20), (ecx));
                { let v = ({ let a = esp.wrapping_add(0x20); ((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) as i64 as f64 }); self.fpu.push(v); }
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x20), (eax));
                { let v = (self.m.r32(esp.wrapping_add(0x20)) as i32 as f64); self.fpu.push(v); }
                { let v = self.fpu[self.fpu.len() - 1 - 1] / self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 1] = v; }
                self.fpu.pop();
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FC4E9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_606210(&mut r) { self.gen_bt.push(0x4FC4E9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FC380, 0x4FC4E9);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FC4EE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db596(&mut r) { self.gen_bt.push(0x4FC4EE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FC380, 0x4FC4EE);
                ecx = eax;
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = ((0xA) & 0xFF);
                eax = (eax & !0xFF) | ((((fl_a as u8 as i8) < (fl_b as u8 as i8)) as u32) & 0xFF);
                ebp = edx;
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FC507);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db650(&mut r) { self.gen_bt.push(0x4FC507); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FC380, 0x4FC507);
                let addo = 0x3E80000;
                eax = eax.wrapping_add(0x3E80000);
                fl_a = eax; fl_b = addo;
                edx = edx.wrapping_add(0).wrapping_add((fl_a < fl_b) as u32);
                self.m.w32(esp.wrapping_add(0x20), (eax));
                self.m.w32(esp.wrapping_add(0x24), (edx));
                { let v = ({ let a = esp.wrapping_add(0x20); ((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) as i64 as f64 }); self.fpu.push(v); }
                { let a = self.fpu[self.fpu.len() - 1 - 0]; let b = ({ let a = esp.wrapping_add(0x30); f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); self.fpu_sw = if a > b { 0 } else if a < b { 0x100 } else if a == b { 0x4000 } else { 0x4500 }; }
                self.fpu.pop();
                eax = (eax & !0xFFFF) | ((self.fpu_sw) & 0xFFFF);
                fl_a = ((((eax >> 8) & 0xFF) & 0x41) & 0xFF); fl_b = 0;
                if ((fl_a as u8).count_ones() % 2 == 0) == true { pc = 0x4FC534; continue; }
                pc = 0x4FC526;
                continue;
            }
            0x4FC526 => {
                eax = esi;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x2C;
                esp = esp.wrapping_add(0x2C);
                fl_a = esp; fl_b = addo;
                pc = 0x4FC340;
                continue;
            }
            0x4FC534 => {
                ebx = self.m.r32(esp.wrapping_add(0x28));
                pc = 0x4FC538;
                continue;
            }
            0x4FC538 => {
                { let v = (f32::from_bits(self.m.r32(esp.wrapping_add(0x14))) as f64); self.fpu.push(v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FC541);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db596(&mut r) { self.gen_bt.push(0x4FC541); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FC380, 0x4FC541);
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) > 0 { pc = 0x4FC55C; continue; }
                pc = 0x4FC545;
                continue;
            }
            0x4FC545 => {
                if (fl_a as i32) < 0 { pc = 0x4FC54E; continue; }
                pc = 0x4FC547;
                continue;
            }
            0x4FC547 => {
                fl_a = eax; fl_b = 0xF0000;
                if fl_a >= fl_b { pc = 0x4FC55C; continue; }
                pc = 0x4FC54E;
                continue;
            }
            0x4FC54E => {
                eax = esi;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x2C;
                esp = esp.wrapping_add(0x2C);
                fl_a = esp; fl_b = addo;
                pc = 0x4FC340;
                continue;
            }
            0x4FC55C => {
                ebp = self.m.r32(esp.wrapping_add(0x2C));
                edx = self.m.r32(esi.wrapping_add(0xDC));
                ecx = self.m.r32(esi.wrapping_add(0x84));
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ebp & ebp; fl_b = 0;
                eax = (eax & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                eax = eax & 0xFFFE0000;
                fl_a = eax; fl_b = 0;
                let addo = 0x10000;
                eax = eax.wrapping_add(0x10000);
                fl_a = eax; fl_b = addo;
                let addo = self.m.r32(esi.wrapping_add(0x88));
                eax = eax.wrapping_add(self.m.r32(esi.wrapping_add(0x88)));
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FC591);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb9d0(&mut r) { self.gen_bt.push(0x4FC591); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FC380, 0x4FC591);
                edx = self.m.r32(esi.wrapping_add(0x34));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esp.wrapping_add(0x18)); fl_b = ecx;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esi.wrapping_add(0xDC));
                ecx = (ecx & !0xFF) | ((((fl_a as i32) > (fl_b as i32)) as u32) & 0xFF);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = eax;
                eax = self.m.r32(esi.wrapping_add(0x88));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = ecx; fl_b = 1;
                ecx = ecx.wrapping_sub(1);
                ecx = ecx & 0xFFFE0000;
                fl_a = ecx; fl_b = 0;
                let addo = 0x10000;
                ecx = ecx.wrapping_add(0x10000);
                fl_a = ecx; fl_b = addo;
                let addo = self.m.r32(esi.wrapping_add(0x84));
                ecx = ecx.wrapping_add(self.m.r32(esi.wrapping_add(0x84)));
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FC5CB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb9d0(&mut r) { self.gen_bt.push(0x4FC5CB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FC380, 0x4FC5CB);
                fl_a = ebx & ebx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (eax));
                if fl_a != 0 { pc = 0x4FC5D9; continue; }
                pc = 0x4FC5D3;
                continue;
            }
            0x4FC5D3 => {
                let addo = ebp;
                { let v = (self.m.r32(esi.wrapping_add(0x94)).wrapping_add(ebp)); self.m.w32(esi.wrapping_add(0x94), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x94)); fl_b = addo;
                pc = 0x4FC5D9;
                continue;
            }
            0x4FC5D9 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x4FC5E7; continue; }
                pc = 0x4FC5DD;
                continue;
            }
            0x4FC5DD => {
                eax = self.m.r32(esp.wrapping_add(0x18));
                let addo = eax;
                { let v = (self.m.r32(esi.wrapping_add(0x90)).wrapping_add(eax)); self.m.w32(esi.wrapping_add(0x90), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x90)); fl_b = addo;
                pc = 0x4FC5E7;
                continue;
            }
            0x4FC5E7 => {
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x4FC628; continue; }
                pc = 0x4FC5EB;
                continue;
            }
            0x4FC5EB => {
                fl_a = self.m.r32(esi.wrapping_add(0x94)); fl_b = 0;
                if fl_a != fl_b { pc = 0x4FC628; continue; }
                pc = 0x4FC5F4;
                continue;
            }
            0x4FC5F4 => {
                eax = self.m.r32(esi.wrapping_add(0x90));
                { let p = (eax as i32 as i64) * (self.m.r32(esi.wrapping_add(0x74)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FC60B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db650(&mut r) { self.gen_bt.push(0x4FC60B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FC380, 0x4FC60B);
                self.m.w32(esi.wrapping_add(0x90), (eax));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = eax; fl_b = self.m.r32(edi.wrapping_add(0x234));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4FC628; continue; }
                pc = 0x4FC61E;
                continue;
            }
            0x4FC61E => {
                self.m.w32(esi.wrapping_add(0x90), (0));
                pc = 0x4FC628;
                continue;
            }
            0x4FC628 => {
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = 0;
                if fl_a == fl_b { pc = 0x4FC66C; continue; }
                pc = 0x4FC62F;
                continue;
            }
            0x4FC62F => {
                fl_a = self.m.r32(esi.wrapping_add(0x90)); fl_b = 0;
                if fl_a != fl_b { pc = 0x4FC66C; continue; }
                pc = 0x4FC638;
                continue;
            }
            0x4FC638 => {
                eax = self.m.r32(esi.wrapping_add(0x94));
                { let p = (eax as i32 as i64) * (self.m.r32(esi.wrapping_add(0x74)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FC64F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db650(&mut r) { self.gen_bt.push(0x4FC64F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FC380, 0x4FC64F);
                self.m.w32(esi.wrapping_add(0x94), (eax));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = eax; fl_b = self.m.r32(edi.wrapping_add(0x234));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4FC66C; continue; }
                pc = 0x4FC662;
                continue;
            }
            0x4FC662 => {
                self.m.w32(esi.wrapping_add(0x94), (0));
                pc = 0x4FC66C;
                continue;
            }
            0x4FC66C => {
                edi = self.m.r32(esi.wrapping_add(0x58));
                eax = self.m.r32(esi.wrapping_add(0x90));
                { let p = (eax as i32 as i64) * (edi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FC685);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db650(&mut r) { self.gen_bt.push(0x4FC685); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FC380, 0x4FC685);
                self.m.w32(esi.wrapping_add(0x90), (eax));
                eax = self.m.r32(esi.wrapping_add(0x94));
                { let p = (eax as i32 as i64) * (edi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FC6A1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db650(&mut r) { self.gen_bt.push(0x4FC6A1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FC380, 0x4FC6A1);
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = 0;
                self.m.w32(esi.wrapping_add(0x94), (eax));
                if fl_a != fl_b { pc = 0x4FC6BC; continue; }
                pc = 0x4FC6AE;
                continue;
            }
            0x4FC6AE => {
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a != 0 { pc = 0x4FC6BC; continue; }
                pc = 0x4FC6B2;
                continue;
            }
            0x4FC6B2 => {
                self.m.w32(esi.wrapping_add(0xB8), (1));
                pc = 0x4FC6BC;
                continue;
            }
            0x4FC6BC => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x2C;
                esp = esp.wrapping_add(0x2C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4fc6d0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4fc6d0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FC6D0, 0);
        let mut pc = 0x4FC6D0u32;
        loop {
            match pc {
            0x4FC6D0 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                fl_a = esp; fl_b = 0x20;
                esp = esp.wrapping_sub(0x20);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(ebp.wrapping_add(8));
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FC6E5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ff9f0(&mut r) { self.gen_bt.push(0x4FC6E5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FC6D0, 0x4FC6E5);
                eax = self.m.r32(edi.wrapping_add(0x240));
                eax = self.m.r32(eax.wrapping_add(0x24));
                fl_a = (((self.m.r8(eax.wrapping_add(0xD9C5)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x4FCB12; continue; }
                pc = 0x4FC6FB;
                continue;
            }
            0x4FC6FB => {
                eax = (eax & !0xFF) | (((self.m.r8(eax.wrapping_add(0xD9B1)) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((9) & 0xFF);
                self.m.w8(esp.wrapping_add(0xB), ((eax & 0xFF)) as u8);
                if fl_a == fl_b { pc = 0x4FCB12; continue; }
                pc = 0x4FC70D;
                continue;
            }
            0x4FC70D => {
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(ecx.wrapping_add(0x24));
                ebx = (ebx & !0xFF) | (((self.m.r8(eax.wrapping_add(0xD9C5)) as u32)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = ((2) & 0xFF);
                self.m.w32(esp.wrapping_add(0x18), (eax));
                if fl_a < fl_b { pc = 0x4FC8B7; continue; }
                pc = 0x4FC726;
                continue;
            }
            0x4FC726 => {
                eax = self.m.r32(ecx.wrapping_add(0x77C0));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edi = eax;
                eax = self.m.r32(esi.wrapping_add(0x84));
                ebx = edx;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = edi; fl_b = eax;
                edi = edi.wrapping_sub(eax);
                eax = self.m.r32(ecx.wrapping_add(0x77C4));
                { let c = (fl_a < fl_b) as u32; let a = ebx; let b = edx; fl_a = a; fl_b = b; fl_c = c; }
                ebx = fl_a.wrapping_sub(fl_b).wrapping_sub(fl_c);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ecx = eax;
                eax = self.m.r32(esi.wrapping_add(0x88));
                self.m.w32(esp.wrapping_add(0x14), (edx));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                eax = self.m.r32(esp.wrapping_add(0x14));
                { let c = (fl_a < fl_b) as u32; let a = eax; let b = edx; fl_a = a; fl_b = b; fl_c = c; }
                eax = fl_a.wrapping_sub(fl_b).wrapping_sub(fl_c);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x30), (ecx));
                self.m.w32(esp.wrapping_add(0x34), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FC779);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db610(&mut r) { self.gen_bt.push(0x4FC779); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FC6D0, 0x4FC779);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edx;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                self.m.w32(esp.wrapping_add(0x20), (ecx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FC78C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db610(&mut r) { self.gen_bt.push(0x4FC78C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FC6D0, 0x4FC78C);
                ecx = self.m.r32(esp.wrapping_add(0xC));
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                eax = self.m.r32(esp.wrapping_add(0x10));
                eax = eax.wrapping_add(edx).wrapping_add((fl_a < fl_b) as u32);
                self.m.w32(esp.wrapping_add(0x10), (ecx));
                self.m.w32(esp.wrapping_add(0x14), (eax));
                { let v = ({ let a = esp.wrapping_add(0x10); ((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) as i64 as f64 }); self.fpu.push(v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FC7A9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_606210(&mut r) { self.gen_bt.push(0x4FC7A9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FC6D0, 0x4FC7A9);
                ecx = self.m.r32(esp.wrapping_add(0x18));
                fl_a = (((self.m.r8(ecx.wrapping_add(0xD9B1)) as u32)) & 0xFF); fl_b = ((0xA) & 0xFF);
                if fl_a == fl_b { pc = 0x4FC7BE; continue; }
                pc = 0x4FC7B6;
                continue;
            }
            0x4FC7B6 => {
                { let v = ((self.fpu[self.fpu.len() - 1 - 0]) as f32).to_bits(); self.m.w32(esp.wrapping_add(0x18), v); }
                self.fpu.pop();
                { let v = (f32::from_bits(self.m.r32(esp.wrapping_add(0x18))) as f64); self.fpu.push(v); }
                pc = 0x4FC7BE;
                continue;
            }
            0x4FC7BE => {
                self.fpu.push(0.0);
                { let a = self.fpu[self.fpu.len() - 1 - 0]; let b = self.fpu[self.fpu.len() - 1 - 1]; self.fpu_sw = if a > b { 0 } else if a < b { 0x100 } else if a == b { 0x4000 } else { 0x4500 }; }
                self.fpu.pop();
                eax = (eax & !0xFFFF) | ((self.fpu_sw) & 0xFFFF);
                fl_a = ((((eax >> 8) & 0xFF) & 0x44) & 0xFF); fl_b = 0;
                if ((fl_a as u8).count_ones() % 2 == 0) == true { pc = 0x4FC7E5; continue; }
                pc = 0x4FC7C9;
                continue;
            }
            0x4FC7C9 => {
                edi = self.m.r32(ebp.wrapping_add(8));
                { let v = self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 0] = v; }
                self.fpu.pop();
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((self.m.r8(ecx.wrapping_add(0xD9C6)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                ecx = self.m.r32(esp.wrapping_add(0x18));
                ebx = (ebx & !0xFF) | (((fl_a != fl_b) as u32) & 0xFF);
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                pc = 0x4FC8FA;
                continue;
            }
            0x4FC7E5 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                edi = self.m.r32(eax.wrapping_add(0x24));
                ebx = (ebx & !0xFF) | (((self.m.r8(edi.wrapping_add(0xD9B0)) as u32)) & 0xFF);
                fl_a = (((self.m.r8(edi.wrapping_add(0xD9C5)) as u32)) & 0xFF); fl_b = ((3) & 0xFF);
                edi = self.m.r32(ecx.wrapping_add(0xD9C8));
                if fl_a != fl_b { pc = 0x4FC836; continue; }
                pc = 0x4FC800;
                continue;
            }
            0x4FC800 => {
                eax = self.m.r32(eax.wrapping_add(0x528));
                eax = self.m.r32(eax.wrapping_add(0x22C));
                { let p = (eax as i32 as i64) * (edi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                fl_a = (((ebx & 0xFF) & (ebx & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w32(esp.wrapping_add(0x18), (eax));
                self.m.w32(esp.wrapping_add(0x1C), (edx));
                { let v = ({ let a = esp.wrapping_add(0x18); ((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) as i64 as f64 }); self.fpu.push(v); }
                { let v = self.fpu[self.fpu.len() - 1 - 1] / self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 1] = v; }
                if fl_a == 0 { pc = 0x4FC82F; continue; }
                pc = 0x4FC820;
                continue;
            }
            0x4FC820 => {
                { let v = ((self.fpu[self.fpu.len() - 1 - 0]) as f32).to_bits(); self.m.w32(esp.wrapping_add(0x18), v); }
                self.fpu.pop();
                { let v = (f32::from_bits(self.m.r32(esp.wrapping_add(0x18))) as f64); self.fpu.push(v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FC82D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db596(&mut r) { self.gen_bt.push(0x4FC82D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FC6D0, 0x4FC82D);
                pc = 0x4FC852;
                continue;
            }
            0x4FC82F => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FC834);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db596(&mut r) { self.gen_bt.push(0x4FC834); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FC6D0, 0x4FC834);
                pc = 0x4FC852;
                continue;
            }
            0x4FC836 => {
                ecx = self.m.r32(eax.wrapping_add(0x528));
                eax = self.m.r32(ecx.wrapping_add(0x22C));
                { let p = (eax as i32 as i64) * (edi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FC852);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db650(&mut r) { self.gen_bt.push(0x4FC852); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FC6D0, 0x4FC852);
                pc = 0x4FC852;
                continue;
            }
            0x4FC852 => {
                ecx = self.m.r32(esp.wrapping_add(0x24));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x24));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FC863);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db610(&mut r) { self.gen_bt.push(0x4FC863); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FC6D0, 0x4FC863);
                fl_a = (((ebx & 0xFF) & (ebx & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w32(esp.wrapping_add(0x20), (eax));
                self.m.w32(esp.wrapping_add(0x24), (edx));
                { let v = ({ let a = esp.wrapping_add(0x20); ((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) as i64 as f64 }); self.fpu.push(v); }
                { let v = self.fpu[self.fpu.len() - 1 - 0] / self.fpu[self.fpu.len() - 1 - 1]; let n = self.fpu.len(); self.fpu[n - 1 - 1] = v; }
                self.fpu.pop();
                if fl_a == 0 { pc = 0x4FC884; continue; }
                pc = 0x4FC875;
                continue;
            }
            0x4FC875 => {
                { let v = ((self.fpu[self.fpu.len() - 1 - 0]) as f32).to_bits(); self.m.w32(esp.wrapping_add(0x18), v); }
                self.fpu.pop();
                { let v = (f32::from_bits(self.m.r32(esp.wrapping_add(0x18))) as f64); self.fpu.push(v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FC882);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db596(&mut r) { self.gen_bt.push(0x4FC882); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FC6D0, 0x4FC882);
                pc = 0x4FC889;
                continue;
            }
            0x4FC884 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FC889);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db596(&mut r) { self.gen_bt.push(0x4FC889); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FC6D0, 0x4FC889);
                pc = 0x4FC889;
                continue;
            }
            0x4FC889 => {
                ecx = eax;
                eax = self.m.r32(esi.wrapping_add(0x60));
                ebx = edx;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FC89A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db610(&mut r) { self.gen_bt.push(0x4FC89A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FC6D0, 0x4FC89A);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FC8A8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db650(&mut r) { self.gen_bt.push(0x4FC8A8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FC6D0, 0x4FC8A8);
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edi & edi; fl_b = 0;
                edi = self.m.r32(ebp.wrapping_add(8));
                ebx = (ebx & !0xFF) | ((((fl_a as i32) <= 0) as u32) & 0xFF);
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                pc = 0x4FC8F8;
                continue;
            }
            0x4FC8B7 => {
                edx = self.m.r32(eax.wrapping_add(0xD9C8));
                eax = edx;
                fl_c = (eax >> (31 - 1)) & 1;
                eax = (eax >> (0x1F & 31));
                fl_a = eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x18), (edx));
                edx = edx.wrapping_add(eax.wrapping_mul(2));
                edx = eax.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(2);
                fl_c = (((edx as i32) >> (2 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (2 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = self.m.r32(esp.wrapping_add(0x18));
                edx = eax.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                eax = self.m.r32(ecx.wrapping_add(0x528));
                eax = self.m.r32(eax.wrapping_add(0x22C));
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FC8EF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_575ad0(&mut r) { self.gen_bt.push(0x4FC8EF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FC6D0, 0x4FC8EF);
                fl_a = 0; fl_b = (((ebx & 0xFF)) & 0xFF);
                ebx = (ebx & !0xFF) | ((0u32.wrapping_sub((ebx & 0xFF))) & 0xFF);
                ebx = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                fl_a = 0; fl_b = ebx;
                ebx = 0u32.wrapping_sub(ebx);
                fl_a = ebx; fl_b = 1;
                ebx = ebx.wrapping_sub(1);
                pc = 0x4FC8F8;
                continue;
            }
            0x4FC8F8 => {
                ecx = eax;
                pc = 0x4FC8FA;
                continue;
            }
            0x4FC8FA => {
                fl_a = ebx; fl_b = 1;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4FC910; continue; }
                pc = 0x4FC8FF;
                continue;
            }
            0x4FC8FF => {
                eax = esi;
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FC908);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fc380(&mut r) { self.gen_bt.push(0x4FC908); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FC6D0, 0x4FC908);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4FC910 => {
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) > 0 { pc = 0x4FCAEE; continue; }
                pc = 0x4FC918;
                continue;
            }
            0x4FC918 => {
                fl_a = (((self.m.r8(esi.wrapping_add(0x34)) as u32) & 2) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x4FC92D; continue; }
                pc = 0x4FC91E;
                continue;
            }
            0x4FC91E => {
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FC925);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fc340(&mut r) { self.gen_bt.push(0x4FC925); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FC6D0, 0x4FC925);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4FC92D => {
                eax = self.m.r32(edi.wrapping_add(0x240));
                eax = self.m.r32(eax.wrapping_add(0x77C4));
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0x3E8;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x4FC948; continue; }
                pc = 0x4FC942;
                continue;
            }
            0x4FC942 => {
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                ebx = eax;
                pc = 0x4FC94D;
                continue;
            }
            0x4FC948 => {
                ebx = 0xFFFFFC18;
                pc = 0x4FC94D;
                continue;
            }
            0x4FC94D => {
                eax = self.m.r32(esi.wrapping_add(0x88));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 0xFFFF;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x4FC91E; continue; }
                pc = 0x4FC963;
                continue;
            }
            0x4FC963 => {
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x4FCAEE; continue; }
                pc = 0x4FC96B;
                continue;
            }
            0x4FC96B => {
                eax = (eax & !0xFF) | (((self.m.r8(esp.wrapping_add(0xB)) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((0xA) & 0xFF);
                if (fl_a as u8 as i8) >= (fl_b as u8 as i8) { pc = 0x4FC9E4; continue; }
                pc = 0x4FC973;
                continue;
            }
            0x4FC973 => {
                ebx = self.m.r32(esi.wrapping_add(0x58));
                eax = self.m.r32(esi.wrapping_add(0x90));
                { let p = (eax as i32 as i64) * (ebx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FC98B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db650(&mut r) { self.gen_bt.push(0x4FC98B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FC6D0, 0x4FC98B);
                self.m.w32(esp.wrapping_add(0x18), (eax));
                self.m.w32(esi.wrapping_add(0x90), (eax));
                eax = self.m.r32(esi.wrapping_add(0x94));
                { let p = (eax as i32 as i64) * (ebx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                ebx = 0;
                fl_a = 0; fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FC9AC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db650(&mut r) { self.gen_bt.push(0x4FC9AC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FC6D0, 0x4FC9AC);
                self.m.w32(esi.wrapping_add(0x94), (eax));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ecx = eax;
                eax = self.m.r32(esp.wrapping_add(0x18));
                ecx = ecx ^ edx;
                fl_a = ecx; fl_b = 0;
                fl_a = ecx; fl_b = edx;
                ecx = ecx.wrapping_sub(edx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = self.m.r32(edi.wrapping_add(0x23C));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4FCAC6; continue; }
                pc = 0x4FC9D0;
                continue;
            }
            0x4FC9D0 => {
                self.m.w32(esi.wrapping_add(0x90), (ebx));
                self.m.w32(esi.wrapping_add(0x94), (ebx));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4FC9E4 => {
                if fl_a != fl_b { pc = 0x4FCA3B; continue; }
                pc = 0x4FC9E6;
                continue;
            }
            0x4FC9E6 => {
                edx = self.m.r32(esi.wrapping_add(0x58));
                eax = self.m.r32(esi.wrapping_add(0x94));
                ecx = self.m.r32(esi.wrapping_add(0x90));
                eax = eax.wrapping_mul(edx);
                ecx = ecx.wrapping_mul(edx);
                fl_c = (eax >> (16 - 1)) & 1;
                eax = (eax >> (0x10 & 31));
                fl_a = eax; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x94), (eax));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ebx = eax;
                ebx = ebx ^ edx;
                fl_a = ebx; fl_b = 0;
                fl_c = (ecx >> (16 - 1)) & 1;
                ecx = (ecx >> (0x10 & 31));
                fl_a = ecx; fl_b = 0;
                fl_a = ebx; fl_b = edx;
                ebx = ebx.wrapping_sub(edx);
                eax = ecx;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                let addo = eax;
                ebx = ebx.wrapping_add(eax);
                fl_a = ebx; fl_b = addo;
                self.m.w32(esi.wrapping_add(0x90), (ecx));
                fl_a = ebx; fl_b = self.m.r32(edi.wrapping_add(0x23C));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4FCAD8; continue; }
                pc = 0x4FCA29;
                continue;
            }
            0x4FCA29 => {
                self.m.w32(esi.wrapping_add(0xB8), (1));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4FCA3B => {
                ecx = self.m.r32(esi.wrapping_add(0x58));
                eax = self.m.r32(esi.wrapping_add(0x90));
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                ebx = eax;
                eax = self.m.r32(esi.wrapping_add(0x94));
                self.m.w32(esp.wrapping_add(0x14), (edx));
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                ecx = (ecx & !0xFF) | ((0x10) & 0xFF);
                self.m.w32(esp.wrapping_add(0x10), (ebx));
                self.m.w32(esp.wrapping_add(0x20), (eax));
                self.m.w32(esp.wrapping_add(0x24), (edx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FCA67);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_606730(&mut r) { self.gen_bt.push(0x4FCA67); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FC6D0, 0x4FCA67);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = self.m.r32(esp.wrapping_add(0x14));
                self.m.w32(esp.wrapping_add(0x18), (eax));
                eax = ebx;
                ecx = (ecx & !0xFF) | ((0x10) & 0xFF);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FCA7D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_606730(&mut r) { self.gen_bt.push(0x4FCA7D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FC6D0, 0x4FCA7D);
                ecx = self.m.r32(esp.wrapping_add(0x18));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = self.m.r32(edi.wrapping_add(0x23C));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4FCAD8; continue; }
                pc = 0x4FCA90;
                continue;
            }
            0x4FCA90 => {
                edx = self.m.r32(esp.wrapping_add(0x14));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FCAA4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db650(&mut r) { self.gen_bt.push(0x4FCAA4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FC6D0, 0x4FCAA4);
                ecx = self.m.r32(esp.wrapping_add(0x24));
                edx = self.m.r32(esp.wrapping_add(0x20));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x90), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FCAC0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db650(&mut r) { self.gen_bt.push(0x4FCAC0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FC6D0, 0x4FCAC0);
                self.m.w32(esi.wrapping_add(0x94), (eax));
                pc = 0x4FCAC6;
                continue;
            }
            0x4FCAC6 => {
                self.m.w32(esi.wrapping_add(0xB8), (1));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4FCAD8 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x90), (eax));
                self.m.w32(esi.wrapping_add(0x94), (eax));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4FCAEE => {
                ebx = self.m.r32(edi.wrapping_add(0x22C));
                eax = self.m.r32(ebp.wrapping_add(0x10));
                self.m.w32(edi.wrapping_add(0x22C), (ecx));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax.wrapping_add(edi.wrapping_mul(1));
                let tgt = self.m.r32(ebp.wrapping_add(0xC));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FCB04);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4FCB04); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FC6D0, 0x4FCB04);
                self.m.w32(edi.wrapping_add(0x22C), (ebx));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4FCB12 => {
                ecx = self.m.r32(ebp.wrapping_add(0x10));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = edi;
                ecx = ecx.wrapping_add(edi);
                fl_a = ecx; fl_b = addo;
                let tgt = self.m.r32(ebp.wrapping_add(0xC));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FCB1B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4FCB1B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FC6D0, 0x4FCB1B);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4fcb30 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4fcb30(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FCB30, 0);
        let mut pc = 0x4FCB30u32;
        loop {
            match pc {
            0x4FCB30 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ebp.wrapping_add(8));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                eax = self.m.r32(edi.wrapping_add(0x22C));
                { let p = (eax as i32 as i64) * (self.m.r32(esi.wrapping_add(0x60)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                ebx = eax;
                ebx = (ebx >> 16) | (edx.wrapping_shl(16));
                fl_a = ebx; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x4FCC3A; continue; }
                pc = 0x4FCB59;
                continue;
            }
            0x4FCB59 => {
                fl_a = self.m.r32(esi.wrapping_add(0x90)); fl_b = 0;
                if fl_a != fl_b { pc = 0x4FCBB1; continue; }
                pc = 0x4FCB62;
                continue;
            }
            0x4FCB62 => {
                fl_a = self.m.r32(esi.wrapping_add(0x94)); fl_b = 0;
                if fl_a != fl_b { pc = 0x4FCBB1; continue; }
                pc = 0x4FCB6B;
                continue;
            }
            0x4FCB6B => {
                fl_a = self.m.r32(esi.wrapping_add(0xAC)); fl_b = 0;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4FCBB1; continue; }
                pc = 0x4FCB74;
                continue;
            }
            0x4FCB74 => {
                fl_a = ebx & ebx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x4FCB8D; continue; }
                pc = 0x4FCB78;
                continue;
            }
            0x4FCB78 => {
                eax = self.m.r32(esi.wrapping_add(0x88));
                ecx = self.m.r32(esi.wrapping_add(0x84));
                let addo = 0x10000;
                eax = eax.wrapping_add(0x10000);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x4FCBA1;
                continue;
            }
            0x4FCB8D => {
                edx = self.m.r32(esi.wrapping_add(0x88));
                eax = self.m.r32(esi.wrapping_add(0x84));
                fl_a = edx; fl_b = 0x10000;
                edx = edx.wrapping_sub(0x10000);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x4FCBA1;
                continue;
            }
            0x4FCBA1 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FCBA9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb9a0(&mut r) { self.gen_bt.push(0x4FCBA9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FCB30, 0x4FCBA9);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x4FCC3A; continue; }
                pc = 0x4FCBB1;
                continue;
            }
            0x4FCBB1 => {
                let addo = ebx;
                { let v = (self.m.r32(esi.wrapping_add(0x94)).wrapping_add(ebx)); self.m.w32(esi.wrapping_add(0x94), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x94)); fl_b = addo;
                eax = self.m.r32(edi.wrapping_add(0x230));
                { let p = (eax as i32 as i64) * (self.m.r32(esi.wrapping_add(0x5C)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                ecx = self.m.r32(esi.wrapping_add(0x88));
                ebx = eax;
                eax = self.m.r32(esi.wrapping_add(0x84));
                ebx = (ebx >> 16) | (edx.wrapping_shl(16));
                fl_a = ebx; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                fl_a = ebx & ebx; fl_b = 0;
                edx = self.m.r32(esi.wrapping_add(0x34));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esi.wrapping_add(0xDC));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if (fl_a as i32) <= 0 { pc = 0x4FCBEC; continue; }
                pc = 0x4FCBE5;
                continue;
            }
            0x4FCBE5 => {
                let addo = 0x10000;
                eax = eax.wrapping_add(0x10000);
                fl_a = eax; fl_b = addo;
                pc = 0x4FCBF1;
                continue;
            }
            0x4FCBEC => {
                fl_a = eax; fl_b = 0x10000;
                eax = eax.wrapping_sub(0x10000);
                pc = 0x4FCBF1;
                continue;
            }
            0x4FCBF1 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FCBF9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb9d0(&mut r) { self.gen_bt.push(0x4FCBF9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FCB30, 0x4FCBF9);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x4FCC03; continue; }
                pc = 0x4FCBFD;
                continue;
            }
            0x4FCBFD => {
                let addo = ebx;
                { let v = (self.m.r32(esi.wrapping_add(0x90)).wrapping_add(ebx)); self.m.w32(esi.wrapping_add(0x90), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x90)); fl_b = addo;
                pc = 0x4FCC03;
                continue;
            }
            0x4FCC03 => {
                ecx = self.m.r32(esi.wrapping_add(0x58));
                eax = self.m.r32(esi.wrapping_add(0x90));
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x90), (eax));
                eax = self.m.r32(esi.wrapping_add(0x94));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x94), (eax));
                self.m.w32(esi.wrapping_add(0xB8), (1));
                pc = 0x4FCC3A;
                continue;
            }
            0x4FCC3A => {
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
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4fcc50 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4fcc50(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FCC50, 0);
        let mut pc = 0x4FCC50u32;
        loop {
            match pc {
            0x4FCC50 => {
                eax = self.m.r32(esi.wrapping_add(0x240));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(8));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(eax.wrapping_add(0x24));
                let addo = 0xD924;
                edi = edi.wrapping_add(0xD924);
                fl_a = edi; fl_b = addo;
                fl_a = self.m.r32(ebx.wrapping_add(0xB0)); fl_b = 0;
                if fl_a != fl_b { pc = 0x4FCD55; continue; }
                pc = 0x4FCC72;
                continue;
            }
            0x4FCC72 => {
                fl_a = self.m.r32(eax.wrapping_add(0x45E4)); fl_b = 0;
                if fl_a == fl_b { pc = 0x4FCCC0; continue; }
                pc = 0x4FCC7B;
                continue;
            }
            0x4FCC7B => {
                eax = self.m.r32(ebx);
                edx = self.m.r32(eax.wrapping_add(0x48));
                ecx = ebx;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FCC84);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4FCC84); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FCC50, 0x4FCC84);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x4FCCC0; continue; }
                pc = 0x4FCC88;
                continue;
            }
            0x4FCC88 => {
                ecx = self.m.r32(esi.wrapping_add(0x240));
                eax = eax.wrapping_mul(0x51C);
                edx = self.m.r32(ecx.wrapping_add(0x45E4));
                edx = edx.wrapping_mul(0x51C);
                edx = self.m.r32(edx.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x462C));
                fl_a = edx; fl_b = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x462C));
                if fl_a != fl_b { pc = 0x4FCCB5; continue; }
                pc = 0x4FCCB0;
                continue;
            }
            0x4FCCB0 => {
                eax = (eax & !0xFF) | (((self.m.r8(edi.wrapping_add(0x38)) as u32)) & 0xFF);
                pc = 0x4FCCB8;
                continue;
            }
            0x4FCCB5 => {
                eax = (eax & !0xFF) | (((self.m.r8(edi.wrapping_add(0x39)) as u32)) & 0xFF);
                pc = 0x4FCCB8;
                continue;
            }
            0x4FCCB8 => {
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((3) & 0xFF);
                if fl_a >= fl_b { pc = 0x4FCD55; continue; }
                pc = 0x4FCCC0;
                continue;
            }
            0x4FCCC0 => {
                ecx = self.m.r32(esi.wrapping_add(0x240));
                eax = self.m.r32(ecx.wrapping_add(0x5CC));
                let addo = self.m.r32(ecx.wrapping_add(0x45EC));
                eax = eax.wrapping_add(self.m.r32(ecx.wrapping_add(0x45EC)));
                fl_a = eax; fl_b = addo;
                eax = eax.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                eax = eax.wrapping_add(0x3C6EF35F);
                fl_a = eax; fl_b = addo;
                self.m.w32(ecx.wrapping_add(0x45EC), (eax));
                ecx = self.m.r32(esi.wrapping_add(0x240));
                fl_c = (eax >> (8 - 1)) & 1;
                eax = (eax >> (8 & 31));
                fl_a = eax; fl_b = 0;
                eax = eax & 0xFFFF;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = 0x8000;
                eax = eax.wrapping_sub(0x8000);
                { let p = (eax as i32 as i64) * (self.m.r32(ecx.wrapping_add(0x45E0)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                edi = eax;
                eax = self.m.r32(ecx.wrapping_add(0x5CC));
                let addo = self.m.r32(ecx.wrapping_add(0x45EC));
                eax = eax.wrapping_add(self.m.r32(ecx.wrapping_add(0x45EC)));
                fl_a = eax; fl_b = addo;
                edi = (edi >> 16) | (edx.wrapping_shl(16));
                fl_a = edi; fl_b = 0;
                eax = eax.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                eax = eax.wrapping_add(0x3C6EF35F);
                fl_a = eax; fl_b = addo;
                self.m.w32(ecx.wrapping_add(0x45EC), (eax));
                fl_c = (eax >> (8 - 1)) & 1;
                eax = (eax >> (8 & 31));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = self.m.r32(esi.wrapping_add(0x240));
                eax = eax & 0xFFFF;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = 0x8000;
                eax = eax.wrapping_sub(0x8000);
                { let p = (eax as i32 as i64) * (self.m.r32(edx.wrapping_add(0x45E0)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                fl_a = edi & edi; fl_b = 0;
                if fl_a != 0 { pc = 0x4FCD4A; continue; }
                pc = 0x4FCD46;
                continue;
            }
            0x4FCD46 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x4FCD55; continue; }
                pc = 0x4FCD4A;
                continue;
            }
            0x4FCD4A => {
                edx = self.m.r32(ebx);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(0x2C));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FCD55);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4FCD55); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FCC50, 0x4FCD55);
                pc = 0x4FCD55;
                continue;
            }
            0x4FCD55 => {
                edi = self.m.r32(esp);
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

    /// WA 0x4fcd60 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4fcd60(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FCD60, 0);
        let mut pc = 0x4FCD60u32;
        loop {
            match pc {
            0x4FCD60 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(8));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esi.wrapping_add(0x50));
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x4FCDE2; continue; }
                pc = 0x4FCD70;
                continue;
            }
            0x4FCD70 => {
                eax = self.m.r32(esi.wrapping_add(0x94));
                esi = self.m.r32(esi.wrapping_add(0x90));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ecx = eax;
                ecx = ecx ^ edx;
                fl_a = ecx; fl_b = 0;
                fl_a = ecx; fl_b = edx;
                ecx = ecx.wrapping_sub(edx);
                eax = 0x55555556;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                ecx = edx;
                fl_c = (ecx >> (31 - 1)) & 1;
                ecx = (ecx >> (0x1F & 31));
                fl_a = ecx; fl_b = 0;
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                eax = esi;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = ecx; fl_b = eax;
                eax = edi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x4FCDC3; continue; }
                pc = 0x4FCD9E;
                continue;
            }
            0x4FCD9E => {
                edx = 0x6487E;
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FCDB3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b3501(&mut r) { self.gen_bt.push(0x4FCDB3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FCD60, 0x4FCDB3);
                fl_a = esi & esi; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x4FCDD8; continue; }
                pc = 0x4FCDB7;
                continue;
            }
            0x4FCDB7 => {
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                self.m.w32(ebx, (eax));
                eax = (eax & !0xFF) | ((1) & 0xFF);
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
            0x4FCDC3 => {
                ecx = 0x6487E;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FCDD8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b3501(&mut r) { self.gen_bt.push(0x4FCDD8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FCD60, 0x4FCDD8);
                pc = 0x4FCDD8;
                continue;
            }
            0x4FCDD8 => {
                self.m.w32(ebx, (eax));
                eax = (eax & !0xFF) | ((1) & 0xFF);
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
            0x4FCDE2 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = (eax & !0xFF) | ((0) & 0xFF);
                fl_a = 0; fl_b = 0;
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

    /// WA 0x4fcdf0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4fcdf0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FCDF0, 0);
        let mut pc = 0x4FCDF0u32;
        loop {
            match pc {
            0x4FCDF0 => {
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x14));
                fl_a = self.m.r32(ebx.wrapping_add(0x3C)); fl_b = 0;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == fl_b { pc = 0x4FD220; continue; }
                pc = 0x4FCE05;
                continue;
            }
            0x4FCE05 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x48)); fl_b = 0;
                if fl_a != fl_b { pc = 0x4FD220; continue; }
                pc = 0x4FCE0F;
                continue;
            }
            0x4FCE0F => {
                fl_a = self.m.r32(ebx.wrapping_add(0xAC)); fl_b = 0;
                ebp = self.m.r32(esp.wrapping_add(0x1C));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x4FCE6B; continue; }
                pc = 0x4FCE1C;
                continue;
            }
            0x4FCE1C => {
                esi = self.m.r32(ebp.wrapping_add(0x240));
                eax = self.m.r32(esi.wrapping_add(0x5CC));
                let addo = self.m.r32(esp.wrapping_add(0x24));
                eax = eax.wrapping_add(self.m.r32(esp.wrapping_add(0x24)));
                fl_a = eax; fl_b = addo;
                ecx = 0xD;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ecx as i32 as i64; if d == 0 { return Err(Gap::Insn(0x4FCE32)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                fl_a = edx & edx; fl_b = 0;
                if fl_a == 0 { pc = 0x4FCE61; continue; }
                pc = 0x4FCE38;
                continue;
            }
            0x4FCE38 => {
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FCE3F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb580(&mut r) { self.gen_bt.push(0x4FCE3F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FCDF0, 0x4FCE3F);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x4FCE61; continue; }
                pc = 0x4FCE43;
                continue;
            }
            0x4FCE43 => {
                fl_a = self.m.r32(esi.wrapping_add(0x45E0)); fl_b = eax;
                if fl_a == fl_b { pc = 0x4FD220; continue; }
                pc = 0x4FCE4F;
                continue;
            }
            0x4FCE4F => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FCE57);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fcc50(&mut r) { self.gen_bt.push(0x4FCE57); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FCDF0, 0x4FCE57);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4FCE61 => {
                self.m.w32(ebx.wrapping_add(0xAC), (0));
                pc = 0x4FCE6B;
                continue;
            }
            0x4FCE6B => {
                esi = ebx;
                edi = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FCE74);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fbc30(&mut r) { self.gen_bt.push(0x4FCE74); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FCDF0, 0x4FCE74);
                edi = self.m.r32(ebx.wrapping_add(0xB0));
                eax = 0;
                fl_a = 0; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebx.wrapping_add(0xB0), (eax));
                self.m.w32(ebx.wrapping_add(0xB4), (eax));
                self.m.w32(ebx.wrapping_add(0xB8), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FCE95);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fde20(&mut r) { self.gen_bt.push(0x4FCE95); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FCDF0, 0x4FCE95);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x4FCEA2; continue; }
                pc = 0x4FCE99;
                continue;
            }
            0x4FCE99 => {
                ecx = ebx;
                eax = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FCEA2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fc280(&mut r) { self.gen_bt.push(0x4FCEA2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FCDF0, 0x4FCEA2);
                pc = 0x4FCEA2;
                continue;
            }
            0x4FCEA2 => {
                fl_a = self.m.r32(ebx.wrapping_add(0xB0)); fl_b = edi;
                if fl_a == fl_b { pc = 0x4FCEB3; continue; }
                pc = 0x4FCEAA;
                continue;
            }
            0x4FCEAA => {
                edx = self.m.r32(ebx);
                eax = self.m.r32(edx.wrapping_add(0x30));
                ecx = ebx;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FCEB3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4FCEB3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FCDF0, 0x4FCEB3);
                pc = 0x4FCEB3;
                continue;
            }
            0x4FCEB3 => {
                fl_a = self.m.r32(ebx.wrapping_add(0xBC)); fl_b = 0;
                if fl_a == fl_b { pc = 0x4FD081; continue; }
                pc = 0x4FCEC0;
                continue;
            }
            0x4FCEC0 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FCEC6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fd360(&mut r) { self.gen_bt.push(0x4FCEC6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FCDF0, 0x4FCEC6);
                ecx = self.m.r32(ebp.wrapping_add(0x240));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FCED3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fd4c0(&mut r) { self.gen_bt.push(0x4FCED3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FCDF0, 0x4FCED3);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x4FCEE0; continue; }
                pc = 0x4FCED7;
                continue;
            }
            0x4FCED7 => {
                edx = self.m.r32(ebx);
                eax = self.m.r32(edx.wrapping_add(0x3C));
                ecx = ebx;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FCEE0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4FCEE0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FCDF0, 0x4FCEE0);
                pc = 0x4FCEE0;
                continue;
            }
            0x4FCEE0 => {
                fl_a = self.m.r32(ebx.wrapping_add(0xBC)); fl_b = 0;
                if fl_a == fl_b { pc = 0x4FD081; continue; }
                pc = 0x4FCEED;
                continue;
            }
            0x4FCEED => {
                ecx = self.m.r32(ebx.wrapping_add(0x78));
                eax = self.m.r32(ebx.wrapping_add(0x90));
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                self.m.w32(ebx.wrapping_add(0x90), (eax));
                eax = self.m.r32(ebx.wrapping_add(0x94));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                self.m.w32(ebx.wrapping_add(0x94), (eax));
                esi = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x20), (0x10000));
                pc = 0x4FCF24;
                continue;
            }
            0x4FCF24 => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x24);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FCF33);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fd640(&mut r) { self.gen_bt.push(0x4FCF33); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FCDF0, 0x4FCF33);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x4FCF41; continue; }
                pc = 0x4FCF37;
                continue;
            }
            0x4FCF37 => {
                edx = self.m.r32(ebx);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(0x24));
                ecx = ebx;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FCF41);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4FCF41); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FCDF0, 0x4FCF41);
                pc = 0x4FCF41;
                continue;
            }
            0x4FCF41 => {
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = esi; fl_b = 0xA;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4FCF58; continue; }
                pc = 0x4FCF49;
                continue;
            }
            0x4FCF49 => {
                fl_a = self.m.r32(esp.wrapping_add(0x20)); fl_b = 0;
                if fl_a == fl_b { pc = 0x4FCF58; continue; }
                pc = 0x4FCF50;
                continue;
            }
            0x4FCF50 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FCF56);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fd360(&mut r) { self.gen_bt.push(0x4FCF56); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FCDF0, 0x4FCF56);
                pc = 0x4FCF24;
                continue;
            }
            0x4FCF58 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ebx.wrapping_add(0xD0)); fl_b = esi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x4FCF7B; continue; }
                pc = 0x4FCF62;
                continue;
            }
            0x4FCF62 => {
                eax = self.m.r32(ebx.wrapping_add(0xE4));
                ecx = self.m.r32(ebx.wrapping_add(0xD0));
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                pc = 0x4FCF71;
                continue;
            }
            0x4FCF71 => {
                let addo = self.m.r32(eax);
                esi = esi.wrapping_add(self.m.r32(eax));
                fl_a = esi; fl_b = addo;
                let addo = 8;
                eax = eax.wrapping_add(8);
                fl_a = eax; fl_b = addo;
                fl_a = ecx; fl_b = 1;
                ecx = ecx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x4FCF71; continue; }
                pc = 0x4FCF7B;
                continue;
            }
            0x4FCF7B => {
                ecx = esi.wrapping_sub(0x8000);
                ecx = ecx & 0xFFFF;
                fl_a = ecx; fl_b = 0;
                self.m.w32(ebx.wrapping_add(0x8C), (ecx));
                esi = esi & 0xFFFF;
                fl_a = esi; fl_b = 0;
                ecx = esi;
                fl_c = (((ecx as i32) >> (6 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (6 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                ecx = ecx & 0x3FF;
                fl_a = ecx; fl_b = 0;
                edx = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x6A1860));
                eax = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x6A1864));
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                self.m.w32(esp.wrapping_add(0x24), (edx));
                edi = esi;
                edi = edi & 0x3F;
                fl_a = edi; fl_b = 0;
                fl_c = ((edi as u64) >> (32 - 10)) as u32 & 1;
                edi = edi.wrapping_shl(0xA & 31);
                fl_a = edi; fl_b = 0;
                { let p = (eax as i32 as i64) * (edi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = self.m.r32(esp.wrapping_add(0x24));
                eax = eax.wrapping_add(self.m.r32(esp.wrapping_add(0x24)));
                fl_a = eax; fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = eax;
                eax = self.m.r32(ebx.wrapping_add(0x94));
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                ebp = self.m.r32(ebx.wrapping_add(0x90));
                self.m.w32(esp.wrapping_add(0x24), (eax));
                eax = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x6A1C64));
                ecx = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x6A1C60));
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let p = (eax as i32 as i64) * (edi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                edi = eax;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                let addo = ecx;
                edi = edi.wrapping_add(ecx);
                fl_a = edi; fl_b = addo;
                eax = ebp;
                { let p = (eax as i32 as i64) * (edi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                ecx = eax;
                eax = self.m.r32(esp.wrapping_add(0x24));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                fl_a = esi; fl_b = 0x8000;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x4FD029; continue; }
                pc = 0x4FD01A;
                continue;
            }
            0x4FD01A => {
                edx = 0x10000;
                fl_a = edx; fl_b = esi;
                edx = edx.wrapping_sub(esi);
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                esi = edx;
                self.m.w32(esp.wrapping_add(0x24), (eax));
                pc = 0x4FD029;
                continue;
            }
            0x4FD029 => {
                fl_a = esi; fl_b = self.m.r32(ebx.wrapping_add(0x80));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4FD071; continue; }
                pc = 0x4FD031;
                continue;
            }
            0x4FD031 => {
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x4FD071; continue; }
                pc = 0x4FD035;
                continue;
            }
            0x4FD035 => {
                ebp = ebp.wrapping_mul(0x13);
                eax = 0x66666667;
                { let p = (eax as i32 as i64) * (ebp as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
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
                self.m.w32(ebx.wrapping_add(0x90), (eax));
                eax = self.m.r32(ebx.wrapping_add(0x94));
                eax = eax.wrapping_mul(0x13);
                ecx = eax;
                eax = 0x66666667;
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
                self.m.w32(ebx.wrapping_add(0x94), (ecx));
                pc = 0x4FD071;
                continue;
            }
            0x4FD071 => {
                ebp = self.m.r32(esp.wrapping_add(0x1C));
                self.m.w32(ebx.wrapping_add(0x98), (0));
                pc = 0x4FD0DD;
                continue;
            }
            0x4FD081 => {
                self.m.w32(esp.wrapping_add(0x20), (0x10000));
                edi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x4FD08B;
                continue;
            }
            0x4FD08B => {
                fl_a = self.m.r32(esp.wrapping_add(0x20)); fl_b = 0;
                if fl_a == fl_b { pc = 0x4FD0C3; continue; }
                pc = 0x4FD092;
                continue;
            }
            0x4FD092 => {
                edx = esp.wrapping_add(0x20);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x20);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FD0A4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fbdc0(&mut r) { self.gen_bt.push(0x4FD0A4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FCDF0, 0x4FD0A4);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x4FD0BB; continue; }
                pc = 0x4FD0A8;
                continue;
            }
            0x4FD0A8 => {
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                edx = self.m.r32(ebx);
                edx = self.m.r32(edx.wrapping_add(0x20));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FD0B7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4FD0B7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FCDF0, 0x4FD0B7);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x4FD0BE; continue; }
                pc = 0x4FD0BB;
                continue;
            }
            0x4FD0BB => {
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                pc = 0x4FD0BE;
                continue;
            }
            0x4FD0BE => {
                fl_a = edi; fl_b = 2;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4FD08B; continue; }
                pc = 0x4FD0C3;
                continue;
            }
            0x4FD0C3 => {
                esi = ebx.wrapping_add(0x98);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FD0D1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fcd60(&mut r) { self.gen_bt.push(0x4FD0D1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FCDF0, 0x4FD0D1);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x4FD0DD; continue; }
                pc = 0x4FD0D5;
                continue;
            }
            0x4FD0D5 => {
                eax = self.m.r32(esi);
                let addo = eax;
                { let v = (self.m.r32(ebx.wrapping_add(0x8C)).wrapping_add(eax)); self.m.w32(ebx.wrapping_add(0x8C), v); }
                fl_a = self.m.r32(ebx.wrapping_add(0x8C)); fl_b = addo;
                pc = 0x4FD0DD;
                continue;
            }
            0x4FD0DD => {
                eax = self.m.r32(ebp.wrapping_add(0x240));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 0xE0;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4FD13B; continue; }
                pc = 0x4FD0F2;
                continue;
            }
            0x4FD0F2 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x34)) & 0x400000; fl_b = 0;
                if fl_a == 0 { pc = 0x4FD13B; continue; }
                pc = 0x4FD0FB;
                continue;
            }
            0x4FD0FB => {
                fl_a = self.m.r32(ebx.wrapping_add(0xB0)); fl_b = 0;
                if fl_a != fl_b { pc = 0x4FD13B; continue; }
                pc = 0x4FD104;
                continue;
            }
            0x4FD104 => {
                edx = (((self.m.r16(ebx.wrapping_add(0x8A)) as u32) as u16 as i16 as i32) as u32);
                fl_a = edx; fl_b = self.m.r32(eax.wrapping_add(0x5E4));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4FD13B; continue; }
                pc = 0x4FD113;
                continue;
            }
            0x4FD113 => {
                edx = self.m.r32(ebx);
                self.m.w32(ebx.wrapping_add(0xB0), (1));
                eax = self.m.r32(ebp.wrapping_add(0x240));
                ecx = self.m.r32(eax.wrapping_add(0x5E4));
                eax = self.m.r32(edx.wrapping_add(0x30));
                fl_c = ((ecx as u64) >> (32 - 16)) as u32 & 1;
                ecx = ecx.wrapping_shl(0x10 & 31);
                fl_a = ecx; fl_b = 0;
                self.m.w32(ebx.wrapping_add(0x88), (ecx));
                ecx = ebx;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FD13B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4FD13B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FCDF0, 0x4FD13B);
                pc = 0x4FD13B;
                continue;
            }
            0x4FD13B => {
                ecx = self.m.r32(ebp.wrapping_add(0x240));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                ecx = self.m.r32(edx.wrapping_add(0xD978));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x4FD184; continue; }
                pc = 0x4FD14E;
                continue;
            }
            0x4FD14E => {
                edx = self.m.r32(ebx.wrapping_add(0x90));
                eax = ecx;
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                fl_a = edx; fl_b = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4FD160; continue; }
                pc = 0x4FD15C;
                continue;
            }
            0x4FD15C => {
                edx = eax;
                pc = 0x4FD166;
                continue;
            }
            0x4FD160 => {
                fl_a = edx; fl_b = ecx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x4FD166; continue; }
                pc = 0x4FD164;
                continue;
            }
            0x4FD164 => {
                edx = ecx;
                pc = 0x4FD166;
                continue;
            }
            0x4FD166 => {
                self.m.w32(ebx.wrapping_add(0x90), (edx));
                edx = self.m.r32(ebx.wrapping_add(0x94));
                fl_a = edx; fl_b = eax;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4FD17E; continue; }
                pc = 0x4FD176;
                continue;
            }
            0x4FD176 => {
                fl_a = edx; fl_b = ecx;
                eax = ecx;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x4FD17E; continue; }
                pc = 0x4FD17C;
                continue;
            }
            0x4FD17C => {
                eax = edx;
                pc = 0x4FD17E;
                continue;
            }
            0x4FD17E => {
                self.m.w32(ebx.wrapping_add(0x94), (eax));
                pc = 0x4FD184;
                continue;
            }
            0x4FD184 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x90)); fl_b = 0;
                if fl_a != fl_b { pc = 0x4FD1C9; continue; }
                pc = 0x4FD18D;
                continue;
            }
            0x4FD18D => {
                fl_a = self.m.r32(ebx.wrapping_add(0x94)); fl_b = 0;
                if fl_a != fl_b { pc = 0x4FD1C9; continue; }
                pc = 0x4FD196;
                continue;
            }
            0x4FD196 => {
                edx = self.m.r32(ebx.wrapping_add(0x34));
                eax = self.m.r32(ebx.wrapping_add(0x88));
                ecx = self.m.r32(ebx.wrapping_add(0x84));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(ebx.wrapping_add(0xDC));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x10000;
                eax = eax.wrapping_add(0x10000);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FD1BB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb9d0(&mut r) { self.gen_bt.push(0x4FD1BB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FCDF0, 0x4FD1BB);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x4FD1C9; continue; }
                pc = 0x4FD1BF;
                continue;
            }
            0x4FD1BF => {
                self.m.w32(ebx.wrapping_add(0xB8), (0));
                pc = 0x4FD1C9;
                continue;
            }
            0x4FD1C9 => {
                eax = self.m.r32(ebp.wrapping_add(0x240));
                fl_a = self.m.r32(eax.wrapping_add(0x45E0)); fl_b = 0;
                if fl_a == fl_b { pc = 0x4FD1E9; continue; }
                pc = 0x4FD1D8;
                continue;
            }
            0x4FD1D8 => {
                fl_a = self.m.r32(ebx.wrapping_add(0xB8)); fl_b = 0;
                if fl_a != fl_b { pc = 0x4FD1E9; continue; }
                pc = 0x4FD1E1;
                continue;
            }
            0x4FD1E1 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FD1E9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fcc50(&mut r) { self.gen_bt.push(0x4FD1E9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FCDF0, 0x4FD1E9);
                pc = 0x4FD1E9;
                continue;
            }
            0x4FD1E9 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x90)); fl_b = 0;
                if fl_a != fl_b { pc = 0x4FD220; continue; }
                pc = 0x4FD1F2;
                continue;
            }
            0x4FD1F2 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x94)); fl_b = 0;
                if fl_a != fl_b { pc = 0x4FD220; continue; }
                pc = 0x4FD1FB;
                continue;
            }
            0x4FD1FB => {
                fl_a = self.m.r32(ebx.wrapping_add(0xB0)); fl_b = 0;
                if fl_a != fl_b { pc = 0x4FD220; continue; }
                pc = 0x4FD204;
                continue;
            }
            0x4FD204 => {
                fl_a = self.m.r32(ebx.wrapping_add(0xB4)); fl_b = 0;
                if fl_a != fl_b { pc = 0x4FD220; continue; }
                pc = 0x4FD20D;
                continue;
            }
            0x4FD20D => {
                fl_a = self.m.r32(ebx.wrapping_add(0xB8)); fl_b = 0;
                if fl_a != fl_b { pc = 0x4FD220; continue; }
                pc = 0x4FD216;
                continue;
            }
            0x4FD216 => {
                self.m.w32(ebx.wrapping_add(0xAC), (1));
                pc = 0x4FD220;
                continue;
            }
            0x4FD220 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4fd230 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4fd230(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FD230, 0);
        let mut pc = 0x4FD230u32;
        loop {
            match pc {
            0x4FD230 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(edi.wrapping_add(0x20));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0;
                fl_a = 0; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x4FD240;
                continue;
            }
            0x4FD240 => {
                fl_a = ecx; fl_b = edx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4FD253; continue; }
                pc = 0x4FD244;
                continue;
            }
            0x4FD244 => {
                eax = self.m.r32(edi.wrapping_add(0x24));
                eax = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(4)));
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x4FD240; continue; }
                pc = 0x4FD251;
                continue;
            }
            0x4FD251 => {
                pc = 0x4FD260;
                continue;
            }
            0x4FD253 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x4FD287; continue; }
                pc = 0x4FD257;
                continue;
            }
            0x4FD257 => {
                pc = 0x4FD260;
                continue;
            }
            0x4FD260 => {
                self.m.w8(eax.wrapping_add(0xD9), (0) as u8);
                edx = self.m.r32(edi.wrapping_add(0x20));
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x4FD270;
                continue;
            }
            0x4FD270 => {
                fl_a = ecx; fl_b = edx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4FD283; continue; }
                pc = 0x4FD274;
                continue;
            }
            0x4FD274 => {
                eax = self.m.r32(edi.wrapping_add(0x24));
                eax = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(4)));
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x4FD270; continue; }
                pc = 0x4FD281;
                continue;
            }
            0x4FD281 => {
                pc = 0x4FD260;
                continue;
            }
            0x4FD283 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x4FD260; continue; }
                pc = 0x4FD287;
                continue;
            }
            0x4FD287 => {
                ecx = self.m.r32(edi.wrapping_add(0x240));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 0x1B9;
                eax = self.m.r32(edi.wrapping_add(0x20));
                self.m.w8(esp.wrapping_add(0xB), (((fl_a as i32) >= (fl_b as i32)) as u32) as u8);
                ebp = 0;
                fl_a = 0; fl_b = 0;
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x4FD2A6;
                continue;
            }
            0x4FD2A6 => {
                fl_a = ebp; fl_b = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4FD2B9; continue; }
                pc = 0x4FD2AA;
                continue;
            }
            0x4FD2AA => {
                ecx = self.m.r32(edi.wrapping_add(0x24));
                esi = self.m.r32(ecx.wrapping_add(ebp.wrapping_mul(4)));
                let addo = 1;
                ebp = ebp.wrapping_add(1);
                fl_a = ebp; fl_b = addo;
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x4FD2A6; continue; }
                pc = 0x4FD2B7;
                continue;
            }
            0x4FD2B7 => {
                pc = 0x4FD2C0;
                continue;
            }
            0x4FD2B9 => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x4FD2F7; continue; }
                pc = 0x4FD2BD;
                continue;
            }
            0x4FD2BD => {
                pc = 0x4FD2C0;
                continue;
            }
            0x4FD2C0 => {
                fl_a = (((self.m.r8(esi.wrapping_add(0xD9)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x4FD2DB; continue; }
                pc = 0x4FD2C9;
                continue;
            }
            0x4FD2C9 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FD2D1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fcdf0(&mut r) { self.gen_bt.push(0x4FD2D1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FD230, 0x4FD2D1);
                edx = (edx & !0xFF) | (((self.m.r8(esp.wrapping_add(0xB)) as u32)) & 0xFF);
                self.m.w8(esi.wrapping_add(0xD9), ((edx & 0xFF)) as u8);
                pc = 0x4FD2DB;
                continue;
            }
            0x4FD2DB => {
                eax = self.m.r32(edi.wrapping_add(0x20));
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x4FD2E0;
                continue;
            }
            0x4FD2E0 => {
                fl_a = ebp; fl_b = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4FD2F3; continue; }
                pc = 0x4FD2E4;
                continue;
            }
            0x4FD2E4 => {
                ecx = self.m.r32(edi.wrapping_add(0x24));
                esi = self.m.r32(ecx.wrapping_add(ebp.wrapping_mul(4)));
                let addo = 1;
                ebp = ebp.wrapping_add(1);
                fl_a = ebp; fl_b = addo;
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x4FD2E0; continue; }
                pc = 0x4FD2F1;
                continue;
            }
            0x4FD2F1 => {
                pc = 0x4FD2C0;
                continue;
            }
            0x4FD2F3 => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x4FD2C0; continue; }
                pc = 0x4FD2F7;
                continue;
            }
            0x4FD2F7 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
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

    /// WA 0x4fd300 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4fd300(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FD300, 0);
        let mut pc = 0x4FD300u32;
        loop {
            match pc {
            0x4FD300 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                edx = esi.wrapping_add(0x18);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FD30D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_563070(&mut r) { self.gen_bt.push(0x4FD30D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FD300, 0x4FD30D);
                edx = esi.wrapping_add(0x30);
                ebx = 0x20;
                pc = 0x4FD315;
                continue;
            }
            0x4FD315 => {
                fl_a = self.m.r32(edx.wrapping_sub(4)); fl_b = 0;
                if fl_a == fl_b { pc = 0x4FD345; continue; }
                pc = 0x4FD31B;
                continue;
            }
            0x4FD31B => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(edx); fl_b = eax;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x4FD33C; continue; }
                pc = 0x4FD323;
                continue;
            }
            0x4FD323 => {
                ecx = self.m.r32(edx.wrapping_add(4));
                fl_a = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(4))); fl_b = 0;
                if fl_a == fl_b { pc = 0x4FD335; continue; }
                pc = 0x4FD32C;
                continue;
            }
            0x4FD32C => {
                ebp = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(4)));
                self.m.w32(ecx.wrapping_add(esi.wrapping_mul(4)), (ebp));
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                pc = 0x4FD335;
                continue;
            }
            0x4FD335 => {
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = self.m.r32(edx);
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4FD323; continue; }
                pc = 0x4FD33C;
                continue;
            }
            0x4FD33C => {
                self.m.w32(edx, (esi));
                self.m.w32(edx.wrapping_sub(4), (0));
                pc = 0x4FD345;
                continue;
            }
            0x4FD345 => {
                let addo = 0x10;
                edx = edx.wrapping_add(0x10);
                fl_a = edx; fl_b = addo;
                fl_a = ebx; fl_b = 1;
                ebx = ebx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x4FD315; continue; }
                pc = 0x4FD34D;
                continue;
            }
            0x4FD34D => {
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

    /// WA 0x4fd360 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4fd360(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FD360, 0);
        let mut pc = 0x4FD360u32;
        loop {
            match pc {
            0x4FD360 => {
                fl_a = esp; fl_b = 0x10;
                esp = esp.wrapping_sub(0x10);
                eax = self.m.r32(esp.wrapping_add(0x14));
                ecx = self.m.r32(eax.wrapping_add(0xC4));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(eax.wrapping_add(0xC0));
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(eax.wrapping_add(0xD0)); fl_b = ebx;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(0x7739CC, (ebx));
                self.m.w32(esp.wrapping_add(0x10), (ecx));
                self.m.w32(esp.wrapping_add(0x14), (ebx));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x4FD45B; continue; }
                pc = 0x4FD393;
                continue;
            }
            0x4FD393 => {
                esi = 0x7739DC;
                pc = 0x4FD3A0;
                continue;
            }
            0x4FD3A0 => {
                edx = self.m.r32(eax.wrapping_add(0xE4));
                eax = self.m.r32(esp.wrapping_add(0x14));
                let addo = self.m.r32(edx.wrapping_add(eax.wrapping_mul(8)).wrapping_add(4));
                ebx = ebx.wrapping_add(self.m.r32(edx.wrapping_add(eax.wrapping_mul(8)).wrapping_add(4)));
                fl_a = ebx; fl_b = addo;
                ecx = self.m.r32(esp.wrapping_add(0x10));
                self.m.w32(esi, (ecx));
                ecx = ebx;
                fl_c = (((ecx as i32) >> (6 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (6 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                ecx = ecx & 0x3FF;
                fl_a = ecx; fl_b = 0;
                edx = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x6A1860));
                eax = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x6A1864));
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edi = ebx;
                edi = edi & 0x3F;
                fl_a = edi; fl_b = 0;
                fl_c = ((edi as u64) >> (32 - 10)) as u32 & 1;
                edi = edi.wrapping_shl(0xA & 31);
                fl_a = edi; fl_b = 0;
                { let p = (eax as i32 as i64) * (edi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x6A1860));
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                edx = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x6A1C60));
                self.m.w32(esi.wrapping_add(8), (eax));
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                eax = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x6A1C64));
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                self.m.w32(esp.wrapping_add(0x18), (edx));
                { let p = (eax as i32 as i64) * (edi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = self.m.r32(esp.wrapping_add(0x18));
                eax = eax.wrapping_add(self.m.r32(esp.wrapping_add(0x18)));
                fl_a = eax; fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = self.m.r32(esp.wrapping_add(0x10));
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                self.m.w32(esi.wrapping_add(0xC), (eax));
                eax = edx.wrapping_add(eax.wrapping_mul(8));
                self.m.w32(esi.wrapping_add(0x14), (eax));
                self.m.w32(esi.wrapping_sub(4), (ebp));
                self.m.w32(esp.wrapping_add(0x10), (eax));
                eax = self.m.r32(esp.wrapping_add(0x14));
                ebp = ebp.wrapping_add(ecx.wrapping_mul(8));
                ecx = self.m.r32(esp.wrapping_add(0x24));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                self.m.w32(esi.wrapping_add(4), (ebx));
                self.m.w32(esi.wrapping_add(0x10), (ebp));
                let addo = 0x1C;
                esi = esi.wrapping_add(0x1C);
                fl_a = esi; fl_b = addo;
                fl_a = eax; fl_b = self.m.r32(ecx.wrapping_add(0xD0));
                self.m.w32(esp.wrapping_add(0x14), (eax));
                eax = ecx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4FD3A0; continue; }
                pc = 0x4FD455;
                continue;
            }
            0x4FD455 => {
                self.m.w32(0x7739CC, (ebx));
                pc = 0x4FD45B;
                continue;
            }
            0x4FD45B => {
                edx = self.m.r32(eax.wrapping_add(0xC8));
                edx = edx & 0x8007FFFF;
                fl_a = edx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x4FD471; continue; }
                pc = 0x4FD469;
                continue;
            }
            0x4FD469 => {
                edx = edx.wrapping_sub(1);
                fl_a = edx; fl_b = 0;
                edx = edx | 0xFFF80000;
                fl_a = edx; fl_b = 0;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = 0;
                pc = 0x4FD471;
                continue;
            }
            0x4FD471 => {
                ecx = self.m.r32(eax.wrapping_add(0xD0));
                fl_a = ecx; fl_b = 1;
                ecx = ecx.wrapping_sub(1);
                fl_a = ecx & ecx; fl_b = 0;
                self.m.w32(0x7739C8, (edx));
                self.m.w32(0x7739D0, (ecx));
                if (fl_a as i32) <= 0 { pc = 0x4FD4B5; continue; }
                pc = 0x4FD48A;
                continue;
            }
            0x4FD48A => {
                eax = self.m.r32(eax.wrapping_add(0xE4));
                eax = eax.wrapping_add(ecx.wrapping_mul(8)).wrapping_sub(8);
                pc = 0x4FD494;
                continue;
            }
            0x4FD494 => {
                fl_a = self.m.r32(eax); fl_b = 0;
                if fl_a != fl_b { pc = 0x4FD4A9; continue; }
                pc = 0x4FD499;
                continue;
            }
            0x4FD499 => {
                fl_a = ecx; fl_b = 1;
                ecx = ecx.wrapping_sub(1);
                let addo = 0x80000;
                edx = edx.wrapping_add(0x80000);
                fl_a = edx; fl_b = addo;
                fl_a = eax; fl_b = 8;
                eax = eax.wrapping_sub(8);
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) > 0 { pc = 0x4FD494; continue; }
                pc = 0x4FD4A9;
                continue;
            }
            0x4FD4A9 => {
                self.m.w32(0x7739C8, (edx));
                self.m.w32(0x7739D0, (ecx));
                pc = 0x4FD4B5;
                continue;
            }
            0x4FD4B5 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4fd4c0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4fd4c0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FD4C0, 0);
        let mut pc = 0x4FD4C0u32;
        loop {
            match pc {
            0x4FD4C0 => {
                fl_a = esp; fl_b = 0x14;
                esp = esp.wrapping_sub(0x14);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0x28));
                eax = self.m.r32(edi.wrapping_add(0x24));
                eax = self.m.r32(eax.wrapping_add(0xD778));
                fl_a = eax; fl_b = 0x6B;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4FD62A; continue; }
                pc = 0x4FD4DD;
                continue;
            }
            0x4FD4DD => {
                fl_a = eax; fl_b = 0x72;
                esi = self.m.r32(edi.wrapping_add(0x20));
                self.m.w32(esp.wrapping_add(0x1C), (esi));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4FD4F8; continue; }
                pc = 0x4FD4E9;
                continue;
            }
            0x4FD4E9 => {
                ecx = self.m.r32(esp.wrapping_add(0x2C));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x40));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FD4F4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4FD4F4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FD4C0, 0x4FD4F4);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x4FD521; continue; }
                pc = 0x4FD4F8;
                continue;
            }
            0x4FD4F8 => {
                eax = (((self.m.r16(0x7739DE) as u32) as u16 as i16 as i32) as u32);
                ecx = (((self.m.r16(0x7739DA) as u32) as u16 as i16 as i32) as u32);
                edx = self.m.r32(esi);
                edx = self.m.r32(edx.wrapping_add(0x28));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FD511);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4FD511); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FD4C0, 0x4FD511);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x4FD521; continue; }
                pc = 0x4FD515;
                continue;
            }
            0x4FD515 => {
                eax = (eax & !0xFF) | ((1) & 0xFF);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4FD521 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                eax = 0;
                fl_a = 0; fl_b = 0;
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(0x7739D0); fl_b = edx;
                self.m.w32(esp.wrapping_add(0x14), (edx));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x4FD62A; continue; }
                pc = 0x4FD537;
                continue;
            }
            0x4FD537 => {
                esi = self.m.r32(esp.wrapping_add(0x2C));
                esi = self.m.r32(esi.wrapping_add(0xE4));
                let addo = self.m.r32(esi.wrapping_add(edx.wrapping_mul(8)).wrapping_add(4));
                ecx = ecx.wrapping_add(self.m.r32(esi.wrapping_add(edx.wrapping_mul(8)).wrapping_add(4)));
                fl_a = ecx; fl_b = addo;
                fl_a = edx & edx; fl_b = 0;
                esi = esi.wrapping_add(edx.wrapping_mul(8));
                self.m.w32(esp.wrapping_add(0x20), (ecx));
                if fl_a != 0 { pc = 0x4FD560; continue; }
                pc = 0x4FD550;
                continue;
            }
            0x4FD550 => {
                ebx = self.m.r32(edi.wrapping_add(0x24));
                fl_a = self.m.r32(ebx.wrapping_add(0xD778)); fl_b = 0x72;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4FD617; continue; }
                pc = 0x4FD560;
                continue;
            }
            0x4FD560 => {
                esi = self.m.r32(esi);
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x4FD617; continue; }
                pc = 0x4FD56A;
                continue;
            }
            0x4FD56A => {
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                edi = eax.wrapping_mul(8);
                fl_a = edi; fl_b = eax;
                edi = edi.wrapping_sub(eax);
                let addo = ecx;
                esi = esi.wrapping_add(ecx);
                fl_a = esi; fl_b = addo;
                ebp = edx.wrapping_add(1);
                ecx = esi;
                fl_c = (((esi as i32) >> (6 - 1)) as u32) & 1;
                esi = (((esi as i32) >> (6 & 31)) as u32);
                fl_a = esi; fl_b = 0;
                esi = esi & 0x3FF;
                fl_a = esi; fl_b = 0;
                ebx = self.m.r32(esi.wrapping_mul(4).wrapping_add(0x6A1860));
                eax = self.m.r32(esi.wrapping_mul(4).wrapping_add(0x6A1864));
                fl_a = eax; fl_b = ebx;
                eax = eax.wrapping_sub(ebx);
                ecx = ecx & 0x3F;
                fl_a = ecx; fl_b = 0;
                fl_c = ((ecx as u64) >> (32 - 10)) as u32 & 1;
                ecx = ecx.wrapping_shl(0xA & 31);
                fl_a = ecx; fl_b = 0;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = ebx;
                eax = eax.wrapping_add(ebx);
                fl_a = eax; fl_b = addo;
                eax = eax.wrapping_mul(ebp);
                let addo = edi;
                edi = edi.wrapping_add(edi);
                fl_a = edi; fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = self.m.r32(edi.wrapping_add(edi.wrapping_mul(1)).wrapping_add(0x7739D8));
                ebx = edx.wrapping_add(eax.wrapping_mul(8));
                edx = self.m.r32(esi.wrapping_mul(4).wrapping_add(0x6A1C60));
                eax = self.m.r32(esi.wrapping_mul(4).wrapping_add(0x6A1C64));
                let addo = edi;
                edi = edi.wrapping_add(edi);
                fl_a = edi; fl_b = addo;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                self.m.w32(esp.wrapping_add(0x18), (edx));
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                edi = self.m.r32(edi.wrapping_add(0x7739DC));
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = self.m.r32(esp.wrapping_add(0x18));
                eax = eax.wrapping_add(self.m.r32(esp.wrapping_add(0x18)));
                fl_a = eax; fl_b = addo;
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                eax = eax.wrapping_mul(ebp);
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                fl_a = edi; fl_b = eax;
                edi = edi.wrapping_sub(eax);
                eax = self.m.r32(ecx);
                fl_c = (((edi as i32) >> (16 - 1)) as u32) & 1;
                edi = (((edi as i32) >> (0x10 & 31)) as u32);
                fl_a = edi; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = self.m.r32(eax.wrapping_add(0x28));
                fl_c = (((ebx as i32) >> (16 - 1)) as u32) & 1;
                ebx = (((ebx as i32) >> (0x10 & 31)) as u32);
                fl_a = ebx; fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FD5FC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4FD5FC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FD4C0, 0x4FD5FC);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x4FD515; continue; }
                pc = 0x4FD604;
                continue;
            }
            0x4FD604 => {
                eax = self.m.r32(esp.wrapping_add(0x14));
                edx = self.m.r32(esp.wrapping_add(0x14));
                ecx = self.m.r32(esp.wrapping_add(0x20));
                edi = self.m.r32(esp.wrapping_add(0x28));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                pc = 0x4FD617;
                continue;
            }
            0x4FD617 => {
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = edx; fl_b = self.m.r32(0x7739D0);
                self.m.w32(esp.wrapping_add(0x14), (edx));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4FD537; continue; }
                pc = 0x4FD62A;
                continue;
            }
            0x4FD62A => {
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

    /// WA 0x4fd640 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4fd640(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FD640, 0);
        let mut pc = 0x4FD640u32;
        loop {
            match pc {
            0x4FD640 => {
                fl_a = esp; fl_b = 0x40;
                esp = esp.wrapping_sub(0x40);
                fl_a = self.m.r32(0x7739C8); fl_b = 0x10000;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x4FD66B; continue; }
                pc = 0x4FD655;
                continue;
            }
            0x4FD655 => {
                eax = self.m.r32(esp.wrapping_add(0x58));
                self.m.w32(eax, (0));
                eax = 0;
                fl_a = 0; fl_b = 0;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x40;
                esp = esp.wrapping_add(0x40);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4FD66B => {
                edi = self.m.r32(0x7739CC);
                ecx = edi;
                fl_c = (((edi as i32) >> (6 - 1)) as u32) & 1;
                edi = (((edi as i32) >> (6 & 31)) as u32);
                fl_a = edi; fl_b = 0;
                edi = edi & 0x3FF;
                fl_a = edi; fl_b = 0;
                ebx = self.m.r32(edi.wrapping_mul(4).wrapping_add(0x6A1860));
                eax = self.m.r32(edi.wrapping_mul(4).wrapping_add(0x6A1864));
                fl_a = eax; fl_b = ebx;
                eax = eax.wrapping_sub(ebx);
                ecx = ecx & 0x3F;
                fl_a = ecx; fl_b = 0;
                fl_c = ((ecx as u64) >> (32 - 10)) as u32 & 1;
                ecx = ecx.wrapping_shl(0xA & 31);
                fl_a = ecx; fl_b = 0;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = ebx;
                eax = eax.wrapping_add(ebx);
                fl_a = eax; fl_b = addo;
                ebp = self.m.r32(edi.wrapping_mul(4).wrapping_add(0x6A1C60));
                self.m.w32(esp.wrapping_add(0x3C), (eax));
                eax = self.m.r32(esi.wrapping_add(0x94));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = self.m.r32(esp.wrapping_add(0x3C));
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                ebx = eax;
                eax = self.m.r32(edi.wrapping_mul(4).wrapping_add(0x6A1C64));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                fl_a = eax; fl_b = ebp;
                eax = eax.wrapping_sub(ebp);
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                ecx = eax;
                eax = self.m.r32(esi.wrapping_add(0x90));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                let addo = ebp;
                ecx = ecx.wrapping_add(ebp);
                fl_a = ecx; fl_b = addo;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                let addo = eax;
                ebx = ebx.wrapping_add(eax);
                fl_a = ebx; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x10), (ebx));
                if fl_a != 0 { pc = 0x4FD708; continue; }
                pc = 0x4FD6EA;
                continue;
            }
            0x4FD6EA => {
                edx = self.m.r32(esp.wrapping_add(0x58));
                eax = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x90), (eax));
                self.m.w32(esi.wrapping_add(0x94), (eax));
                self.m.w32(edx, (eax));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x40;
                esp = esp.wrapping_add(0x40);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4FD708 => {
                edi = self.m.r32(esp.wrapping_add(0x54));
                eax = self.m.r32(edi.wrapping_add(0x240));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                ecx = self.m.r32(ecx.wrapping_add(0xD97C));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x4FD739; continue; }
                pc = 0x4FD71F;
                continue;
            }
            0x4FD71F => {
                eax = ecx;
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                fl_a = ebx; fl_b = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4FD72F; continue; }
                pc = 0x4FD727;
                continue;
            }
            0x4FD727 => {
                self.m.w32(esp.wrapping_add(0x10), (eax));
                ebx = eax;
                pc = 0x4FD739;
                continue;
            }
            0x4FD72F => {
                fl_a = ebx; fl_b = ecx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x4FD739; continue; }
                pc = 0x4FD733;
                continue;
            }
            0x4FD733 => {
                self.m.w32(esp.wrapping_add(0x10), (ecx));
                ebx = ecx;
                pc = 0x4FD739;
                continue;
            }
            0x4FD739 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ebx & ebx; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) >= 0) as u32) & 0xFF);
                eax = 0x6487E;
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                self.m.w32(esp.wrapping_add(0x18), (edx));
                { let p = (eax as i32 as i64) * (self.m.r32(0x7739C8) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FD761);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b3501(&mut r) { self.gen_bt.push(0x4FD761); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FD640, 0x4FD761);
                fl_a = eax; fl_b = 0xFFFFE667;
                self.m.w32(esp.wrapping_add(0x20), (eax));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4FD776; continue; }
                pc = 0x4FD76C;
                continue;
            }
            0x4FD76C => {
                self.m.w32(esp.wrapping_add(0x20), (0xFFFFE667));
                pc = 0x4FD785;
                continue;
            }
            0x4FD776 => {
                fl_a = eax; fl_b = 0x1999;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x4FD785; continue; }
                pc = 0x4FD77D;
                continue;
            }
            0x4FD77D => {
                self.m.w32(esp.wrapping_add(0x20), (0x1999));
                pc = 0x4FD785;
                continue;
            }
            0x4FD785 => {
                eax = ebx;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ecx = eax;
                eax = self.m.r32(esp.wrapping_add(0x5C));
                ecx = ecx ^ edx;
                fl_a = ecx; fl_b = 0;
                fl_a = ecx; fl_b = edx;
                ecx = ecx.wrapping_sub(edx);
                fl_c = (((ecx as i32) >> (16 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (0x10 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x1C), (ecx));
                if fl_a == 0 { pc = 0x4FD7B7; continue; }
                pc = 0x4FD7A0;
                continue;
            }
            0x4FD7A0 => {
                eax = self.m.r32(eax);
                eax = eax.wrapping_mul(ecx);
                self.m.w32(esp.wrapping_add(0x3C), (eax));
                let addo = 0x8000;
                eax = eax.wrapping_add(0x8000);
                fl_a = eax; fl_b = addo;
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x34), (eax));
                pc = 0x4FD7BD;
                continue;
            }
            0x4FD7B7 => {
                self.m.w32(esp.wrapping_add(0x34), (ecx));
                eax = ecx;
                pc = 0x4FD7BD;
                continue;
            }
            0x4FD7BD => {
                fl_a = eax; fl_b = 1;
                edx = self.m.r32(edi.wrapping_add(0x240));
                edx = self.m.r32(edx.wrapping_add(0x20));
                self.m.w32(esp.wrapping_add(0x48), (edx));
                self.m.w32(esp.wrapping_add(0x38), (0));
                self.m.w32(esp.wrapping_add(0x14), (1));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4FDAB7; continue; }
                pc = 0x4FD7E3;
                continue;
            }
            0x4FD7E3 => {
                ebx = self.m.r32(0x7739D0);
                self.m.w32(esp.wrapping_add(0x30), (0x10000));
                pc = 0x4FD7F7;
                continue;
            }
            0x4FD7F3 => {
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                pc = 0x4FD7F7;
                continue;
            }
            0x4FD7F7 => {
                eax = self.m.r32(esp.wrapping_add(0x30));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ecx as i32 as i64; if d == 0 { return Err(Gap::Insn(0x4FD7FC)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                ecx = eax;
                eax = self.m.r32(esp.wrapping_add(0x20));
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                ebp = eax;
                let addo = self.m.r32(0x7739CC);
                ebp = ebp.wrapping_add(self.m.r32(0x7739CC));
                fl_a = ebp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x4C), (ecx));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                ecx = ebp;
                fl_c = (((ecx as i32) >> (6 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (6 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                ecx = ecx & 0x3FF;
                fl_a = ecx; fl_b = 0;
                edx = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x6A1860));
                eax = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x6A1864));
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                self.m.w32(esp.wrapping_add(0x2C), (edx));
                edi = ebp;
                edi = edi & 0x3F;
                fl_a = edi; fl_b = 0;
                fl_c = ((edi as u64) >> (32 - 10)) as u32 & 1;
                edi = edi.wrapping_shl(0xA & 31);
                fl_a = edi; fl_b = 0;
                { let p = (eax as i32 as i64) * (edi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = self.m.r32(esp.wrapping_add(0x2C));
                eax = eax.wrapping_add(self.m.r32(esp.wrapping_add(0x2C)));
                fl_a = eax; fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x6A1C60));
                self.m.w32(esp.wrapping_add(0x28), (eax));
                eax = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x6A1C64));
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                self.m.w32(esp.wrapping_add(0x2C), (edx));
                { let p = (eax as i32 as i64) * (edi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                ecx = eax;
                let addo = self.m.r32(esp.wrapping_add(0x2C));
                ecx = ecx.wrapping_add(self.m.r32(esp.wrapping_add(0x2C)));
                fl_a = ecx; fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                fl_a = ebx & ebx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x24), (ecx));
                if fl_a == 0 { pc = 0x4FD93D; continue; }
                pc = 0x4FD880;
                continue;
            }
            0x4FD880 => {
                eax = self.m.r32(esi.wrapping_add(0xE4));
                edi = ebx.wrapping_mul(8);
                fl_a = edi; fl_b = ebx;
                edi = edi.wrapping_sub(ebx);
                let addo = edi;
                edi = edi.wrapping_add(edi);
                fl_a = edi; fl_b = addo;
                edx = 0;
                fl_a = 0; fl_b = 0;
                let addo = edi;
                edi = edi.wrapping_add(edi);
                fl_a = edi; fl_b = addo;
                fl_a = self.m.r32(eax.wrapping_add(ebx.wrapping_mul(8)).wrapping_sub(8)); fl_b = edx;
                edx = (edx & !0xFF) | ((((fl_a as i32) < (fl_b as i32)) as u32) & 0xFF);
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esp.wrapping_add(0x18)); fl_b = eax;
                eax = (eax & !0xFF) | ((((fl_a as i32) < (fl_b as i32)) as u32) & 0xFF);
                fl_a = edx; fl_b = eax;
                if fl_a == fl_b { pc = 0x4FD93D; continue; }
                pc = 0x4FD8AD;
                continue;
            }
            0x4FD8AD => {
                edx = self.m.r32(0x7739CC);
                eax = self.m.r32(edi.wrapping_add(0x7739C4));
                fl_a = edx; fl_b = eax;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x4FD8C5; continue; }
                pc = 0x4FD8BD;
                continue;
            }
            0x4FD8BD => {
                fl_a = ebp; fl_b = eax;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x4FD8C9; continue; }
                pc = 0x4FD8C1;
                continue;
            }
            0x4FD8C1 => {
                fl_a = edx; fl_b = eax;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4FD93D; continue; }
                pc = 0x4FD8C5;
                continue;
            }
            0x4FD8C5 => {
                fl_a = ebp; fl_b = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4FD93D; continue; }
                pc = 0x4FD8C9;
                continue;
            }
            0x4FD8C9 => {
                ecx = self.m.r32(esp.wrapping_add(0x54));
                edx = self.m.r32(ecx.wrapping_add(0x240));
                ecx = self.m.r32(edx.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 0x1F;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4FDACD; continue; }
                pc = 0x4FD8E3;
                continue;
            }
            0x4FD8E3 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FD8E8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_575670(&mut r) { self.gen_bt.push(0x4FD8E8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FD640, 0x4FD8E8);
                ebx = self.m.r32(0x7739C8);
                { let p = (eax as i32 as i64) * (ebx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = self.m.r32(edi.wrapping_add(0x7739DC));
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                eax = self.m.r32(edi.wrapping_add(0x7739C4));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FD90C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_575640(&mut r) { self.gen_bt.push(0x4FD90C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FD640, 0x4FD90C);
                { let p = (eax as i32 as i64) * (ebx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = self.m.r32(edi.wrapping_add(0x7739D8));
                eax = eax.wrapping_add(self.m.r32(edi.wrapping_add(0x7739D8)));
                fl_a = eax; fl_b = addo;
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x5C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FD92B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb9a0(&mut r) { self.gen_bt.push(0x4FD92B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FD640, 0x4FD92B);
                fl_a = eax & eax; fl_b = 0;
                ebx = self.m.r32(0x7739D0);
                if fl_a == 0 { pc = 0x4FDACD; continue; }
                pc = 0x4FD939;
                continue;
            }
            0x4FD939 => {
                ecx = self.m.r32(esp.wrapping_add(0x24));
                pc = 0x4FD93D;
                continue;
            }
            0x4FD93D => {
                edx = self.m.r32(esi.wrapping_add(0xD0));
                eax = ebx.wrapping_mul(8);
                fl_a = eax; fl_b = ebx;
                eax = eax.wrapping_sub(ebx);
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                edi = self.m.r32(eax.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x7739D8));
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                eax = self.m.r32(eax.wrapping_add(0x7739DC));
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                fl_a = ebx; fl_b = edx;
                self.m.w32(esp.wrapping_add(0x2C), (ebx));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4FD9C5; continue; }
                pc = 0x4FD968;
                continue;
            }
            0x4FD968 => {
                edx = self.m.r32(esp.wrapping_add(0x28));
                let addo = edx;
                edx = edx.wrapping_add(edx);
                fl_a = edx; fl_b = addo;
                let addo = ecx;
                ecx = ecx.wrapping_add(ecx);
                fl_a = ecx; fl_b = addo;
                let addo = edx;
                edx = edx.wrapping_add(edx);
                fl_a = edx; fl_b = addo;
                let addo = edx;
                edx = edx.wrapping_add(edx);
                fl_a = edx; fl_b = addo;
                let addo = ecx;
                ecx = ecx.wrapping_add(ecx);
                fl_a = ecx; fl_b = addo;
                let addo = ecx;
                ecx = ecx.wrapping_add(ecx);
                fl_a = ecx; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x40), (edx));
                self.m.w32(esp.wrapping_add(0x44), (ecx));
                pc = 0x4FD986;
                continue;
            }
            0x4FD982 => {
                eax = self.m.r32(esp.wrapping_add(0x2C));
                pc = 0x4FD986;
                continue;
            }
            0x4FD986 => {
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x44));
                eax = eax.wrapping_sub(self.m.r32(esp.wrapping_add(0x44)));
                let addo = self.m.r32(esp.wrapping_add(0x40));
                edi = edi.wrapping_add(self.m.r32(esp.wrapping_add(0x40)));
                fl_a = edi; fl_b = addo;
                ecx = self.m.r32(esp.wrapping_add(0x48));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x28));
                self.m.w32(esp.wrapping_add(0x2C), (eax));
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edi;
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FD9A7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4FD9A7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FD640, 0x4FD9A7);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x4FDB19; continue; }
                pc = 0x4FD9AF;
                continue;
            }
            0x4FD9AF => {
                eax = self.m.r32(esi.wrapping_add(0xD0));
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                fl_a = ebx; fl_b = eax;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4FD982; continue; }
                pc = 0x4FD9BF;
                continue;
            }
            0x4FD9BF => {
                ebx = self.m.r32(0x7739D0);
                pc = 0x4FD9C5;
                continue;
            }
            0x4FD9C5 => {
                eax = self.m.r32(esp.wrapping_add(0x28));
                ecx = ebx.wrapping_mul(8);
                fl_a = ecx; fl_b = ebx;
                ecx = ecx.wrapping_sub(ebx);
                ebx = self.m.r32(0x7739C8);
                { let p = (eax as i32 as i64) * (ebx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                edi = eax;
                eax = self.m.r32(esp.wrapping_add(0x24));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let p = (eax as i32 as i64) * (ebx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                let addo = ecx;
                ecx = ecx.wrapping_add(ecx);
                fl_a = ecx; fl_b = addo;
                let addo = self.m.r32(ecx.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x7739D8));
                edi = edi.wrapping_add(self.m.r32(ecx.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x7739D8)));
                fl_a = edi; fl_b = addo;
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = ecx;
                ecx = ecx.wrapping_add(ecx);
                fl_a = ecx; fl_b = addo;
                ecx = self.m.r32(ecx.wrapping_add(0x7739DC));
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                eax = self.m.r32(esi.wrapping_add(0xDC));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = self.m.r32(esi.wrapping_add(0x34));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x3C), (ecx));
                ecx = self.m.r32(esp.wrapping_add(0x64));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FDA1F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb9d0(&mut r) { self.gen_bt.push(0x4FDA1F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FD640, 0x4FDA1F);
                ecx = eax;
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x4FDBCB; continue; }
                pc = 0x4FDA29;
                continue;
            }
            0x4FDA29 => {
                ebx = self.m.r32(0x7739D0);
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a != 0 { pc = 0x4FDA3E; continue; }
                pc = 0x4FDA33;
                continue;
            }
            0x4FDA33 => {
                edx = self.m.r32(esi.wrapping_add(0xE4));
                self.m.w32(edx.wrapping_add(4), (ebp));
                pc = 0x4FDA58;
                continue;
            }
            0x4FDA3E => {
                ecx = self.m.r32(esi.wrapping_add(0xE4));
                eax = ebx.wrapping_mul(8);
                fl_a = eax; fl_b = ebx;
                eax = eax.wrapping_sub(ebx);
                fl_a = ebp; fl_b = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x7739C4));
                ebp = ebp.wrapping_sub(self.m.r32(eax.wrapping_mul(4).wrapping_add(0x7739C4)));
                self.m.w32(ecx.wrapping_add(ebx.wrapping_mul(8)).wrapping_add(4), (ebp));
                pc = 0x4FDA58;
                continue;
            }
            0x4FDA58 => {
                ecx = self.m.r32(esp.wrapping_add(0x10));
                eax = self.m.r32(esp.wrapping_add(0x24));
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = 0x10000;
                { let v = (self.m.r32(esp.wrapping_add(0x30)).wrapping_add(0x10000)); self.m.w32(esp.wrapping_add(0x30), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x30)); fl_b = addo;
                self.m.w32(esi.wrapping_add(0x90), (eax));
                eax = self.m.r32(esp.wrapping_add(0x28));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x94), (eax));
                eax = self.m.r32(esp.wrapping_add(0x4C));
                self.m.w32(esp.wrapping_add(0x38), (eax));
                eax = self.m.r32(esp.wrapping_add(0x14));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = self.m.r32(esp.wrapping_add(0x2C));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x34));
                self.m.w32(esi.wrapping_add(0x84), (edi));
                self.m.w32(esi.wrapping_add(0x88), (edx));
                self.m.w32(esp.wrapping_add(0x14), (eax));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x4FD7F3; continue; }
                pc = 0x4FDAB7;
                continue;
            }
            0x4FDAB7 => {
                edx = self.m.r32(esp.wrapping_add(0x58));
                self.m.w32(edx, (0));
                pc = 0x4FDAC1;
                continue;
            }
            0x4FDAC1 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x40;
                esp = esp.wrapping_add(0x40);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4FDACD => {
                ecx = self.m.r32(esi.wrapping_add(0xE4));
                eax = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(ecx.wrapping_add(ebx.wrapping_mul(8)).wrapping_add(4), (eax));
                edx = self.m.r32(esi.wrapping_add(0xE4));
                esi = self.m.r32(esp.wrapping_add(0x5C));
                self.m.w32(edx.wrapping_add(ebx.wrapping_mul(8)).wrapping_sub(8), (eax));
                fl_a = esi; fl_b = eax;
                pc = 0x4FDAE9;
                continue;
            }
            0x4FDAE9 => {
                if fl_a == fl_b { pc = 0x4FDAC1; continue; }
                pc = 0x4FDAEB;
                continue;
            }
            0x4FDAEB => {
                edx = self.m.r32(esp.wrapping_add(0x14));
                eax = self.m.r32(esp.wrapping_add(0x3C));
                ecx = edx;
                fl_c = ((ecx as u64) >> (32 - 16)) as u32 & 1;
                ecx = ecx.wrapping_shl(0x10 & 31);
                fl_a = ecx; fl_b = 0;
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                let addo = 0x10000;
                eax = eax.wrapping_add(0x10000);
                fl_a = eax; fl_b = addo;
                fl_a = ecx; fl_b = edx;
                ecx = ecx.wrapping_sub(edx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ecx as i32 as i64; if d == 0 { return Err(Gap::Insn(0x4FDB09)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                self.m.w32(esi, (eax));
                eax = 0;
                fl_a = 0; fl_b = 0;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x40;
                esp = esp.wrapping_add(0x40);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4FDB19 => {
                edi = self.m.r32(esp.wrapping_add(0x54));
                edx = self.m.r32(edi.wrapping_add(0x240));
                eax = self.m.r32(edx.wrapping_add(0x24));
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = 0x6B;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4FDB9C; continue; }
                pc = 0x4FDB2F;
                continue;
            }
            0x4FDB2F => {
                ecx = self.m.r32(0x7739D0);
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x4FDB3D; continue; }
                pc = 0x4FDB39;
                continue;
            }
            0x4FDB39 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x4FDB4D;
                continue;
            }
            0x4FDB3D => {
                edx = ecx.wrapping_mul(8);
                fl_a = edx; fl_b = ecx;
                edx = edx.wrapping_sub(ecx);
                edx = self.m.r32(edx.wrapping_mul(4).wrapping_add(0x7739C4));
                pc = 0x4FDB4D;
                continue;
            }
            0x4FDB4D => {
                eax = self.m.r32(esi.wrapping_add(0xE4));
                fl_a = ebp; fl_b = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(8)).wrapping_add(4));
                ebp = ebp.wrapping_sub(self.m.r32(eax.wrapping_add(ecx.wrapping_mul(8)).wrapping_add(4)));
                fl_a = ebp; fl_b = edx;
                ebp = ebp.wrapping_sub(edx);
                self.m.w32(eax.wrapping_add(ebx.wrapping_mul(8)), (ebp));
                eax = self.m.r32(esi.wrapping_add(0xE4));
                fl_a = self.m.r32(eax.wrapping_add(ebx.wrapping_mul(8))); fl_b = 0;
                eax = eax.wrapping_add(ebx.wrapping_mul(8));
                if fl_a != fl_b { pc = 0x4FDBA9; continue; }
                pc = 0x4FDB6B;
                continue;
            }
            0x4FDB6B => {
                ecx = self.m.r32(edi.wrapping_add(0x240));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                ecx = self.m.r32(edx.wrapping_add(0xD778));
                fl_a = ecx; fl_b = 0xA8;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4FDBA9; continue; }
                pc = 0x4FDB82;
                continue;
            }
            0x4FDB82 => {
                fl_a = ecx; fl_b = 0x150;
                ecx = self.m.r32(esp.wrapping_add(0x18));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4FDB95; continue; }
                pc = 0x4FDB8E;
                continue;
            }
            0x4FDB8E => {
                fl_c = ((ecx as u64) >> (32 - 16)) as u32 & 1;
                ecx = ecx.wrapping_shl(0x10 & 31);
                fl_a = ecx; fl_b = 0;
                self.m.w32(eax, (ecx));
                pc = 0x4FDBA9;
                continue;
            }
            0x4FDB95 => {
                fl_c = (((ecx as i32) >> (16 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (0x10 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                self.m.w32(eax, (ecx));
                pc = 0x4FDBA9;
                continue;
            }
            0x4FDB9C => {
                eax = self.m.r32(esi.wrapping_add(0xE4));
                ecx = self.m.r32(esp.wrapping_add(0x18));
                self.m.w32(eax.wrapping_add(ebx.wrapping_mul(8)), (ecx));
                pc = 0x4FDBA9;
                continue;
            }
            0x4FDBA9 => {
                esi = self.m.r32(esp.wrapping_add(0x58));
                ecx = self.m.r32(esi);
                eax = ecx;
                { let p = (eax as i32 as i64) * (self.m.r32(esp.wrapping_add(0x38)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                self.m.w32(esi, (ecx));
                esi = self.m.r32(esp.wrapping_add(0x5C));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                pc = 0x4FDAE9;
                continue;
            }
            0x4FDBCB => {
                edi = self.m.r32(esp.wrapping_add(0x58));
                esi = self.m.r32(edi);
                eax = esi;
                { let p = (eax as i32 as i64) * (self.m.r32(esp.wrapping_add(0x38)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_a = esi; fl_b = eax;
                esi = esi.wrapping_sub(eax);
                self.m.w32(edi, (esi));
                edi = self.m.r32(esp.wrapping_add(0x5C));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x4FDC0C; continue; }
                pc = 0x4FDBEA;
                continue;
            }
            0x4FDBEA => {
                edx = self.m.r32(esp.wrapping_add(0x14));
                eax = self.m.r32(esp.wrapping_add(0x3C));
                esi = edx;
                fl_c = ((esi as u64) >> (32 - 16)) as u32 & 1;
                esi = esi.wrapping_shl(0x10 & 31);
                fl_a = esi; fl_b = 0;
                fl_a = eax; fl_b = esi;
                eax = eax.wrapping_sub(esi);
                esi = self.m.r32(esp.wrapping_add(0x1C));
                let addo = 0x10000;
                eax = eax.wrapping_add(0x10000);
                fl_a = eax; fl_b = addo;
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = esi as i32 as i64; if d == 0 { return Err(Gap::Insn(0x4FDC08)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                self.m.w32(edi, (eax));
                pc = 0x4FDC0C;
                continue;
            }
            0x4FDC0C => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = ecx;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x40;
                esp = esp.wrapping_add(0x40);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4fdc20 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4fdc20(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FDC20, 0);
        let mut pc = 0x4FDC20u32;
        loop {
            match pc {
            0x4FDC20 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x420; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(4), (0));
                self.m.w32(esi.wrapping_add(8), (0));
                self.m.w32(esi, (0x100));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FDC42);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x4FDC42); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FDC20, 0x4FDC42);
                { let v = 0x400; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FDC51);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x4FDC51); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FDC20, 0x4FDC51);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                self.m.w32(esi.wrapping_add(0xC), (edi));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

    /// WA 0x4fdc60 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4fdc60(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FDC60, 0);
        let mut pc = 0x4FDC60u32;
        loop {
            match pc {
            0x4FDC60 => {
                eax = self.m.r32(ecx.wrapping_add(0xC));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FDC69);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x4FDC69); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FDC60, 0x4FDC69);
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

    /// WA 0x4fdc70 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4fdc70(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FDC70, 0);
        let mut pc = 0x4FDC70u32;
        loop {
            match pc {
            0x4FDC70 => {
                eax = self.m.r32(esi);
                fl_a = self.m.r32(esi.wrapping_add(8)); fl_b = eax;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4FDCC1; continue; }
                pc = 0x4FDC77;
                continue;
            }
            0x4FDC77 => {
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = eax.wrapping_mul(4);
                self.m.w32(esi, (eax));
                eax = ebx.wrapping_add(3);
                eax = eax & 0xFFFFFFFC;
                fl_a = eax; fl_b = 0;
                let addo = 0x20;
                eax = eax.wrapping_add(0x20);
                fl_a = eax; fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FDC93);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x4FDC93); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FDC70, 0x4FDC93);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FDC9E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x4FDC9E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FDC70, 0x4FDC9E);
                ecx = self.m.r32(esi.wrapping_add(8));
                edx = self.m.r32(esi.wrapping_add(0xC));
                let addo = ecx;
                ecx = ecx.wrapping_add(ecx);
                fl_a = ecx; fl_b = addo;
                let addo = ecx;
                ecx = ecx.wrapping_add(ecx);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FDCB0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x4FDCB0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FDC70, 0x4FDCB0);
                eax = self.m.r32(esi.wrapping_add(0xC));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FDCB9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x4FDCB9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FDC70, 0x4FDCB9);
                let addo = 0x20;
                esp = esp.wrapping_add(0x20);
                fl_a = esp; fl_b = addo;
                self.m.w32(esi.wrapping_add(0xC), (edi));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x4FDCC1;
                continue;
            }
            0x4FDCC1 => {
                ecx = self.m.r32(esi.wrapping_add(8));
                eax = self.m.r32(esp.wrapping_add(4));
                edx = self.m.r32(esi.wrapping_add(0xC));
                self.m.w32(edx.wrapping_add(ecx.wrapping_mul(4)), (eax));
                eax = 1;
                let addo = eax;
                { let v = (self.m.r32(esi.wrapping_add(8)).wrapping_add(eax)); self.m.w32(esi.wrapping_add(8), v); }
                fl_a = self.m.r32(esi.wrapping_add(8)); fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4fdce0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4fdce0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FDCE0, 0);
        let mut pc = 0x4FDCE0u32;
        loop {
            match pc {
            0x4FDCE0 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ecx.wrapping_add(8)); fl_b = eax;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x4FDCFF; continue; }
                pc = 0x4FDCE8;
                continue;
            }
            0x4FDCE8 => {
                esi = self.m.r32(ecx.wrapping_add(0xC));
                edx = esi;
                pc = 0x4FDCF0;
                continue;
            }
            0x4FDCF0 => {
                fl_a = self.m.r32(edx); fl_b = edi;
                if fl_a == fl_b { pc = 0x4FDD03; continue; }
                pc = 0x4FDCF4;
                continue;
            }
            0x4FDCF4 => {
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = 4;
                edx = edx.wrapping_add(4);
                fl_a = edx; fl_b = addo;
                fl_a = eax; fl_b = self.m.r32(ecx.wrapping_add(8));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4FDCF0; continue; }
                pc = 0x4FDCFF;
                continue;
            }
            0x4FDCFF => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4FDD03 => {
                self.m.w32(esi.wrapping_add(eax.wrapping_mul(4)), (0));
                self.m.w32(ecx.wrapping_add(4), (1));
                eax = 1;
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

    /// WA 0x4fdd20 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4fdd20(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FDD20, 0);
        let mut pc = 0x4FDD20u32;
        loop {
            match pc {
            0x4FDD20 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(edx.wrapping_add(8));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x4FDD28;
                continue;
            }
            0x4FDD28 => {
                fl_a = ecx; fl_b = esi;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4FDD59; continue; }
                pc = 0x4FDD2C;
                continue;
            }
            0x4FDD2C => {
                eax = self.m.r32(edx.wrapping_add(0xC));
                eax = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(4)));
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x4FDD28; continue; }
                pc = 0x4FDD39;
                continue;
            }
            0x4FDD39 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0xC));
                edi = self.m.r32(edi);
                pc = 0x4FDD40;
                continue;
            }
            0x4FDD40 => {
                fl_a = edi; fl_b = eax;
                if fl_a == fl_b { pc = 0x4FDD70; continue; }
                pc = 0x4FDD44;
                continue;
            }
            0x4FDD44 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x4FDD46;
                continue;
            }
            0x4FDD46 => {
                fl_a = ecx; fl_b = esi;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4FDD64; continue; }
                pc = 0x4FDD4A;
                continue;
            }
            0x4FDD4A => {
                eax = self.m.r32(edx.wrapping_add(0xC));
                eax = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(4)));
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x4FDD46; continue; }
                pc = 0x4FDD57;
                continue;
            }
            0x4FDD57 => {
                pc = 0x4FDD40;
                continue;
            }
            0x4FDD59 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x4FDD39; continue; }
                pc = 0x4FDD5D;
                continue;
            }
            0x4FDD5D => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4FDD64 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x4FDD40; continue; }
                pc = 0x4FDD68;
                continue;
            }
            0x4FDD68 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4FDD70 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = ecx.wrapping_sub(1);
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

    /// WA 0x4fdd80 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4fdd80(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FDD80, 0);
        let mut pc = 0x4FDD80u32;
        loop {
            match pc {
            0x4FDD80 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0xC));
                fl_a = self.m.r32(esi.wrapping_add(8)); fl_b = ebp;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x4FDDF5; continue; }
                pc = 0x4FDD8A;
                continue;
            }
            0x4FDD8A => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x4FDD90;
                continue;
            }
            0x4FDD90 => {
                eax = self.m.r32(esi);
                fl_a = self.m.r32(esi.wrapping_add(8)); fl_b = eax;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4FDDDD; continue; }
                pc = 0x4FDD97;
                continue;
            }
            0x4FDD97 => {
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                ebx = eax.wrapping_mul(4);
                self.m.w32(esi, (eax));
                eax = ebx.wrapping_add(3);
                eax = eax & 0xFFFFFFFC;
                fl_a = eax; fl_b = 0;
                let addo = 0x20;
                eax = eax.wrapping_add(0x20);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FDDB1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x4FDDB1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FDD80, 0x4FDDB1);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FDDBC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x4FDDBC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FDD80, 0x4FDDBC);
                ecx = self.m.r32(esi.wrapping_add(8));
                edx = self.m.r32(esi.wrapping_add(0xC));
                let addo = ecx;
                ecx = ecx.wrapping_add(ecx);
                fl_a = ecx; fl_b = addo;
                let addo = ecx;
                ecx = ecx.wrapping_add(ecx);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FDDCE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x4FDDCE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FDD80, 0x4FDDCE);
                eax = self.m.r32(esi.wrapping_add(0xC));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FDDD7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x4FDDD7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FDD80, 0x4FDDD7);
                let addo = 0x20;
                esp = esp.wrapping_add(0x20);
                fl_a = esp; fl_b = addo;
                self.m.w32(esi.wrapping_add(0xC), (edi));
                pc = 0x4FDDDD;
                continue;
            }
            0x4FDDDD => {
                ecx = self.m.r32(esi.wrapping_add(8));
                edx = self.m.r32(esi.wrapping_add(0xC));
                self.m.w32(edx.wrapping_add(ecx.wrapping_mul(4)), (0));
                let addo = 1;
                { let v = (self.m.r32(esi.wrapping_add(8)).wrapping_add(1)); self.m.w32(esi.wrapping_add(8), v); }
                fl_a = self.m.r32(esi.wrapping_add(8)); fl_b = addo;
                fl_a = self.m.r32(esi.wrapping_add(8)); fl_b = ebp;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x4FDD90; continue; }
                pc = 0x4FDDF3;
                continue;
            }
            0x4FDDF3 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x4FDDF5;
                continue;
            }
            0x4FDDF5 => {
                eax = self.m.r32(esi.wrapping_add(0xC));
                fl_a = self.m.r32(eax.wrapping_add(ebp.wrapping_mul(4))); fl_b = 0;
                eax = eax.wrapping_add(ebp.wrapping_mul(4));
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a == fl_b { pc = 0x4FDE07; continue; }
                pc = 0x4FDE02;
                continue;
            }
            0x4FDE02 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4FDE07 => {
                ecx = self.m.r32(esp.wrapping_add(4));
                edx = self.m.r32(ecx);
                self.m.w32(eax, (edx));
                eax = 1;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4fde20 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4fde20(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FDE20, 0);
        let mut pc = 0x4FDE20u32;
        loop {
            match pc {
            0x4FDE20 => {
                fl_a = self.m.r32(esi.wrapping_add(0x34)) & 0x400000; fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0xC));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == 0 { pc = 0x4FDEEF; continue; }
                pc = 0x4FDE34;
                continue;
            }
            0x4FDE34 => {
                eax = (((self.m.r16(esi.wrapping_add(0x8A)) as u32) as u16 as i16 as i32) as u32);
                edi = self.m.r32(ebp.wrapping_add(0x228));
                fl_a = eax; fl_b = edi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x4FDEEF; continue; }
                pc = 0x4FDE49;
                continue;
            }
            0x4FDE49 => {
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = 0;
                if fl_a != fl_b { pc = 0x4FDEF7; continue; }
                pc = 0x4FDE54;
                continue;
            }
            0x4FDE54 => {
                eax = self.m.r32(esi.wrapping_add(0x94));
                ebx = self.m.r32(esi.wrapping_add(0x90));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ecx = eax;
                ecx = ecx ^ edx;
                fl_a = ecx; fl_b = 0;
                fl_a = ecx; fl_b = edx;
                ecx = ecx.wrapping_sub(edx);
                eax = ebx;
                { let p = (eax as i32 as i64) * (self.m.r32(esi.wrapping_add(0xA8)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = ecx.wrapping_add(ecx.wrapping_mul(2));
                fl_a = eax; fl_b = edx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x4FDEF7; continue; }
                pc = 0x4FDE82;
                continue;
            }
            0x4FDE82 => {
                fl_a = ecx; fl_b = 0x80000;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4FDEF7; continue; }
                pc = 0x4FDE8A;
                continue;
            }
            0x4FDE8A => {
                eax = ebx;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = eax; fl_b = 0x60000;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x4FDEF7; continue; }
                pc = 0x4FDE98;
                continue;
            }
            0x4FDE98 => {
                eax = self.m.r32(esi.wrapping_add(0x84));
                fl_c = ((edi as u64) >> (32 - 16)) as u32 & 1;
                edi = edi.wrapping_shl(0x10 & 31);
                fl_a = edi; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FDEAB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb9a0(&mut r) { self.gen_bt.push(0x4FDEAB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FDE20, 0x4FDEAB);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x4FDEF7; continue; }
                pc = 0x4FDEAF;
                continue;
            }
            0x4FDEAF => {
                eax = self.m.r32(esi.wrapping_add(0x90));
                ecx = self.m.r32(ebp.wrapping_add(0x228));
                edx = 0xCCCC;
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x90), (eax));
                eax = self.m.r32(esi.wrapping_add(0x94));
                fl_c = ((ecx as u64) >> (32 - 16)) as u32 & 1;
                ecx = ecx.wrapping_shl(0x10 & 31);
                fl_a = ecx; fl_b = 0;
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = self.m.r32(esi);
                self.m.w32(esi.wrapping_add(0x88), (ecx));
                self.m.w32(esi.wrapping_add(0x94), (eax));
                eax = self.m.r32(edx.wrapping_add(0x34));
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FDEEF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4FDEEF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FDE20, 0x4FDEEF);
                pc = 0x4FDEEF;
                continue;
            }
            0x4FDEEF => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4FDEF7 => {
                ecx = self.m.r32(esi.wrapping_add(0x54));
                eax = self.m.r32(esi.wrapping_add(0x90));
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x90), (eax));
                eax = self.m.r32(esi.wrapping_add(0x94));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = 0x4CCC;
                eax = eax.wrapping_add(0x4CCC);
                fl_a = eax; fl_b = addo;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(esi.wrapping_add(0x94), (eax));
                eax = 1;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                self.m.w32(esi.wrapping_add(0xB0), (eax));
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

    /// WA 0x4fdf40 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4fdf40(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FDF40, 0);
        let mut pc = 0x4FDF40u32;
        loop {
            match pc {
            0x4FDF40 => {
                eax = (((self.m.r16(ecx.wrapping_add(0x8A)) as u32) as u16 as i16 as i32) as u32);
                fl_a = eax; fl_b = self.m.r32(edx.wrapping_add(0x228));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if (fl_a as i32) > (fl_b as i32) { pc = 0x4FDF54; continue; }
                pc = 0x4FDF50;
                continue;
            }
            0x4FDF50 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4FDF54 => {
                esi = self.m.r32(ecx.wrapping_add(0x54));
                eax = self.m.r32(ecx.wrapping_add(0x90));
                { let p = (eax as i32 as i64) * (esi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                self.m.w32(ecx.wrapping_add(0x90), (eax));
                eax = self.m.r32(ecx.wrapping_add(0x94));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let p = (eax as i32 as i64) * (esi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = 0x4CCC;
                eax = eax.wrapping_add(0x4CCC);
                fl_a = eax; fl_b = addo;
                self.m.w32(ecx.wrapping_add(0x94), (eax));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = 1;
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

    /// WA 0x4fdf90 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4fdf90(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FDF90, 0);
        let mut pc = 0x4FDF90u32;
        loop {
            match pc {
            0x4FDF90 => {
                eax = ecx;
                fl_c = ((eax as u64) >> (32 - 4)) as u32 & 1;
                eax = eax.wrapping_shl(4 & 31);
                fl_a = eax; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                eax = eax & 0x800000FF;
                fl_a = eax; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if (fl_a as i32) >= 0 { pc = 0x4FDFA8; continue; }
                pc = 0x4FDFA1;
                continue;
            }
            0x4FDFA1 => {
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                eax = eax | 0xFFFFFF00;
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                pc = 0x4FDFA8;
                continue;
            }
            0x4FDFA8 => {
                esi = self.m.r32(esp.wrapping_add(8));
                esi = self.m.r32(esi.wrapping_add(0x24));
                eax = self.m.r32(esi.wrapping_add(eax.wrapping_mul(4)));
                fl_a = eax & eax; fl_b = 0;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a == 0 { pc = 0x4FDFC7; continue; }
                pc = 0x4FDFB7;
                continue;
            }
            0x4FDFB7 => {
                fl_a = self.m.r32(eax.wrapping_add(4)); fl_b = edx;
                if fl_a != fl_b { pc = 0x4FDFC1; continue; }
                pc = 0x4FDFBC;
                continue;
            }
            0x4FDFBC => {
                fl_a = self.m.r32(eax.wrapping_add(8)); fl_b = ecx;
                if fl_a == fl_b { pc = 0x4FDFCC; continue; }
                pc = 0x4FDFC1;
                continue;
            }
            0x4FDFC1 => {
                eax = self.m.r32(eax);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x4FDFB7; continue; }
                pc = 0x4FDFC7;
                continue;
            }
            0x4FDFC7 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4FDFCC => {
                eax = self.m.r32(eax.wrapping_add(0xC));
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4fdfe0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4fdfe0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FDFE0, 0);
        let mut pc = 0x4FDFE0u32;
        loop {
            match pc {
            0x4FDFE0 => {
                edx = self.m.r32(esp.wrapping_add(8));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0xC));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                esi = edi.wrapping_add(0xE8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FDFFA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546e20(&mut r) { self.gen_bt.push(0x4FDFFA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FDFE0, 0x4FDFFA);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x4FE04E; continue; }
                pc = 0x4FDFFE;
                continue;
            }
            0x4FDFFE => {
                edx = self.m.r32(edi.wrapping_add(0x2C));
                eax = self.m.r32(edx.wrapping_add(0x8140));
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                ecx = eax.wrapping_add(eax.wrapping_mul(8));
                let addo = ecx;
                ecx = ecx.wrapping_add(ecx);
                fl_a = ecx; fl_b = addo;
                let addo = ecx;
                ecx = ecx.wrapping_add(ecx);
                fl_a = ecx; fl_b = addo;
                self.m.w8(ecx.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x7F14), (1) as u8);
                edx = eax.wrapping_add(eax.wrapping_mul(8)).wrapping_add(0x1FC8);
                eax = self.m.r32(edi.wrapping_add(0x2C));
                self.m.w32(eax.wrapping_add(edx.wrapping_mul(4)), (esi));
                edx = self.m.r32(edi.wrapping_add(0x2C));
                eax = edx.wrapping_add(ecx.wrapping_mul(1));
                edx = self.m.r32(esi);
                edx = self.m.r32(edx);
                ecx = eax.wrapping_add(0x7F1C);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x7F18;
                eax = eax.wrapping_add(0x7F18);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FE041);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4FE041); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FDFE0, 0x4FE041);
                let addo = 1;
                { let v = (self.m.r32(esi.wrapping_add(0xC)).wrapping_add(1)); self.m.w32(esi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = addo;
                eax = 1;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4FE04E => {
                eax = 0;
                fl_a = 0; fl_b = 0;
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

    /// WA 0x4fe060 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4fe060(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FE060, 0);
        let mut pc = 0x4FE060u32;
        loop {
            match pc {
            0x4FE060 => {
                eax = self.m.r32(esp.wrapping_add(4));
                self.m.w32(ecx.wrapping_add(0x44), (eax));
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4fe070 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4fe070(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FE070, 0);
        let mut pc = 0x4FE070u32;
        loop {
            match pc {
            0x4FE070 => {
                ecx = self.m.r32(esi.wrapping_add(0x34));
                edx = self.m.r32(esi.wrapping_add(0xDC));
                eax = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(eax.wrapping_add(0x528));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(8));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FE092);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb9d0(&mut r) { self.gen_bt.push(0x4FE092); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FE070, 0x4FE092);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x4FE09C; continue; }
                pc = 0x4FE096;
                continue;
            }
            0x4FE096 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4FE09C => {
                fl_a = self.m.r32(esi.wrapping_add(0xAC)); fl_b = 0;
                self.m.w32(esi.wrapping_add(0x84), (ebx));
                self.m.w32(esi.wrapping_add(0x88), (edi));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x4FE0BB; continue; }
                pc = 0x4FE0B1;
                continue;
            }
            0x4FE0B1 => {
                self.m.w32(esi.wrapping_add(0xAC), (0));
                pc = 0x4FE0BB;
                continue;
            }
            0x4FE0BB => {
                eax = 1;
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

    /// WA 0x4fe0d0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4fe0d0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FE0D0, 0);
        let mut pc = 0x4FE0D0u32;
        loop {
            match pc {
            0x4FE0D0 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(eax.wrapping_add(0x528));
                ecx = self.m.r32(eax.wrapping_add(0x240));
                edx = self.m.r32(esi.wrapping_add(0x34));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(8));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(ecx.wrapping_add(ebx.wrapping_mul(4)).wrapping_add(0x464));
                ecx = self.m.r32(esi.wrapping_add(0x88));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esi.wrapping_add(0x84));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FE106);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb9d0(&mut r) { self.gen_bt.push(0x4FE106); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FE0D0, 0x4FE106);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x4FE111; continue; }
                pc = 0x4FE10A;
                continue;
            }
            0x4FE10A => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4FE111 => {
                self.m.w32(esi.wrapping_add(0xDC), (edi));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(esi.wrapping_add(0x38), (ebx));
                eax = 1;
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

    /// WA 0x4fe130 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4fe130(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FE130, 0);
        let mut pc = 0x4FE130u32;
        loop {
            match pc {
            0x4FE130 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60B728; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esp; fl_b = 0x410;
                esp = esp.wrapping_sub(0x410);
                eax = self.m.r32(esp.wrapping_add(0x424));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x424));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 6; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FE168);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fed50(&mut r) { self.gen_bt.push(0x4FE168); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FE130, 0x4FE168);
                esi = self.m.r32(esp.wrapping_add(0x43C));
                ebp = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x428), (ebp));
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                let addo = 0x4628;
                eax = eax.wrapping_add(0x4628);
                fl_a = eax; fl_b = addo;
                self.m.w32(ebx, (0x664198));
                let addo = 2;
                { let v = (self.m.r32(eax.wrapping_add(0x2C7C)).wrapping_add(2)); self.m.w32(eax.wrapping_add(0x2C7C), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x2C7C)); fl_b = addo;
                eax = self.m.r32(esi);
                fl_a = eax; fl_b = ebp;
                self.m.w32(ebx.wrapping_add(0x20), (0xC));
                if fl_a == fl_b { pc = 0x4FE1C3; continue; }
                pc = 0x4FE19A;
                continue;
            }
            0x4FE19A => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0;
                fl_a = 0; fl_b = 0;
                edx = ebp.wrapping_add(0x14);
                self.m.w32(esp.wrapping_add(0x18), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FE1A9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x4FE1A9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FE130, 0x4FE1A9);
                fl_a = eax; fl_b = ebp;
                if fl_a == fl_b { pc = 0x4FE1C3; continue; }
                pc = 0x4FE1AD;
                continue;
            }
            0x4FE1AD => {
                edx = self.m.r32(eax);
                edx = self.m.r32(edx.wrapping_add(8));
                ecx = esp.wrapping_add(0x14);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x408; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x4C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FE1C3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4FE1C3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FE130, 0x4FE1C3);
                pc = 0x4FE1C3;
                continue;
            }
            0x4FE1C3 => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x3600));
                let addo = 0x600;
                eax = eax.wrapping_add(0x600);
                fl_a = eax; fl_b = addo;
                fl_a = ecx; fl_b = ebp;
                if fl_a != fl_b { pc = 0x4FE1DA; continue; }
                pc = 0x4FE1D5;
                continue;
            }
            0x4FE1D5 => {
                ecx = ecx | 0xFFFFFFFF;
                fl_a = ecx; fl_b = 0;
                pc = 0x4FE207;
                continue;
            }
            0x4FE1DA => {
                edx = self.m.r32(eax.wrapping_add(0x3004));
                let addo = 0xFFFFFFFF;
                ecx = ecx.wrapping_add(0xFFFFFFFF);
                fl_a = ecx; fl_b = addo;
                self.m.w32(eax.wrapping_add(0x3000), (ecx));
                ecx = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(4)));
                self.m.w32(eax.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0x2000), (edx));
                edx = self.m.r32(eax.wrapping_add(0x3004));
                self.m.w32(eax.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x1000), (ecx));
                let addo = 1;
                { let v = (self.m.r32(eax.wrapping_add(0x3004)).wrapping_add(1)); self.m.w32(eax.wrapping_add(0x3004), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x3004)); fl_b = addo;
                pc = 0x4FE207;
                continue;
            }
            0x4FE207 => {
                eax = self.m.r32(esp.wrapping_add(0x438));
                self.m.w32(ebx.wrapping_add(0xFC), (ecx));
                edi = ebx.wrapping_add(0x100);
                ecx = 0xB;
                { let n = ecx.wrapping_mul(4); if edi != esi && edi.wrapping_sub(esi) < n { while ecx != 0 { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); ecx -= 1; } } else { self.m.copy(edi, esi, n); esi = esi.wrapping_add(n); edi = edi.wrapping_add(n); ecx = 0; } }
                ecx = self.m.r32(eax);
                eax = self.m.r32(esp.wrapping_add(0x43C));
                edx = self.m.r32(eax.wrapping_add(0x10));
                eax = self.m.r32(eax.wrapping_add(0x14));
                edi = self.m.r32(ebx.wrapping_add(0x10C));
                self.m.w32(ebx.wrapping_add(0x12C), (ecx));
                ecx = self.m.r32(ebx.wrapping_add(0x108));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ebx;
                self.m.w32(ebx.wrapping_add(0x144), (ebp));
                self.m.w32(ebx.wrapping_add(0x134), (ebp));
                self.m.w32(ebx.wrapping_add(0x138), (ebp));
                self.m.w32(ebx.wrapping_add(0x13C), (ebp));
                self.m.w32(ebx.wrapping_add(0x130), (ebp));
                self.m.w32(ebx.wrapping_add(0x140), (ebp));
                self.m.w32(ebx.wrapping_add(0x34), (ebp));
                self.m.w32(ebx.wrapping_add(0x4C), (0x10000));
                self.m.w32(ebx.wrapping_add(0x90), (edx));
                self.m.w32(ebx.wrapping_add(0x94), (eax));
                self.m.w32(ebx.wrapping_add(0x6C), (ebp));
                self.m.w32(ebx.wrapping_add(0x70), (ebp));
                self.m.w32(ebx.wrapping_add(0x5C), (ebp));
                self.m.w32(ebx.wrapping_add(0x60), (ebp));
                self.m.w32(ebx.wrapping_add(0x40), (ebp));
                self.m.w32(ebx.wrapping_add(0x3C), (1));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FE29A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fe070(&mut r) { self.gen_bt.push(0x4FE29A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FE130, 0x4FE29A);
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                eax = self.m.r32(edx.wrapping_add(0x24));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = 0xFFFFFFFF;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = (ecx & !0xFF) | ((((fl_a as i32) < (fl_b as i32)) as u32) & 0xFF);
                fl_a = ecx; fl_b = 1;
                ecx = ecx.wrapping_sub(1);
                ecx = ecx & 0xFFFFE000;
                fl_a = ecx; fl_b = 0;
                let addo = 0xFFFFFFFF;
                ecx = ecx.wrapping_add(0xFFFFFFFF);
                fl_a = ecx; fl_b = addo;
                self.m.w32(ebx.wrapping_add(0x34), (ecx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FE2C1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fe310(&mut r) { self.gen_bt.push(0x4FE2C1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FE130, 0x4FE2C1);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x4FE2D0; continue; }
                pc = 0x4FE2C5;
                continue;
            }
            0x4FE2C5 => {
                edx = self.m.r32(ebx);
                eax = self.m.r32(edx.wrapping_add(4));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FE2D0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4FE2D0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FE130, 0x4FE2D0);
                pc = 0x4FE2D0;
                continue;
            }
            0x4FE2D0 => {
                ecx = self.m.r32(esp.wrapping_add(0x420));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = ebx;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x41C;
                esp = esp.wrapping_add(0x41C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4fe2f0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4fe2f0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FE2F0, 0);
        let mut pc = 0x4FE2F0u32;
        loop {
            match pc {
            0x4FE2F0 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FE2F8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fe590(&mut r) { self.gen_bt.push(0x4FE2F8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FE2F0, 0x4FE2F8);
                fl_a = (((self.m.r8(esp.wrapping_add(8)) as u32) & 1) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x4FE308; continue; }
                pc = 0x4FE2FF;
                continue;
            }
            0x4FE2FF => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FE305);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x4FE305); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FE2F0, 0x4FE305);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x4FE308;
                continue;
            }
            0x4FE308 => {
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

    /// WA 0x4fe310 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4fe310(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FE310, 0);
        let mut pc = 0x4FE310u32;
        loop {
            match pc {
            0x4FE310 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(8));
                eax = self.m.r32(ebx.wrapping_add(0x88));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(ebx.wrapping_add(0x84));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ebx.wrapping_add(0x90));
                fl_a = esi & esi; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(ebx.wrapping_add(0x94));
                self.m.w32(esp.wrapping_add(0x14), (eax));
                if fl_a != 0 { pc = 0x4FE33C; continue; }
                pc = 0x4FE338;
                continue;
            }
            0x4FE338 => {
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x4FE349; continue; }
                pc = 0x4FE33C;
                continue;
            }
            0x4FE33C => {
                fl_a = 0; fl_b = edi;
                edi = 0u32.wrapping_sub(edi);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FE343);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_575730(&mut r) { self.gen_bt.push(0x4FE343); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FE310, 0x4FE343);
                self.m.w32(ebx.wrapping_add(0x134), (eax));
                pc = 0x4FE349;
                continue;
            }
            0x4FE349 => {
                ecx = self.m.r32(esp.wrapping_add(0x14));
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                self.m.w16(ebx.wrapping_add(0x136), (0) as u16);
                esi = self.m.r32(ebx.wrapping_add(0x134));
                eax = self.m.r32(edx.wrapping_add(0x528));
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = ((esi as u64) >> (32 - 5)) as u32 & 1;
                esi = esi.wrapping_shl(5 & 31);
                fl_a = esi; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = (((esi as i32) >> (16 - 1)) as u32) & 1;
                esi = (((esi as i32) >> (0x10 & 31)) as u32);
                fl_a = esi; fl_b = 0;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0xA;
                esi = esi.wrapping_add(0xA);
                fl_a = esi; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FE37A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb890(&mut r) { self.gen_bt.push(0x4FE37A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FE310, 0x4FE37A);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x4FE3A8; continue; }
                pc = 0x4FE37E;
                continue;
            }
            0x4FE37E => {
                ecx = self.m.r32(ebx.wrapping_add(0x100));
                fl_c = ((ecx as u64) >> (32 - 4)) as u32 & 1;
                ecx = ecx.wrapping_shl(4 & 31);
                fl_a = ecx; fl_b = 0;
                let addo = self.m.r32(ebx.wrapping_add(0x104));
                ecx = ecx.wrapping_add(self.m.r32(ebx.wrapping_add(0x104)));
                fl_a = ecx; fl_b = addo;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = 2;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FE398);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x4FE398); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FE310, 0x4FE398);
                pc = 0x4FE398;
                continue;
            }
            0x4FE398 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FE39F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fe750(&mut r) { self.gen_bt.push(0x4FE39F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FE310, 0x4FE39F);
                eax = 0;
                fl_a = 0; fl_b = 0;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4FE3A8 => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                eax = self.m.r32(eax.wrapping_add(0x528));
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 0x14;
                edx = (edx & !0xFF) | ((((fl_a as i32) < (fl_b as i32)) as u32) & 0xFF);
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                edx = edx & 0xFFFFE000;
                fl_a = edx; fl_b = 0;
                let addo = 0xFFFFFFFD;
                edx = edx.wrapping_add(0xFFFFFFFD);
                fl_a = edx; fl_b = addo;
                ecx = edx;
                edx = self.m.r32(eax.wrapping_add(0x240));
                esi = self.m.r32(edx.wrapping_add(esi.wrapping_mul(4)).wrapping_add(0x464));
                edx = self.m.r32(ebx.wrapping_add(0x84));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(ebx.wrapping_add(0x88));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FE3F2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb9d0(&mut r) { self.gen_bt.push(0x4FE3F2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FE310, 0x4FE3F2);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x4FE398; continue; }
                pc = 0x4FE3F6;
                continue;
            }
            0x4FE3F6 => {
                { let v = 7; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FE3FF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fe0d0(&mut r) { self.gen_bt.push(0x4FE3FF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FE310, 0x4FE3FF);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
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

    /// WA 0x4fe410 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4fe410(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FE410, 0);
        let mut pc = 0x4FE410u32;
        loop {
            match pc {
            0x4FE410 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0xC));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ebx.wrapping_add(0x90));
                fl_a = esi & esi; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(ebx.wrapping_add(0x94));
                if fl_a != 0 { pc = 0x4FE42C; continue; }
                pc = 0x4FE428;
                continue;
            }
            0x4FE428 => {
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x4FE439; continue; }
                pc = 0x4FE42C;
                continue;
            }
            0x4FE42C => {
                fl_a = 0; fl_b = edi;
                edi = 0u32.wrapping_sub(edi);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FE433);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_575730(&mut r) { self.gen_bt.push(0x4FE433); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FE410, 0x4FE433);
                self.m.w32(ebx.wrapping_add(0x134), (eax));
                pc = 0x4FE439;
                continue;
            }
            0x4FE439 => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                self.m.w16(ebx.wrapping_add(0x136), (0) as u16);
                esi = self.m.r32(ebx.wrapping_add(0x134));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                eax = self.m.r32(eax.wrapping_add(0x528));
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_c = ((esi as u64) >> (32 - 5)) as u32 & 1;
                esi = esi.wrapping_shl(5 & 31);
                fl_a = esi; fl_b = 0;
                fl_c = (((esi as i32) >> (16 - 1)) as u32) & 1;
                esi = (((esi as i32) >> (0x10 & 31)) as u32);
                fl_a = esi; fl_b = 0;
                let addo = 0xA;
                esi = esi.wrapping_add(0xA);
                fl_a = esi; fl_b = addo;
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 0xFFFFFFFF;
                edx = (edx & !0xFF) | ((((fl_a as i32) < (fl_b as i32)) as u32) & 0xFF);
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                edx = edx & 0xFFFFE000;
                fl_a = edx; fl_b = 0;
                let addo = 0xFFFFFFFD;
                edx = edx.wrapping_add(0xFFFFFFFD);
                fl_a = edx; fl_b = addo;
                ecx = edx;
                edx = self.m.r32(eax.wrapping_add(0x240));
                edx = self.m.r32(edx.wrapping_add(esi.wrapping_mul(4)).wrapping_add(0x464));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(ebx.wrapping_add(0x88));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(ebx.wrapping_add(0x84));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FE49B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb9d0(&mut r) { self.gen_bt.push(0x4FE49B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FE410, 0x4FE49B);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x4FE4B5; continue; }
                pc = 0x4FE49F;
                continue;
            }
            0x4FE49F => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FE4A6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fe750(&mut r) { self.gen_bt.push(0x4FE4A6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FE410, 0x4FE4A6);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FE4AC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fe650(&mut r) { self.gen_bt.push(0x4FE4AC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FE410, 0x4FE4AC);
                eax = 0;
                fl_a = 0; fl_b = 0;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4FE4B5 => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                eax = self.m.r32(eax.wrapping_add(0x528));
                ecx = self.m.r32(eax.wrapping_add(0x240));
                esi = self.m.r32(ecx.wrapping_add(esi.wrapping_mul(4)).wrapping_add(0x464));
                edx = self.m.r32(ebx.wrapping_add(0x88));
                ecx = self.m.r32(ebx.wrapping_add(0x84));
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FE4E3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb9d0(&mut r) { self.gen_bt.push(0x4FE4E3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FE410, 0x4FE4E3);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x4FE49F; continue; }
                pc = 0x4FE4E7;
                continue;
            }
            0x4FE4E7 => {
                { let v = 7; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FE4F0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fe0d0(&mut r) { self.gen_bt.push(0x4FE4F0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FE410, 0x4FE4F0);
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4fe500 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4fe500(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FE500, 0);
        let mut pc = 0x4FE500u32;
        loop {
            match pc {
            0x4FE500 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FE508);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ff080(&mut r) { self.gen_bt.push(0x4FE508); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FE500, 0x4FE508);
                eax = self.m.r32(edi.wrapping_add(0x2C));
                let addo = 0x4628;
                eax = eax.wrapping_add(0x4628);
                fl_a = eax; fl_b = addo;
                self.m.w32(edi, (0x664198));
                let addo = 2;
                { let v = (self.m.r32(eax.wrapping_add(0x2C7C)).wrapping_add(2)); self.m.w32(eax.wrapping_add(0x2C7C), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x2C7C)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0xC));
                ecx = self.m.r32(esi);
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                eax = eax & 0xFFFFFFFC;
                fl_a = eax; fl_b = 0;
                { let v = 0x4C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edi.wrapping_add(0xFC);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0xC), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FE53C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x4FE53C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FE500, 0x4FE53C);
                let addo = 0x4C;
                { let v = (self.m.r32(esi.wrapping_add(0xC)).wrapping_add(0x4C)); self.m.w32(esi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = addo;
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                eax = edi;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4fe550 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4fe550(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FE550, 0);
        let mut pc = 0x4FE550u32;
        loop {
            match pc {
            0x4FE550 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(8));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FE55E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ff1c0(&mut r) { self.gen_bt.push(0x4FE55E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FE550, 0x4FE55E);
                eax = self.m.r32(esi);
                ecx = self.m.r32(esi.wrapping_add(0xC));
                self.m.w8(eax.wrapping_add(ecx.wrapping_mul(1)), (0xC) as u8);
                let addo = 1;
                { let v = (self.m.r32(esi.wrapping_add(0xC)).wrapping_add(1)); self.m.w32(esi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0xC));
                let addo = 0xFC;
                edi = edi.wrapping_add(0xFC);
                fl_a = edi; fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0x4C;
                self.m.w32(esi.wrapping_add(8), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FE582);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460f0(&mut r) { self.gen_bt.push(0x4FE582); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FE550, 0x4FE582);
                eax = edi.wrapping_sub(0x4B);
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

    /// WA 0x4fe590 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4fe590(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FE590, 0);
        let mut pc = 0x4FE590u32;
        loop {
            match pc {
            0x4FE590 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60B76B; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esp; fl_b = 0x40C;
                esp = esp.wrapping_sub(0x40C);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                self.m.w32(esp.wrapping_add(4), (esi));
                self.m.w32(esi, (0x664198));
                self.m.w32(esp.wrapping_add(0x418), (0));
                eax = self.m.r32(esi.wrapping_add(0x2C));
                let addo = 0xFFFFFFFE;
                { let v = (self.m.r32(eax.wrapping_add(0x72A4)).wrapping_add(0xFFFFFFFE)); self.m.w32(eax.wrapping_add(0x72A4), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x72A4)); fl_b = addo;
                let addo = 0x4628;
                eax = eax.wrapping_add(0x4628);
                fl_a = eax; fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0x100));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x4FE605; continue; }
                pc = 0x4FE5DC;
                continue;
            }
            0x4FE5DC => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx.wrapping_add(0x14);
                self.m.w32(esp.wrapping_add(0xC), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FE5EB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x4FE5EB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FE590, 0x4FE5EB);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x4FE605; continue; }
                pc = 0x4FE5EF;
                continue;
            }
            0x4FE5EF => {
                edx = self.m.r32(eax);
                edx = self.m.r32(edx.wrapping_add(8));
                ecx = esp.wrapping_add(8);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x408; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x4E; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FE605);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4FE605); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FE590, 0x4FE605);
                pc = 0x4FE605;
                continue;
            }
            0x4FE605 => {
                eax = self.m.r32(esi.wrapping_add(0xFC));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x2C));
                let addo = 0x600;
                eax = eax.wrapping_add(0x600);
                fl_a = eax; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FE619);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541860(&mut r) { self.gen_bt.push(0x4FE619); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FE590, 0x4FE619);
                ecx = esi;
                self.m.w32(esp.wrapping_add(0x418), (0xFFFFFFFF));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FE62B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fef30(&mut r) { self.gen_bt.push(0x4FE62B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FE590, 0x4FE62B);
                ecx = self.m.r32(esp.wrapping_add(0x410));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x418;
                esp = esp.wrapping_add(0x418);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4fe650 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4fe650(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FE650, 0);
        let mut pc = 0x4FE650u32;
        loop {
            match pc {
            0x4FE650 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(8));
                fl_a = self.m.r32(ebx.wrapping_add(0x144)); fl_b = 0;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == fl_b { pc = 0x4FE748; continue; }
                pc = 0x4FE665;
                continue;
            }
            0x4FE665 => {
                { let v = 6; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FE66E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fe0d0(&mut r) { self.gen_bt.push(0x4FE66E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FE650, 0x4FE66E);
                eax = self.m.r32(ebx.wrapping_add(0x90));
                fl_a = eax & eax; fl_b = 0;
                esi = self.m.r32(ebx.wrapping_add(0x88));
                ebp = self.m.r32(ebx.wrapping_add(0x84));
                edi = self.m.r32(ebx.wrapping_add(0x94));
                self.m.w32(esp.wrapping_add(0x14), (esi));
                if fl_a != 0 { pc = 0x4FE692; continue; }
                pc = 0x4FE68E;
                continue;
            }
            0x4FE68E => {
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x4FE6A5; continue; }
                pc = 0x4FE692;
                continue;
            }
            0x4FE692 => {
                fl_a = 0; fl_b = edi;
                edi = 0u32.wrapping_sub(edi);
                esi = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FE69B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_575730(&mut r) { self.gen_bt.push(0x4FE69B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FE650, 0x4FE69B);
                esi = self.m.r32(esp.wrapping_add(0x14));
                self.m.w32(ebx.wrapping_add(0x134), (eax));
                pc = 0x4FE6A5;
                continue;
            }
            0x4FE6A5 => {
                edi = self.m.r32(ebx.wrapping_add(0x2C));
                self.m.w16(ebx.wrapping_add(0x136), (0) as u16);
                ecx = self.m.r32(ebx.wrapping_add(0x134));
                eax = self.m.r32(edi.wrapping_add(0x24));
                fl_c = ((ecx as u64) >> (32 - 5)) as u32 & 1;
                ecx = ecx.wrapping_shl(5 & 31);
                fl_a = ecx; fl_b = 0;
                fl_c = (((ecx as i32) >> (16 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (0x10 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                edx = 0;
                fl_a = 0; fl_b = 0;
                let addo = 0xA;
                ecx = ecx.wrapping_add(0xA);
                fl_a = ecx; fl_b = addo;
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = 7;
                edx = (edx & !0xFF) | ((((fl_a as i32) < (fl_b as i32)) as u32) & 0xFF);
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                edx = edx & 0xFFFFE000;
                fl_a = edx; fl_b = 0;
                let addo = 0xFFFFFFFD;
                edx = edx.wrapping_add(0xFFFFFFFD);
                fl_a = edx; fl_b = addo;
                eax = edx;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edi.wrapping_add(0x528));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FE6EC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb890(&mut r) { self.gen_bt.push(0x4FE6EC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FE650, 0x4FE6EC);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x4FE708; continue; }
                pc = 0x4FE6F0;
                continue;
            }
            0x4FE6F0 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FE6F7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fe750(&mut r) { self.gen_bt.push(0x4FE6F7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FE650, 0x4FE6F7);
                self.m.w32(ebx.wrapping_add(0x144), (0));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4FE708 => {
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(edx.wrapping_add(0x20));
                eax = self.m.r32(ebx.wrapping_add(0x134));
                edi = self.m.r32(ecx);
                fl_c = ((eax as u64) >> (32 - 5)) as u32 & 1;
                eax = eax.wrapping_shl(5 & 31);
                fl_a = eax; fl_b = 0;
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (ecx));
                ecx = self.m.r32(edx.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0xB8));
                edx = self.m.r32(edx.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x38));
                eax = self.m.r32(edi.wrapping_add(0x14));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x18));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = (((esi as i32) >> (16 - 1)) as u32) & 1;
                esi = (((esi as i32) >> (0x10 & 31)) as u32);
                fl_a = esi; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = (((ebp as i32) >> (16 - 1)) as u32) & 1;
                ebp = (((ebp as i32) >> (0x10 & 31)) as u32);
                fl_a = ebp; fl_b = 0;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FE73E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4FE73E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FE650, 0x4FE73E);
                self.m.w32(ebx.wrapping_add(0x144), (0));
                pc = 0x4FE748;
                continue;
            }
            0x4FE748 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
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

    /// WA 0x4fe750 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4fe750(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FE750, 0);
        let mut pc = 0x4FE750u32;
        loop {
            match pc {
            0x4FE750 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                fl_a = esp; fl_b = 0x41C;
                esp = esp.wrapping_sub(0x41C);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(ebp.wrapping_add(8));
                ecx = self.m.r32(ebx.wrapping_add(0x88));
                eax = self.m.r32(ebx.wrapping_add(0x84));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ebx.wrapping_add(0x90));
                self.m.w32(esp.wrapping_add(0x18), (ecx));
                ecx = self.m.r32(ebx.wrapping_add(0x100));
                fl_a = ecx & ecx; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(ebx.wrapping_add(0x94));
                self.m.w32(esp.wrapping_add(0x14), (eax));
                self.m.w32(esp.wrapping_add(0x18), (edi));
                self.m.w32(esp.wrapping_add(0x10), (0));
                if fl_a == 0 { pc = 0x4FE7B6; continue; }
                pc = 0x4FE798;
                continue;
            }
            0x4FE798 => {
                eax = self.m.r32(ebx.wrapping_add(0x104));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x4FE7B6; continue; }
                pc = 0x4FE7A2;
                continue;
            }
            0x4FE7A2 => {
                fl_c = ((ecx as u64) >> (32 - 4)) as u32 & 1;
                ecx = ecx.wrapping_shl(4 & 31);
                fl_a = ecx; fl_b = 0;
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = 2;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FE7B2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x4FE7B2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FE750, 0x4FE7B2);
                self.m.w32(esp.wrapping_add(0x10), (eax));
                pc = 0x4FE7B6;
                continue;
            }
            0x4FE7B6 => {
                fl_a = 0; fl_b = edi;
                edi = 0u32.wrapping_sub(edi);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FE7BD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_575730(&mut r) { self.gen_bt.push(0x4FE7BD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FE750, 0x4FE7BD);
                edx = self.m.r32(esp.wrapping_add(0x1C));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xCCC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x20));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FE7D5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546f70(&mut r) { self.gen_bt.push(0x4FE7D5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FE750, 0x4FE7D5);
                { let v = 5; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x10000;
                { let v = 0x1C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                edi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FE7E7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdfe0(&mut r) { self.gen_bt.push(0x4FE7E7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FE750, 0x4FE7E7);
                ecx = self.m.r32(ebp.wrapping_add(0xC));
                eax = self.m.r32(ecx.wrapping_add(0x30));
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                if fl_a == fl_b { pc = 0x4FE87C; continue; }
                pc = 0x4FE7F6;
                continue;
            }
            0x4FE7F6 => {
                eax = self.m.r32(esp.wrapping_add(0x1C));
                edx = self.m.r32(esp.wrapping_add(0x14));
                self.m.w32(esp.wrapping_add(0x28), (eax));
                self.m.w32(esp.wrapping_add(0x24), (edx));
                eax = esi;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 3;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_c = (((eax as i32) >> (2 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (2 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = ecx; fl_b = self.m.r32(esp.wrapping_add(0x10));
                self.m.w32(esp.wrapping_add(0x20), (9));
                if fl_a != fl_b { pc = 0x4FE836; continue; }
                pc = 0x4FE81F;
                continue;
            }
            0x4FE81F => {
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                self.m.w32(esp.wrapping_add(0x2C), (eax));
                eax = self.m.r32(esp.wrapping_add(0x18));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 3;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_c = (((eax as i32) >> (2 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (2 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                pc = 0x4FE847;
                continue;
            }
            0x4FE836 => {
                self.m.w32(esp.wrapping_add(0x2C), (eax));
                eax = self.m.r32(esp.wrapping_add(0x18));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 3;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_c = (((eax as i32) >> (2 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (2 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                pc = 0x4FE847;
                continue;
            }
            0x4FE847 => {
                edx = self.m.r32(ebx.wrapping_add(0x12C));
                self.m.w32(esp.wrapping_add(0x30), (eax));
                eax = self.m.r32(ebx.wrapping_add(0x100));
                self.m.w32(esp.wrapping_add(0x38), (eax));
                eax = esp.wrapping_add(0x20);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x408; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x3C), (edx));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(8));
                { let v = 0x4B; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FE873);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4FE873); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FE750, 0x4FE873);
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
            0x4FE87C => {
                fl_a = self.m.r32(ebx.wrapping_add(0x144)); fl_b = 0;
                if fl_a != fl_b { pc = 0x4FE88F; continue; }
                pc = 0x4FE885;
                continue;
            }
            0x4FE885 => {
                self.m.w32(ebx.wrapping_add(0x144), (1));
                pc = 0x4FE88F;
                continue;
            }
            0x4FE88F => {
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

    /// WA 0x4fe8a0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4fe8a0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FE8A0, 0);
        let mut pc = 0x4FE8A0u32;
        loop {
            match pc {
            0x4FE8A0 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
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
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                eax = 0x66666667;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                fl_c = (((edx as i32) >> (1 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (1 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = edx;
                fl_c = (eax >> (31 - 1)) & 1;
                eax = (eax >> (0x1F & 31));
                fl_a = eax; fl_b = 0;
                ecx = edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x8000);
                eax = 0x66666667;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                fl_c = (((edx as i32) >> (3 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (3 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = edx;
                fl_c = (eax >> (31 - 1)) & 1;
                eax = (eax >> (0x1F & 31));
                fl_a = eax; fl_b = 0;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                { let v = 0x39; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0x10000;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FE8F1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdfe0(&mut r) { self.gen_bt.push(0x4FE8F1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FE8A0, 0x4FE8F1);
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

    /// WA 0x4fe900 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4fe900(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FE900, 0);
        let mut pc = 0x4FE900u32;
        loop {
            match pc {
            0x4FE900 => {
                eax = self.m.r32(esp.wrapping_add(4));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FE90E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fe750(&mut r) { self.gen_bt.push(0x4FE90E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FE900, 0x4FE90E);
                edx = self.m.r32(esi);
                eax = self.m.r32(edx.wrapping_add(0x38));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FE919);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4FE919); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FE900, 0x4FE919);
                self.m.w32(esi.wrapping_add(0x48), (1));
                eax = (eax & !0xFF) | ((1) & 0xFF);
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

    /// WA 0x4fe930 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4fe930(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FE930, 0);
        let mut pc = 0x4FE930u32;
        loop {
            match pc {
            0x4FE930 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esi.wrapping_add(0x88));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esi.wrapping_add(0x84));
                self.m.w32(esp.wrapping_add(8), (ecx));
                ecx = self.m.r32(esi.wrapping_add(0xFC));
                fl_a = ecx & ecx; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esi.wrapping_add(0x2C));
                eax = 0x2E;
                if (fl_a as i32) >= 0 { pc = 0x4FE96C; continue; }
                pc = 0x4FE956;
                continue;
            }
            0x4FE956 => {
                ebx = self.m.r32(edi.wrapping_add(0x3608));
                fl_a = ebx; fl_b = 0x100;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x4FE973; continue; }
                pc = 0x4FE964;
                continue;
            }
            0x4FE964 => {
                ebx = self.m.r32(edi.wrapping_add(0x3604));
                pc = 0x4FE973;
                continue;
            }
            0x4FE96C => {
                ebx = self.m.r32(edi.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0x2600));
                pc = 0x4FE973;
                continue;
            }
            0x4FE973 => {
                fl_a = self.m.r32(esi.wrapping_add(0xB0)); fl_b = 0;
                if fl_a != fl_b { pc = 0x4FE985; continue; }
                pc = 0x4FE97C;
                continue;
            }
            0x4FE97C => {
                fl_a = self.m.r32(esi.wrapping_add(0xA4)); fl_b = 0;
                if fl_a == fl_b { pc = 0x4FE98C; continue; }
                pc = 0x4FE985;
                continue;
            }
            0x4FE985 => {
                ecx = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FE98C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_565d60(&mut r) { self.gen_bt.push(0x4FE98C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FE930, 0x4FE98C);
                pc = 0x4FE98C;
                continue;
            }
            0x4FE98C => {
                edx = self.m.r32(esi.wrapping_add(0x134));
                ecx = self.m.r32(edi.wrapping_add(0x524));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx.wrapping_add(ebx.wrapping_mul(1)).wrapping_add(0x50001);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x1C));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FE9AC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_542060(&mut r) { self.gen_bt.push(0x4FE9AC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FE930, 0x4FE9AC);
                edi = self.m.r32(esp);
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

    /// HandleMessage (vtable slot 2; the viewer's render message 3)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4fe9c0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FE9C0, 0);
        let mut pc = 0x4FE9C0u32;
        loop {
            match pc {
            0x4FE9C0 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                eax = self.m.r32(ebp.wrapping_add(0xC));
                fl_a = esp; fl_b = 0x1C;
                esp = esp.wrapping_sub(0x1C);
                fl_a = eax; fl_b = 2;
                eax = eax.wrapping_sub(2);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                if fl_a == fl_b { pc = 0x4FEA11; continue; }
                pc = 0x4FE9D6;
                continue;
            }
            0x4FE9D6 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x4FECFE; continue; }
                pc = 0x4FE9DF;
                continue;
            }
            0x4FE9DF => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = (eax & !0xFF) | ((0) & 0xFF);
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FE9E7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5003d0(&mut r) { self.gen_bt.push(0x4FE9E7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FE9C0, 0x4FE9E7);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FE9EC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fe930(&mut r) { self.gen_bt.push(0x4FE9EC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FE9C0, 0x4FE9EC);
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FE9F3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_500630(&mut r) { self.gen_bt.push(0x4FE9F3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FE9C0, 0x4FE9F3);
                eax = self.m.r32(ebp.wrapping_add(0x14));
                ecx = self.m.r32(ebp.wrapping_add(0x10));
                edx = self.m.r32(ebp.wrapping_add(8));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FEA08);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ff280(&mut r) { self.gen_bt.push(0x4FEA08); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FE9C0, 0x4FEA08);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4FEA11 => {
                eax = self.m.r32(ebp.wrapping_add(0x14));
                ecx = self.m.r32(ebp.wrapping_add(0x10));
                edx = self.m.r32(ebp.wrapping_add(8));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FEA26);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ff280(&mut r) { self.gen_bt.push(0x4FEA26); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FE9C0, 0x4FEA26);
                fl_a = self.m.r32(esi.wrapping_add(0x140)); fl_b = 0;
                edi = self.m.r32(esi.wrapping_add(0x88));
                eax = self.m.r32(esi.wrapping_add(0x94));
                ebx = self.m.r32(esi.wrapping_add(0x84));
                self.m.w32(esp.wrapping_add(0xC), (edi));
                self.m.w32(esp.wrapping_add(0x10), (eax));
                if fl_a != fl_b { pc = 0x4FEA92; continue; }
                pc = 0x4FEA49;
                continue;
            }
            0x4FEA49 => {
                fl_a = ebx; fl_b = 0xFFC00000;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4FEA81; continue; }
                pc = 0x4FEA51;
                continue;
            }
            0x4FEA51 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x77C0));
                let addo = 0x40;
                ecx = ecx.wrapping_add(0x40);
                fl_a = ecx; fl_b = addo;
                fl_c = ((ecx as u64) >> (32 - 16)) as u32 & 1;
                ecx = ecx.wrapping_shl(0x10 & 31);
                fl_a = ecx; fl_b = 0;
                fl_a = ebx; fl_b = ecx;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x4FEA81; continue; }
                pc = 0x4FEA64;
                continue;
            }
            0x4FEA64 => {
                edx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 0x47;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4FEA92; continue; }
                pc = 0x4FEA70;
                continue;
            }
            0x4FEA70 => {
                fl_a = self.m.r32(esi.wrapping_add(0x90)); fl_b = 0;
                if fl_a != fl_b { pc = 0x4FEA92; continue; }
                pc = 0x4FEA79;
                continue;
            }
            0x4FEA79 => {
                fl_a = edi; fl_b = 0xF8000000;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4FEA92; continue; }
                pc = 0x4FEA81;
                continue;
            }
            0x4FEA81 => {
                self.m.w32(esi.wrapping_add(0x60), (0x20000));
                self.m.w32(esi.wrapping_add(0x140), (1));
                pc = 0x4FEA92;
                continue;
            }
            0x4FEA92 => {
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(ecx.wrapping_add(0x77C0));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = eax;
                fl_c = (((edx as i32) >> (1 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (1 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = ebx;
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = eax; fl_b = self.m.r32(ecx.wrapping_add(0x77CC));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4FEAC1; continue; }
                pc = 0x4FEAB6;
                continue;
            }
            0x4FEAB6 => {
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x38));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FEAC1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4FEAC1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FE9C0, 0x4FEAC1);
                pc = 0x4FEAC1;
                continue;
            }
            0x4FEAC1 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = edi;
                fl_c = (((ecx as i32) >> (16 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (0x10 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                fl_a = ecx; fl_b = self.m.r32(eax.wrapping_add(0x5E4));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4FEB11; continue; }
                pc = 0x4FEAD1;
                continue;
            }
            0x4FEAD1 => {
                ecx = 0xFFFFFFF4;
                fl_a = self.m.r32(eax.wrapping_add(0x5DC)); fl_b = ecx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4FEAE8; continue; }
                pc = 0x4FEADE;
                continue;
            }
            0x4FEADE => {
                self.m.w32(eax.wrapping_add(0x5DC), (0xC));
                pc = 0x4FEAE8;
                continue;
            }
            0x4FEAE8 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(0x7E48)); fl_b = ecx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4FEAFD; continue; }
                pc = 0x4FEAF3;
                continue;
            }
            0x4FEAF3 => {
                self.m.w32(eax.wrapping_add(0x7E48), (0xC));
                pc = 0x4FEAFD;
                continue;
            }
            0x4FEAFD => {
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(4));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FEB08);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4FEB08); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FE9C0, 0x4FEB08);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4FEB11 => {
                fl_a = self.m.r32(esi.wrapping_add(0xB0)); fl_b = 0;
                if fl_a != fl_b { pc = 0x4FEB2F; continue; }
                pc = 0x4FEB1A;
                continue;
            }
            0x4FEB1A => {
                fl_a = self.m.r32(esi.wrapping_add(0xA4)); fl_b = 0;
                if fl_a != fl_b { pc = 0x4FEB2F; continue; }
                pc = 0x4FEB23;
                continue;
            }
            0x4FEB23 => {
                fl_a = ecx; fl_b = self.m.r32(eax.wrapping_add(0x5E0));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4FEBD9; continue; }
                pc = 0x4FEB2F;
                continue;
            }
            0x4FEB2F => {
                let addo = 0x4000;
                { let v = (self.m.r32(esi.wrapping_add(0x130)).wrapping_add(0x4000)); self.m.w32(esi.wrapping_add(0x130), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x130)); fl_b = addo;
                fl_a = self.m.r32(esi.wrapping_add(0x130)); fl_b = 0x10000;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4FEBD9; continue; }
                pc = 0x4FEB49;
                continue;
            }
            0x4FEB49 => {
                pc = 0x4FEB50;
                continue;
            }
            0x4FEB50 => {
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(ecx.wrapping_add(0x45F0));
                eax = eax.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                eax = eax.wrapping_add(0x3C6EF35F);
                fl_a = eax; fl_b = addo;
                self.m.w32(ecx.wrapping_add(0x45F0), (eax));
                ecx = self.m.r32(esi.wrapping_add(0x24));
                ecx = self.m.r32(ecx.wrapping_add(0x60));
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx; fl_b = edx;
                if fl_a == fl_b { pc = 0x4FEB8B; continue; }
                pc = 0x4FEB76;
                continue;
            }
            0x4FEB76 => {
                fl_a = self.m.r32(ecx.wrapping_add(4)); fl_b = 0x18;
                if fl_a != fl_b { pc = 0x4FEB85; continue; }
                pc = 0x4FEB7C;
                continue;
            }
            0x4FEB7C => {
                fl_a = self.m.r32(ecx.wrapping_add(8)); fl_b = edx;
                if fl_a == fl_b { pc = 0x4FEC1D; continue; }
                pc = 0x4FEB85;
                continue;
            }
            0x4FEB85 => {
                ecx = self.m.r32(ecx);
                fl_a = ecx; fl_b = edx;
                if fl_a != fl_b { pc = 0x4FEB76; continue; }
                pc = 0x4FEB8B;
                continue;
            }
            0x4FEB8B => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x4FEB8D;
                continue;
            }
            0x4FEB8D => {
                self.m.w32(esp.wrapping_add(0x1C), (edx));
                self.m.w32(esp.wrapping_add(0x20), (edx));
                self.m.w32(esp.wrapping_add(0x18), (edi));
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_c = (eax >> (16 - 1)) & 1;
                eax = (eax >> (0x10 & 31));
                fl_a = eax; fl_b = 0;
                edi = 3;
                { let n = ((edx as u64) << 32) | eax as u64; let d = edi as u64; if d == 0 { return Err(Gap::Insn(0x4FEBA3)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = esp.wrapping_add(0x1C);
                self.m.w32(esp.wrapping_add(0x1C), (ebx));
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x2C), (edx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FEBBB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5471b0(&mut r) { self.gen_bt.push(0x4FEBBB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FE9C0, 0x4FEBBB);
                let addo = 0xFFFF0000;
                { let v = (self.m.r32(esi.wrapping_add(0x130)).wrapping_add(0xFFFF0000)); self.m.w32(esi.wrapping_add(0x130), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x130)); fl_b = addo;
                fl_a = self.m.r32(esi.wrapping_add(0x130)); fl_b = 0x10000;
                edi = self.m.r32(esp.wrapping_add(0xC));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4FEB50; continue; }
                pc = 0x4FEBD9;
                continue;
            }
            0x4FEBD9 => {
                fl_a = self.m.r32(esi.wrapping_add(0xA4)); fl_b = 0;
                if fl_a == fl_b { pc = 0x4FEC25; continue; }
                pc = 0x4FEBE2;
                continue;
            }
            0x4FEBE2 => {
                fl_a = self.m.r32(esi.wrapping_add(0x138)); fl_b = 0;
                if fl_a != fl_b { pc = 0x4FEC11; continue; }
                pc = 0x4FEBEB;
                continue;
            }
            0x4FEBEB => {
                eax = self.m.r32(esp.wrapping_add(0x10));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = eax; fl_b = 0x10000;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x4FEC11; continue; }
                pc = 0x4FEBFB;
                continue;
            }
            0x4FEBFB => {
                { let v = 5; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x10000;
                { let v = 0x39; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                edi = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FEC0D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdfe0(&mut r) { self.gen_bt.push(0x4FEC0D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FE9C0, 0x4FEC0D);
                edi = self.m.r32(esp.wrapping_add(0xC));
                pc = 0x4FEC11;
                continue;
            }
            0x4FEC11 => {
                self.m.w32(esi.wrapping_add(0x138), (1));
                pc = 0x4FEC2F;
                continue;
            }
            0x4FEC1D => {
                ecx = self.m.r32(ecx.wrapping_add(0xC));
                pc = 0x4FEB8D;
                continue;
            }
            0x4FEC25 => {
                self.m.w32(esi.wrapping_add(0x138), (0));
                pc = 0x4FEC2F;
                continue;
            }
            0x4FEC2F => {
                fl_a = self.m.r32(esi.wrapping_add(0xB0)); fl_b = 0;
                if fl_a == fl_b { pc = 0x4FEC52; continue; }
                pc = 0x4FEC38;
                continue;
            }
            0x4FEC38 => {
                fl_a = self.m.r32(esi.wrapping_add(0x13C)); fl_b = 0;
                if fl_a != fl_b { pc = 0x4FEC52; continue; }
                pc = 0x4FEC41;
                continue;
            }
            0x4FEC41 => {
                self.m.w32(esi.wrapping_add(0x34), (0x400000));
                self.m.w32(esi.wrapping_add(0x13C), (1));
                pc = 0x4FEC52;
                continue;
            }
            0x4FEC52 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = 0xFFFFFFF4;
                fl_a = self.m.r32(eax.wrapping_add(0x5DC)); fl_b = ecx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4FEC6C; continue; }
                pc = 0x4FEC62;
                continue;
            }
            0x4FEC62 => {
                self.m.w32(eax.wrapping_add(0x5DC), (0xC));
                pc = 0x4FEC6C;
                continue;
            }
            0x4FEC6C => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(0x7E48)); fl_b = ecx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4FEC81; continue; }
                pc = 0x4FEC77;
                continue;
            }
            0x4FEC77 => {
                self.m.w32(eax.wrapping_add(0x7E48), (0xC));
                pc = 0x4FEC81;
                continue;
            }
            0x4FEC81 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                fl_a = ebx; fl_b = self.m.r32(eax.wrapping_add(0x779C));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4FECB1; continue; }
                pc = 0x4FEC8C;
                continue;
            }
            0x4FEC8C => {
                fl_a = ebx; fl_b = self.m.r32(eax.wrapping_add(0x77A0));
                if (fl_a as i32) > (fl_b as i32) { pc = 0x4FECB1; continue; }
                pc = 0x4FEC94;
                continue;
            }
            0x4FEC94 => {
                fl_a = edi; fl_b = self.m.r32(eax.wrapping_add(0x77A4));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4FECB1; continue; }
                pc = 0x4FEC9C;
                continue;
            }
            0x4FEC9C => {
                fl_a = self.m.r32(esi.wrapping_add(0xB0)); fl_b = 0;
                edx = edi;
                ecx = ebx;
                if fl_a == fl_b { pc = 0x4FECAD; continue; }
                pc = 0x4FECA9;
                continue;
            }
            0x4FECA9 => {
                { let v = 0xA; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x4FECC4;
                continue;
            }
            0x4FECAD => {
                { let v = 5; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x4FECC4;
                continue;
            }
            0x4FECB1 => {
                fl_a = self.m.r32(esi.wrapping_add(0xB0)); fl_b = 0;
                edx = edi;
                ecx = ebx;
                if fl_a == fl_b { pc = 0x4FECC2; continue; }
                pc = 0x4FECBE;
                continue;
            }
            0x4FECBE => {
                { let v = 0xA; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x4FECC4;
                continue;
            }
            0x4FECC2 => {
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x4FECC4;
                continue;
            }
            0x4FECC4 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FECCA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547d10(&mut r) { self.gen_bt.push(0x4FECCA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FE9C0, 0x4FECCA);
                fl_a = self.m.r32(esi.wrapping_add(0x13C)); fl_b = 0;
                if fl_a != fl_b { pc = 0x4FECDD; continue; }
                pc = 0x4FECD3;
                continue;
            }
            0x4FECD3 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FECD9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fe410(&mut r) { self.gen_bt.push(0x4FECD9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FE9C0, 0x4FECD9);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x4FECE9; continue; }
                pc = 0x4FECDD;
                continue;
            }
            0x4FECDD => {
                fl_a = self.m.r32(esi.wrapping_add(0x44)); fl_b = 0;
                if fl_a == fl_b { pc = 0x4FECFE; continue; }
                pc = 0x4FECE3;
                continue;
            }
            0x4FECE3 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FECE9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fe650(&mut r) { self.gen_bt.push(0x4FECE9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FE9C0, 0x4FECE9);
                pc = 0x4FECE9;
                continue;
            }
            0x4FECE9 => {
                edx = 0xC;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FECF3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547ed0(&mut r) { self.gen_bt.push(0x4FECF3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FE9C0, 0x4FECF3);
                edx = self.m.r32(esi);
                eax = self.m.r32(edx.wrapping_add(4));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FECFE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4FECFE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FE9C0, 0x4FECFE);
                pc = 0x4FECFE;
                continue;
            }
            0x4FECFE => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4fed10 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4fed10(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FED10, 0);
        let mut pc = 0x4FED10u32;
        loop {
            match pc {
            0x4FED10 => {
                eax = self.m.r32(ecx.wrapping_add(0x100));
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4fed20 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4fed20(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FED20, 0);
        let mut pc = 0x4FED20u32;
        loop {
            match pc {
            0x4FED20 => {
                self.m.w32(eax, (0));
                self.m.w32(ecx, (0));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x4FED30;
                continue;
            }
            0x4FED30 => {
                edx = self.m.r32(eax);
                fl_a = edx; fl_b = self.m.r32(esi.wrapping_add(0x20));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4FED47; continue; }
                pc = 0x4FED37;
                continue;
            }
            0x4FED37 => {
                edi = self.m.r32(esi.wrapping_add(0x24));
                edx = self.m.r32(edi.wrapping_add(edx.wrapping_mul(4)));
                self.m.w32(ecx, (edx));
                let addo = 1;
                { let v = (self.m.r32(eax).wrapping_add(1)); self.m.w32(eax, v); }
                fl_a = self.m.r32(eax); fl_b = addo;
                fl_a = self.m.r32(ecx); fl_b = 0;
                if fl_a == fl_b { pc = 0x4FED30; continue; }
                pc = 0x4FED47;
                continue;
            }
            0x4FED47 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ecx); fl_b = eax;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = (eax & !0xFF) | (((fl_a != fl_b) as u32) & 0xFF);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4fed50 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4fed50(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FED50, 0);
        let mut pc = 0x4FED50u32;
        loop {
            match pc {
            0x4FED50 => {
                eax = 0;
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60AD06; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x14));
                ecx = self.m.r32(eax.wrapping_add(0x2C));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0x1C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FED7B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5625a0(&mut r) { self.gen_bt.push(0x4FED7B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FED50, 0x4FED7B);
                eax = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (eax));
                ecx = self.m.r32(edi.wrapping_add(0x2C));
                self.m.w32(edi, (0x6641F8));
                self.m.w32(edi.wrapping_add(0xE8), (0x669CF8));
                self.m.w32(edi.wrapping_add(0xF8), (edi));
                self.m.w32(edi.wrapping_add(0xEC), (ecx));
                self.m.w8(esp.wrapping_add(0x14), (1) as u8);
                edx = self.m.r32(esp.wrapping_add(0x24));
                ecx = self.m.r32(esp.wrapping_add(0x28));
                self.m.w32(edi.wrapping_add(0x30), (edx));
                self.m.w32(edi.wrapping_add(0x38), (ecx));
                ecx = self.m.r32(edi.wrapping_add(0x2C));
                edx = 0x10000;
                self.m.w32(edi.wrapping_add(0x20), (3));
                self.m.w32(edi.wrapping_add(0x34), (eax));
                self.m.w32(edi.wrapping_add(0x3C), (eax));
                self.m.w32(edi.wrapping_add(0x40), (eax));
                self.m.w32(edi.wrapping_add(0x44), (eax));
                self.m.w32(edi.wrapping_add(0x48), (eax));
                self.m.w32(edi.wrapping_add(0x4C), (edx));
                self.m.w32(edi.wrapping_add(0x50), (0x100000));
                self.m.w32(edi.wrapping_add(0x54), (0xCCCC));
                self.m.w32(edi.wrapping_add(0x58), (edx));
                self.m.w32(edi.wrapping_add(0x5C), (eax));
                self.m.w32(edi.wrapping_add(0x60), (edx));
                self.m.w32(edi.wrapping_add(0x64), (0x20000));
                self.m.w32(edi.wrapping_add(0x68), (0xF333));
                self.m.w32(edi.wrapping_add(0x9C), (0x3333));
                self.m.w32(edi.wrapping_add(0xA0), (0x4CCC));
                self.m.w32(edi.wrapping_add(0xA8), (edx));
                self.m.w32(edi.wrapping_add(0xAC), (eax));
                self.m.w32(edi.wrapping_add(0xB0), (eax));
                self.m.w32(edi.wrapping_add(0xB4), (eax));
                self.m.w32(edi.wrapping_add(0xB8), (eax));
                self.m.w32(edi.wrapping_add(0xA4), (eax));
                self.m.w32(edi.wrapping_add(0x6C), (eax));
                self.m.w32(edi.wrapping_add(0x70), (eax));
                esi = self.m.r32(ecx.wrapping_add(0x24));
                esi = self.m.r32(esi.wrapping_add(0xD780));
                self.m.w32(edi.wrapping_add(0x74), (esi));
                self.m.w32(edi.wrapping_add(0x78), (0xFEB8));
                self.m.w32(edi.wrapping_add(0x7C), (0x9999));
                self.m.w32(edi.wrapping_add(0x80), (0x3AE1));
                self.m.w32(edi.wrapping_add(0x8C), (eax));
                self.m.w32(edi.wrapping_add(0x84), (eax));
                self.m.w32(edi.wrapping_add(0x98), (eax));
                self.m.w32(edi.wrapping_add(0x94), (eax));
                self.m.w32(edi.wrapping_add(0x90), (eax));
                self.m.w32(edi.wrapping_add(0xD4), (eax));
                self.m.w32(edi.wrapping_add(0xBC), (eax));
                self.m.w32(edi.wrapping_add(0x88), (0xFC000000));
                self.m.w32(edi.wrapping_add(0xCC), (edx));
                self.m.w8(edi.wrapping_add(0xD8), ((eax & 0xFF)) as u8);
                self.m.w8(edi.wrapping_add(0xD9), ((eax & 0xFF)) as u8);
                self.m.w32(edi.wrapping_add(0xE0), (eax));
                self.m.w32(edi.wrapping_add(0xE4), (eax));
                self.m.w32(edi.wrapping_add(0xDC), (eax));
                ebx = self.m.r32(ecx.wrapping_add(0x528));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ebx.wrapping_add(0x18);
                self.m.w32(ebx.wrapping_add(4), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FEEC5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdc70(&mut r) { self.gen_bt.push(0x4FEEC5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FED50, 0x4FEEC5);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(edi.wrapping_add(0x30));
                fl_c = ((edx as u64) >> (32 - 4)) as u32 & 1;
                edx = edx.wrapping_shl(4 & 31);
                fl_a = edx; fl_b = 0;
                esi = edx.wrapping_add(ebx.wrapping_mul(1)).wrapping_add(0x28);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FEED5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdc70(&mut r) { self.gen_bt.push(0x4FEED5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FED50, 0x4FEED5);
                eax = self.m.r32(edi.wrapping_add(0x38));
                ecx = self.m.r32(ebx.wrapping_add(0x240));
                edx = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x464));
                ecx = self.m.r32(esp.wrapping_add(0xC));
                self.m.w32(edi.wrapping_add(0xDC), (edx));
                eax = edi;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4fef10 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4fef10(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FEF10, 0);
        let mut pc = 0x4FEF10u32;
        loop {
            match pc {
            0x4FEF10 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FEF18);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fef30(&mut r) { self.gen_bt.push(0x4FEF18); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FEF10, 0x4FEF18);
                fl_a = (((self.m.r8(esp.wrapping_add(8)) as u32) & 1) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x4FEF28; continue; }
                pc = 0x4FEF1F;
                continue;
            }
            0x4FEF1F => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FEF25);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x4FEF25); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FEF10, 0x4FEF25);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x4FEF28;
                continue;
            }
            0x4FEF28 => {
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

    /// WA 0x4fef30 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4fef30(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FEF30, 0);
        let mut pc = 0x4FEF30u32;
        loop {
            match pc {
            0x4FEF30 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60A786; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                self.m.w32(esp.wrapping_add(8), (edi));
                self.m.w32(edi, (0x6641F8));
                self.m.w32(esp.wrapping_add(0x14), (1));
                fl_a = self.m.r32(edi.wrapping_add(0xBC)); fl_b = 0;
                if fl_a == fl_b { pc = 0x4FEF88; continue; }
                pc = 0x4FEF65;
                continue;
            }
            0x4FEF65 => {
                eax = self.m.r32(edi.wrapping_add(0xE4));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FEF71);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x4FEF71); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FEF30, 0x4FEF71);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                self.m.w32(edi.wrapping_add(0xE4), (0));
                self.m.w32(edi.wrapping_add(0xBC), (0));
                pc = 0x4FEF88;
                continue;
            }
            0x4FEF88 => {
                eax = self.m.r32(edi.wrapping_add(0x2C));
                esi = self.m.r32(eax.wrapping_add(0x528));
                self.m.w32(esi.wrapping_add(4), (0));
                ecx = self.m.r32(edi.wrapping_add(0x30));
                fl_c = ((ecx as u64) >> (32 - 4)) as u32 & 1;
                ecx = ecx.wrapping_shl(4 & 31);
                fl_a = ecx; fl_b = 0;
                ecx = ecx.wrapping_add(esi.wrapping_mul(1)).wrapping_add(0x28);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FEFA7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdce0(&mut r) { self.gen_bt.push(0x4FEFA7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FEF30, 0x4FEFA7);
                ecx = esi.wrapping_add(0x18);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FEFAF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdce0(&mut r) { self.gen_bt.push(0x4FEFAF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FEF30, 0x4FEFAF);
                edx = self.m.r32(edi.wrapping_add(0xE0));
                fl_a = edx & edx; fl_b = 0;
                if fl_a == 0 { pc = 0x4FEFEB; continue; }
                pc = 0x4FEFB9;
                continue;
            }
            0x4FEFB9 => {
                eax = self.m.r32(edi.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x4FEFEB; continue; }
                pc = 0x4FEFC2;
                continue;
            }
            0x4FEFC2 => {
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x4FEFEB; continue; }
                pc = 0x4FEFC6;
                continue;
            }
            0x4FEFC6 => {
                fl_a = edx & 0x40000000; fl_b = 0;
                if fl_a == 0 { pc = 0x4FEFDE; continue; }
                pc = 0x4FEFCE;
                continue;
            }
            0x4FEFCE => {
                ecx = self.m.r32(eax.wrapping_add(0xC));
                edx = edx & 0xBFFFFFFF;
                fl_a = edx; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FEFDC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546490(&mut r) { self.gen_bt.push(0x4FEFDC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FEF30, 0x4FEFDC);
                pc = 0x4FEFEB;
                continue;
            }
            0x4FEFDE => {
                eax = self.m.r32(eax.wrapping_add(8));
                esi = self.m.r32(eax);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esi.wrapping_add(0x28));
                ecx = eax;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FEFEB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4FEFEB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FEF30, 0x4FEFEB);
                pc = 0x4FEFEB;
                continue;
            }
            0x4FEFEB => {
                ecx = edi.wrapping_add(0xE8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FEFF6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5465b0(&mut r) { self.gen_bt.push(0x4FEFF6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FEF30, 0x4FEFF6);
                self.m.w32(esp.wrapping_add(0x14), (0xFFFFFFFF));
                ecx = edi;
                self.m.w32(edi, (0x669D1C));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FF00B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_562820(&mut r) { self.gen_bt.push(0x4FF00B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FEF30, 0x4FF00B);
                ecx = self.m.r32(esp.wrapping_add(0xC));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

    /// WA 0x4ff020 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4ff020(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FF020, 0);
        let mut pc = 0x4FF020u32;
        loop {
            match pc {
            0x4FF020 => {
                edx = self.m.r32(edi.wrapping_add(0xE0));
                fl_a = edx & edx; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == 0 { pc = 0x4FF05D; continue; }
                pc = 0x4FF02B;
                continue;
            }
            0x4FF02B => {
                eax = self.m.r32(edi.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x4FF05D; continue; }
                pc = 0x4FF034;
                continue;
            }
            0x4FF034 => {
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x4FF05D; continue; }
                pc = 0x4FF038;
                continue;
            }
            0x4FF038 => {
                fl_a = edx & 0x40000000; fl_b = 0;
                if fl_a == 0 { pc = 0x4FF050; continue; }
                pc = 0x4FF040;
                continue;
            }
            0x4FF040 => {
                ecx = self.m.r32(eax.wrapping_add(0xC));
                edx = edx & 0xBFFFFFFF;
                fl_a = edx; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FF04E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546490(&mut r) { self.gen_bt.push(0x4FF04E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FF020, 0x4FF04E);
                pc = 0x4FF05D;
                continue;
            }
            0x4FF050 => {
                eax = self.m.r32(eax.wrapping_add(8));
                esi = self.m.r32(eax);
                ecx = eax;
                eax = self.m.r32(esi.wrapping_add(0x28));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FF05D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4FF05D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FF020, 0x4FF05D);
                pc = 0x4FF05D;
                continue;
            }
            0x4FF05D => {
                ecx = self.m.r32(esp.wrapping_add(0xC));
                edx = self.m.r32(esp.wrapping_add(8));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = edi.wrapping_add(0xE8);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FF076);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546c20(&mut r) { self.gen_bt.push(0x4FF076); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FF020, 0x4FF076);
                self.m.w32(edi.wrapping_add(0xE0), (eax));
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

    /// WA 0x4ff080 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4ff080(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FF080, 0);
        let mut pc = 0x4FF080u32;
        loop {
            match pc {
            0x4FF080 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = 0x60AD06; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x14));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x20));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x1C));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FF0AE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5469c0(&mut r) { self.gen_bt.push(0x4FF0AE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FF080, 0x4FF0AE);
                ebx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x18), (ebx));
                eax = self.m.r32(esi.wrapping_add(0x2C));
                self.m.w32(esi, (0x6641F8));
                self.m.w32(esi.wrapping_add(0xE8), (0x669CF8));
                self.m.w32(esi.wrapping_add(0xF8), (esi));
                self.m.w32(esi.wrapping_add(0xEC), (eax));
                self.m.w8(esp.wrapping_add(0x18), (1) as u8);
                eax = self.m.r32(ebp.wrapping_add(0xC));
                ecx = self.m.r32(ebp);
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                eax = eax & 0xFFFFFFFC;
                fl_a = eax; fl_b = 0;
                { let v = 0xA8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esi.wrapping_add(0x30);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_add(0xC), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FF0F8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x4FF0F8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FF080, 0x4FF0F8);
                eax = self.m.r32(ebp.wrapping_add(0xC));
                edx = self.m.r32(ebp);
                let addo = 0xAB;
                eax = eax.wrapping_add(0xAB);
                fl_a = eax; fl_b = addo;
                eax = eax & 0xFFFFFFFC;
                fl_a = eax; fl_b = 0;
                self.m.w32(ebp.wrapping_add(0xC), (eax));
                edi = self.m.r32(eax.wrapping_add(edx.wrapping_mul(1)));
                ecx = eax.wrapping_add(7);
                ecx = ecx & 0xFFFFFFFC;
                fl_a = ecx; fl_b = 0;
                self.m.w32(ebp.wrapping_add(0xC), (ecx));
                edx = self.m.r32(ecx.wrapping_add(edx.wrapping_mul(1)));
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                self.m.w32(ebp.wrapping_add(0xC), (ecx));
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w8(esi.wrapping_add(0xD8), ((ebx & 0xFF)) as u8);
                self.m.w8(esi.wrapping_add(0xD9), ((ebx & 0xFF)) as u8);
                self.m.w32(esi.wrapping_add(0xE0), (ebx));
                self.m.w32(esi.wrapping_add(0xE4), (ebx));
                self.m.w32(esi.wrapping_add(0xDC), (ebx));
                edi = self.m.r32(ecx.wrapping_add(0x528));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FF151);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb730(&mut r) { self.gen_bt.push(0x4FF151); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FF080, 0x4FF151);
                fl_a = self.m.r32(esi.wrapping_add(0xBC)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x4FF1A2; continue; }
                pc = 0x4FF159;
                continue;
            }
            0x4FF159 => {
                { let v = 0x220; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FF163);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x4FF163); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FF080, 0x4FF163);
                { let v = 0x200; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FF171);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x4FF171); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FF080, 0x4FF171);
                ebx = self.m.r32(esi.wrapping_add(0xD0));
                self.m.w32(esi.wrapping_add(0xE4), (edi));
                eax = self.m.r32(ebp.wrapping_add(0xC));
                edx = self.m.r32(ebp);
                let addo = ebx;
                ebx = ebx.wrapping_add(ebx);
                fl_a = ebx; fl_b = addo;
                let addo = 3;
                eax = eax.wrapping_add(3);
                fl_a = eax; fl_b = addo;
                let addo = ebx;
                ebx = ebx.wrapping_add(ebx);
                fl_a = ebx; fl_b = addo;
                eax = eax & 0xFFFFFFFC;
                fl_a = eax; fl_b = 0;
                let addo = ebx;
                ebx = ebx.wrapping_add(ebx);
                fl_a = ebx; fl_b = addo;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = eax;
                edx = edx.wrapping_add(eax);
                fl_a = edx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_add(0xC), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FF19C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x4FF19C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FF080, 0x4FF19C);
                let addo = 0x1C;
                esp = esp.wrapping_add(0x1C);
                fl_a = esp; fl_b = addo;
                let addo = ebx;
                { let v = (self.m.r32(ebp.wrapping_add(0xC)).wrapping_add(ebx)); self.m.w32(ebp.wrapping_add(0xC), v); }
                fl_a = self.m.r32(ebp.wrapping_add(0xC)); fl_b = addo;
                pc = 0x4FF1A2;
                continue;
            }
            0x4FF1A2 => {
                ecx = self.m.r32(esp.wrapping_add(0x10));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = esi;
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

    /// WA 0x4ff1c0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4ff1c0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FF1C0, 0);
        let mut pc = 0x4FF1C0u32;
        loop {
            match pc {
            0x4FF1C0 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x14));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FF1D1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_562710(&mut r) { self.gen_bt.push(0x4FF1D1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FF1C0, 0x4FF1D1);
                ecx = self.m.r32(esi.wrapping_add(0xC));
                eax = self.m.r32(esi);
                self.m.w8(eax.wrapping_add(ecx.wrapping_mul(1)), (2) as u8);
                edx = self.m.r32(esi);
                ecx = 1;
                let addo = ecx;
                { let v = (self.m.r32(esi.wrapping_add(0xC)).wrapping_add(ecx)); self.m.w32(esi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0xC));
                self.m.w8(eax.wrapping_add(edx.wrapping_mul(1)), (3) as u8);
                let addo = ecx;
                { let v = (self.m.r32(esi.wrapping_add(0xC)).wrapping_add(ecx)); self.m.w32(esi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0xC));
                self.m.w32(esi.wrapping_add(8), (eax));
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                edi = self.m.r32(eax.wrapping_add(0x528));
                ecx = esp.wrapping_add(0x18);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edi.wrapping_add(0x18);
                self.m.w32(esp.wrapping_add(0x1C), (ebx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FF20E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdd20(&mut r) { self.gen_bt.push(0x4FF20E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FF1C0, 0x4FF20E);
                self.m.w32(esp.wrapping_add(0x10), (eax));
                eax = self.m.r32(ebx.wrapping_add(0x30));
                ebp = ebx.wrapping_add(0x30);
                edx = esp.wrapping_add(0x18);
                fl_c = ((eax as u64) >> (32 - 4)) as u32 & 1;
                eax = eax.wrapping_shl(4 & 31);
                fl_a = eax; fl_b = 0;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = eax.wrapping_add(edi.wrapping_mul(1)).wrapping_add(0x28);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FF229);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdd20(&mut r) { self.gen_bt.push(0x4FF229); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FF1C0, 0x4FF229);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0xA8;
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FF238);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460f0(&mut r) { self.gen_bt.push(0x4FF238); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FF1C0, 0x4FF238);
                ecx = self.m.r32(esp.wrapping_add(0x18));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FF244);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460b0(&mut r) { self.gen_bt.push(0x4FF244); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FF1C0, 0x4FF244);
                edx = self.m.r32(esp.wrapping_add(0x10));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FF24E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460b0(&mut r) { self.gen_bt.push(0x4FF24E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FF1C0, 0x4FF24E);
                fl_a = self.m.r32(ebx.wrapping_add(0xBC)); fl_b = 0;
                if fl_a == fl_b { pc = 0x4FF26F; continue; }
                pc = 0x4FF257;
                continue;
            }
            0x4FF257 => {
                edi = self.m.r32(ebx.wrapping_add(0xD0));
                eax = self.m.r32(ebx.wrapping_add(0xE4));
                let addo = edi;
                edi = edi.wrapping_add(edi);
                fl_a = edi; fl_b = addo;
                let addo = edi;
                edi = edi.wrapping_add(edi);
                fl_a = edi; fl_b = addo;
                let addo = edi;
                edi = edi.wrapping_add(edi);
                fl_a = edi; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FF26F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460f0(&mut r) { self.gen_bt.push(0x4FF26F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FF1C0, 0x4FF26F);
                pc = 0x4FF26F;
                continue;
            }
            0x4FF26F => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4ff280 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4ff280(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FF280, 0);
        let mut pc = 0x4FF280u32;
        loop {
            match pc {
            0x4FF280 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                fl_a = esp; fl_b = 0x408;
                esp = esp.wrapping_sub(0x408);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                ecx = self.m.r32(ebp.wrapping_add(0xC));
                eax = ecx;
                fl_a = eax; fl_b = 2;
                eax = eax.wrapping_sub(2);
                if fl_a == fl_b { pc = 0x4FF358; continue; }
                pc = 0x4FF29E;
                continue;
            }
            0x4FF29E => {
                fl_a = eax; fl_b = 0x1A;
                eax = eax.wrapping_sub(0x1A);
                if fl_a == fl_b { pc = 0x4FF2EF; continue; }
                pc = 0x4FF2A3;
                continue;
            }
            0x4FF2A3 => {
                fl_a = eax; fl_b = 0x2F;
                eax = eax.wrapping_sub(0x2F);
                if fl_a == fl_b { pc = 0x4FF2C4; continue; }
                pc = 0x4FF2A8;
                continue;
            }
            0x4FF2A8 => {
                eax = self.m.r32(ebp.wrapping_add(0x14));
                edx = self.m.r32(ebp.wrapping_add(0x10));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_add(8));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FF2BC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_562f30(&mut r) { self.gen_bt.push(0x4FF2BC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FF280, 0x4FF2BC);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4FF2C4 => {
                fl_a = self.m.r32(edi.wrapping_add(0x48)); fl_b = 0;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4FF2D1; continue; }
                pc = 0x4FF2CA;
                continue;
            }
            0x4FF2CA => {
                self.m.w32(edi.wrapping_add(0x48), (0));
                pc = 0x4FF2D1;
                continue;
            }
            0x4FF2D1 => {
                eax = self.m.r32(ebp.wrapping_add(0x14));
                ecx = self.m.r32(eax.wrapping_add(0x10));
                edx = self.m.r32(edi);
                eax = self.m.r32(eax.wrapping_add(0xC));
                edx = self.m.r32(edx.wrapping_add(0x44));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FF2E7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4FF2E7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FF280, 0x4FF2E7);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4FF2EF => {
                fl_a = self.m.r32(edi.wrapping_add(0x48)); fl_b = 0;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4FF2FC; continue; }
                pc = 0x4FF2F5;
                continue;
            }
            0x4FF2F5 => {
                self.m.w32(edi.wrapping_add(0x48), (0));
                pc = 0x4FF2FC;
                continue;
            }
            0x4FF2FC => {
                esi = self.m.r32(ebp.wrapping_add(0x14));
                eax = self.m.r32(esi.wrapping_add(8));
                ecx = self.m.r32(esi.wrapping_add(4));
                edx = self.m.r32(esi.wrapping_add(0x10));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0xC));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FF314);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ff390(&mut r) { self.gen_bt.push(0x4FF314); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FF280, 0x4FF314);
                let addo = eax;
                { let v = (self.m.r32(edi.wrapping_add(0xD4)).wrapping_add(eax)); self.m.w32(edi.wrapping_add(0xD4), v); }
                fl_a = self.m.r32(edi.wrapping_add(0xD4)); fl_b = addo;
                fl_a = self.m.r32(esi.wrapping_add(0x14)); fl_b = 0;
                if fl_a == fl_b { pc = 0x4FF384; continue; }
                pc = 0x4FF320;
                continue;
            }
            0x4FF320 => {
                eax = eax.wrapping_mul(0x64);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = self.m.r32(esi.wrapping_add(0x10)) as i32 as i64; if d == 0 { return Err(Gap::Insn(0x4FF324)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                ecx = 0;
                fl_a = 0; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx.wrapping_add(0x14);
                self.m.w32(esp.wrapping_add(0xC), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FF336);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x4FF336); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FF280, 0x4FF336);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x4FF384; continue; }
                pc = 0x4FF33A;
                continue;
            }
            0x4FF33A => {
                edx = self.m.r32(eax);
                edx = self.m.r32(edx.wrapping_add(8));
                ecx = esp.wrapping_add(8);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x408; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x1D; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FF350);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4FF350); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FF280, 0x4FF350);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4FF358 => {
                eax = self.m.r32(edi.wrapping_add(0xE0));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x4FF384; continue; }
                pc = 0x4FF362;
                continue;
            }
            0x4FF362 => {
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FF369);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546cd0(&mut r) { self.gen_bt.push(0x4FF369); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FF280, 0x4FF369);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x4FF384; continue; }
                pc = 0x4FF36D;
                continue;
            }
            0x4FF36D => {
                edx = self.m.r32(edi.wrapping_add(0xE0));
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FF37A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546d20(&mut r) { self.gen_bt.push(0x4FF37A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FF280, 0x4FF37A);
                self.m.w32(edi.wrapping_add(0xE0), (0));
                pc = 0x4FF384;
                continue;
            }
            0x4FF384 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4ff390 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4ff390(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FF390, 0);
        let mut pc = 0x4FF390u32;
        loop {
            match pc {
            0x4FF390 => {
                eax = self.m.r32(edi.wrapping_add(0x2C));
                fl_a = esp; fl_b = 0x10;
                esp = esp.wrapping_sub(0x10);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x1C));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x1C));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(eax.wrapping_add(0x5F0));
                esi = esi.wrapping_mul(ebx);
                let addo = 2;
                esi = esi.wrapping_add(2);
                fl_a = esi; fl_b = addo;
                fl_c = ((esi as u64) >> (32 - 17)) as u32 & 1;
                esi = esi.wrapping_shl(0x11 & 31);
                fl_a = esi; fl_b = 0;
                if fl_a != 0 { pc = 0x4FF3BD; continue; }
                pc = 0x4FF3B2;
                continue;
            }
            0x4FF3B2 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4FF3BD => {
                ecx = self.m.r32(edi.wrapping_add(0x84));
                fl_a = ecx; fl_b = self.m.r32(esp.wrapping_add(0x28));
                ecx = ecx.wrapping_sub(self.m.r32(esp.wrapping_add(0x28)));
                edx = self.m.r32(edi.wrapping_add(0x88));
                fl_a = edx; fl_b = self.m.r32(esp.wrapping_add(0x2C));
                edx = edx.wrapping_sub(self.m.r32(esp.wrapping_add(0x2C)));
                self.m.w32(esp.wrapping_add(0x10), (ecx));
                ecx = esp.wrapping_add(0x10);
                self.m.w32(esp.wrapping_add(0x14), (edx));
                edx = self.m.r32(eax.wrapping_add(0x5C4));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FF3E6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4FF3E6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FF390, 0x4FF3E6);
                fl_a = eax; fl_b = esi;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x4FF3B2; continue; }
                pc = 0x4FF3EA;
                continue;
            }
            0x4FF3EA => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esi; fl_b = eax;
                esi = esi.wrapping_sub(eax);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FF3F3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b3501(&mut r) { self.gen_bt.push(0x4FF3F3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FF390, 0x4FF3F3);
                ecx = eax;
                eax = ebx;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                esi = eax;
                esi = (esi >> 16) | (edx.wrapping_shl(16));
                fl_a = esi; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x4FF3B2; continue; }
                pc = 0x4FF406;
                continue;
            }
            0x4FF406 => {
                ebx = self.m.r32(edi.wrapping_add(0xCC));
                ecx = esi;
                ecx = ecx.wrapping_mul(self.m.r32(esp.wrapping_add(0x14)));
                eax = 0x66666667;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                fl_c = (((edx as i32) >> (1 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (1 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = edx;
                fl_c = (eax >> (31 - 1)) & 1;
                eax = (eax >> (0x1F & 31));
                fl_a = eax; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                { let p = (eax as i32 as i64) * (ebx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                ecx = eax;
                ecx = ecx.wrapping_mul(ebp);
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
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
                ecx = esi;
                ecx = ecx.wrapping_mul(self.m.r32(esp.wrapping_add(0x10)));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x66666667;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                fl_c = (((edx as i32) >> (1 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (1 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = edx;
                fl_c = (eax >> (31 - 1)) & 1;
                eax = (eax >> (0x1F & 31));
                fl_a = eax; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                { let p = (eax as i32 as i64) * (ebx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                ecx = eax;
                ecx = ecx.wrapping_mul(ebp);
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = 0x51EB851F;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = self.m.r32(edi);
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
                edx = self.m.r32(eax.wrapping_add(0x44));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FF485);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4FF485); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FF390, 0x4FF485);
                eax = esi;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4ff490 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4ff490(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FF490, 0);
        let mut pc = 0x4FF490u32;
        loop {
            match pc {
            0x4FF490 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                eax = self.m.r32(ebp.wrapping_add(0xC));
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                let addo = 0xFFFFFFFF;
                eax = eax.wrapping_add(0xFFFFFFFF);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 3;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a > fl_b { pc = 0x4FF674; continue; }
                pc = 0x4FF4AA;
                continue;
            }
            0x4FF4AA => {
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x4FF67C));
                continue;
            }
            0x4FF4B1 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x10)); fl_b = 0;
                if fl_a == fl_b { pc = 0x4FF610; continue; }
                pc = 0x4FF4BB;
                continue;
            }
            0x4FF4BB => {
                edi = self.m.r32(esi.wrapping_add(0x34));
                eax = self.m.r32(esi.wrapping_add(0x88));
                ecx = self.m.r32(esi.wrapping_add(0x84));
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(0x90)); fl_b = edx;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esi.wrapping_add(0xDC));
                edx = (edx & !0xFF) | ((((fl_a as i32) >= (fl_b as i32)) as u32) & 0xFF);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = eax; fl_b = 0x10000;
                eax = eax.wrapping_sub(0x10000);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = 0xFFFF0000;
                self.m.w32(esp.wrapping_add(0x14), (0));
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                edx = edx & 0xFFFE0000;
                fl_a = edx; fl_b = 0;
                let addo = 0x10000;
                edx = edx.wrapping_add(0x10000);
                fl_a = edx; fl_b = addo;
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x18), (edx));
                edx = self.m.r32(esi.wrapping_add(0x2C));
                edx = self.m.r32(edx.wrapping_add(0x528));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FF516);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb9d0(&mut r) { self.gen_bt.push(0x4FF516); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FF490, 0x4FF516);
                edi = eax;
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x4FF5B9; continue; }
                pc = 0x4FF520;
                continue;
            }
            0x4FF520 => {
                fl_a = edi; fl_b = self.m.r32(ebp.wrapping_add(8));
                if fl_a == fl_b { pc = 0x4FF56B; continue; }
                pc = 0x4FF525;
                continue;
            }
            0x4FF525 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 0x1B2;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4FF56B; continue; }
                pc = 0x4FF537;
                continue;
            }
            0x4FF537 => {
                eax = self.m.r32(ebp.wrapping_add(0xC));
                edx = self.m.r32(edi);
                edx = self.m.r32(edx.wrapping_add(0x1C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FF545);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4FF545); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FF490, 0x4FF545);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x4FF56B; continue; }
                pc = 0x4FF549;
                continue;
            }
            0x4FF549 => {
                fl_a = self.m.r32(esi.wrapping_add(0x20)); fl_b = 0x12;
                if fl_a != fl_b { pc = 0x4FF555; continue; }
                pc = 0x4FF54F;
                continue;
            }
            0x4FF54F => {
                fl_a = self.m.r32(edi.wrapping_add(0x30)); fl_b = 3;
                if fl_a == fl_b { pc = 0x4FF580; continue; }
                pc = 0x4FF555;
                continue;
            }
            0x4FF555 => {
                eax = self.m.r32(esp.wrapping_add(8));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 2;
                self.m.w32(esp.wrapping_add(8), (eax));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4FF674; continue; }
                pc = 0x4FF569;
                continue;
            }
            0x4FF569 => {
                pc = 0x4FF580;
                continue;
            }
            0x4FF56B => {
                fl_a = ebx & ebx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x4FF610; continue; }
                pc = 0x4FF573;
                continue;
            }
            0x4FF573 => {
                ebx = 0x10000;
                self.m.w32(esp.wrapping_add(8), (0));
                pc = 0x4FF580;
                continue;
            }
            0x4FF580 => {
                edi = self.m.r32(esi.wrapping_add(0x34));
                eax = self.m.r32(esi.wrapping_add(0x88));
                ecx = self.m.r32(esi.wrapping_add(0x84));
                let addo = self.m.r32(esp.wrapping_add(0xC));
                ecx = ecx.wrapping_add(self.m.r32(esp.wrapping_add(0xC)));
                fl_a = ecx; fl_b = addo;
                edx = self.m.r32(esi.wrapping_add(0x2C));
                edx = self.m.r32(edx.wrapping_add(0x528));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esi.wrapping_add(0xDC));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = ebx;
                eax = eax.wrapping_add(ebx);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FF5AF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb9d0(&mut r) { self.gen_bt.push(0x4FF5AF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FF490, 0x4FF5AF);
                edi = eax;
                fl_a = edi & edi; fl_b = 0;
                if fl_a != 0 { pc = 0x4FF520; continue; }
                pc = 0x4FF5B9;
                continue;
            }
            0x4FF5B9 => {
                eax = self.m.r32(esp.wrapping_add(0xC));
                let addo = eax;
                { let v = (self.m.r32(esi.wrapping_add(0x84)).wrapping_add(eax)); self.m.w32(esi.wrapping_add(0x84), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x84)); fl_b = addo;
                let addo = ebx;
                { let v = (self.m.r32(esi.wrapping_add(0x88)).wrapping_add(ebx)); self.m.w32(esi.wrapping_add(0x88), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x88)); fl_b = addo;
                fl_a = self.m.r32(esi.wrapping_add(0xAC)); fl_b = 0;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x4FF5DC; continue; }
                pc = 0x4FF5D2;
                continue;
            }
            0x4FF5D2 => {
                self.m.w32(esi.wrapping_add(0xAC), (0));
                pc = 0x4FF5DC;
                continue;
            }
            0x4FF5DC => {
                ecx = self.m.r32(esi.wrapping_add(0x74));
                eax = ecx;
                fl_c = ((eax as u64) >> (32 - 4)) as u32 & 1;
                eax = eax.wrapping_shl(4 & 31);
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 0x1F;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                ecx = eax;
                eax = self.m.r32(esi.wrapping_add(0x90));
                fl_c = (((ecx as i32) >> (5 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (5 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x90), (eax));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4FF610 => {
                eax = self.m.r32(esi.wrapping_add(0x90));
                { let p = (eax as i32 as i64) * (self.m.r32(esi.wrapping_add(0x6C)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                self.m.w32(esi.wrapping_add(0x90), (eax));
                eax = self.m.r32(esi.wrapping_add(0x94));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let p = (eax as i32 as i64) * (self.m.r32(esi.wrapping_add(0x74)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x94), (eax));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4FF646 => {
                eax = self.m.r32(esi.wrapping_add(0x90));
                { let p = (eax as i32 as i64) * (self.m.r32(esi.wrapping_add(0x74)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x90), (eax));
                eax = self.m.r32(esi.wrapping_add(0x94));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let p = (eax as i32 as i64) * (self.m.r32(esi.wrapping_add(0x70)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                self.m.w32(esi.wrapping_add(0x94), (eax));
                pc = 0x4FF674;
                continue;
            }
            0x4FF674 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4ff690 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4ff690(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FF690, 0);
        let mut pc = 0x4FF690u32;
        loop {
            match pc {
            0x4FF690 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                eax = self.m.r32(esi.wrapping_add(0x40));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FF6A0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ff490(&mut r) { self.gen_bt.push(0x4FF6A0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FF690, 0x4FF6A0);
                eax = self.m.r32(esi.wrapping_add(0x94));
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ebp = eax;
                eax = self.m.r32(esi.wrapping_add(0x90));
                ebp = ebp ^ edx;
                fl_a = ebp; fl_b = 0;
                fl_a = ebp; fl_b = edx;
                ebp = ebp.wrapping_sub(edx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = self.m.r32(ecx.wrapping_add(0x528));
                let addo = eax;
                ebp = ebp.wrapping_add(eax);
                fl_a = ebp; fl_b = addo;
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ebp; fl_b = self.m.r32(edx.wrapping_add(0x23C));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4FF6D9; continue; }
                pc = 0x4FF6CD;
                continue;
            }
            0x4FF6CD => {
                self.m.w32(esi.wrapping_add(0x94), (ebx));
                self.m.w32(esi.wrapping_add(0x90), (ebx));
                pc = 0x4FF6D9;
                continue;
            }
            0x4FF6D9 => {
                eax = self.m.r32(edi.wrapping_add(0x94));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                esi = eax;
                eax = self.m.r32(edi.wrapping_add(0x90));
                esi = esi ^ edx;
                fl_a = esi; fl_b = 0;
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                let addo = eax;
                esi = esi.wrapping_add(eax);
                fl_a = esi; fl_b = addo;
                eax = self.m.r32(ecx.wrapping_add(0x528));
                fl_a = esi; fl_b = self.m.r32(eax.wrapping_add(0x23C));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4FF70D; continue; }
                pc = 0x4FF701;
                continue;
            }
            0x4FF701 => {
                self.m.w32(edi.wrapping_add(0x94), (ebx));
                self.m.w32(edi.wrapping_add(0x90), (ebx));
                pc = 0x4FF70D;
                continue;
            }
            0x4FF70D => {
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

    /// WA 0x4ff720 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4ff720(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FF720, 0);
        let mut pc = 0x4FF720u32;
        loop {
            match pc {
            0x4FF720 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_add(0xC));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0xFFFFFFFF;
                eax = eax.wrapping_add(0xFFFFFFFF);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 3;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(ebp.wrapping_add(8));
                esi = ecx;
                if fl_a > fl_b { pc = 0x4FF907; continue; }
                pc = 0x4FF73E;
                continue;
            }
            0x4FF73E => {
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x4FF9D8));
                continue;
            }
            0x4FF745 => {
                eax = self.m.r32(edi.wrapping_add(0x90));
                { let p = (eax as i32 as i64) * (self.m.r32(edi.wrapping_add(0x4C)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                ecx = eax;
                eax = self.m.r32(esi.wrapping_add(0x90));
                ecx = (ecx >> 16) | (edx.wrapping_shl(16));
                fl_a = ecx; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let p = (eax as i32 as i64) * (self.m.r32(esi.wrapping_add(0x4C)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                ebx = eax;
                eax = self.m.r32(edi.wrapping_add(0x94));
                ebx = (ebx >> 16) | (edx.wrapping_shl(16));
                fl_a = ebx; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let p = (eax as i32 as i64) * (self.m.r32(esi.wrapping_add(0x74)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                self.m.w32(edi.wrapping_add(0x94), (eax));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = self.m.r32(esi.wrapping_add(0x2C));
                edx = self.m.r32(edx.wrapping_add(0x528));
                fl_a = eax; fl_b = self.m.r32(edx.wrapping_add(0x234));
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4FF7A3; continue; }
                pc = 0x4FF799;
                continue;
            }
            0x4FF799 => {
                self.m.w32(edi.wrapping_add(0x94), (0));
                pc = 0x4FF7A3;
                continue;
            }
            0x4FF7A3 => {
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x4FF7AC; continue; }
                pc = 0x4FF7A7;
                continue;
            }
            0x4FF7A7 => {
                edx = edx | 0xFFFFFFFF;
                fl_a = edx; fl_b = 0;
                pc = 0x4FF7B3;
                continue;
            }
            0x4FF7AC => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx & ecx; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                pc = 0x4FF7B3;
                continue;
            }
            0x4FF7B3 => {
                fl_a = ebx & ebx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x4FF7BC; continue; }
                pc = 0x4FF7B7;
                continue;
            }
            0x4FF7B7 => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x4FF7C3;
                continue;
            }
            0x4FF7BC => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ebx & ebx; fl_b = 0;
                eax = (eax & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                pc = 0x4FF7C3;
                continue;
            }
            0x4FF7C3 => {
                fl_a = edx; fl_b = eax;
                if fl_a != fl_b { pc = 0x4FF7EB; continue; }
                pc = 0x4FF7C7;
                continue;
            }
            0x4FF7C7 => {
                eax = self.m.r32(esi.wrapping_add(0x90));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ebx = eax;
                eax = self.m.r32(edi.wrapping_add(0x90));
                ebx = ebx ^ edx;
                fl_a = ebx; fl_b = 0;
                fl_a = ebx; fl_b = edx;
                ebx = ebx.wrapping_sub(edx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = eax; fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x4FF9C9; continue; }
                pc = 0x4FF7E7;
                continue;
            }
            0x4FF7E7 => {
                ebx = self.m.r32(esp.wrapping_add(0xC));
                pc = 0x4FF7EB;
                continue;
            }
            0x4FF7EB => {
                fl_a = ecx; fl_b = ebx;
                ecx = ecx.wrapping_sub(ebx);
                eax = ecx;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = self.m.r32(esi.wrapping_add(0x2C));
                edx = self.m.r32(edx.wrapping_add(0x528));
                fl_a = eax; fl_b = self.m.r32(edx.wrapping_add(0x234));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4FF820; continue; }
                pc = 0x4FF805;
                continue;
            }
            0x4FF805 => {
                eax = ecx;
                ecx = 0x8000;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0xC), (eax));
                ebx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x4FF90D;
                continue;
            }
            0x4FF820 => {
                self.m.w32(esp.wrapping_add(0xC), (ecx));
                ebx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x4FF90D;
                continue;
            }
            0x4FF82B => {
                eax = self.m.r32(edi.wrapping_add(0x94));
                { let p = (eax as i32 as i64) * (self.m.r32(edi.wrapping_add(0x4C)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                ebx = eax;
                eax = self.m.r32(esi.wrapping_add(0x94));
                ebx = (ebx >> 16) | (edx.wrapping_shl(16));
                fl_a = ebx; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let p = (eax as i32 as i64) * (self.m.r32(esi.wrapping_add(0x4C)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                ecx = eax;
                eax = self.m.r32(edi.wrapping_add(0x90));
                ecx = (ecx >> 16) | (edx.wrapping_shl(16));
                fl_a = ecx; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let p = (eax as i32 as i64) * (self.m.r32(esi.wrapping_add(0x74)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                self.m.w32(edi.wrapping_add(0x90), (eax));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = self.m.r32(esi.wrapping_add(0x2C));
                edx = self.m.r32(edx.wrapping_add(0x528));
                fl_a = eax; fl_b = self.m.r32(edx.wrapping_add(0x234));
                self.m.w32(esp.wrapping_add(0xC), (ecx));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4FF889; continue; }
                pc = 0x4FF87F;
                continue;
            }
            0x4FF87F => {
                self.m.w32(edi.wrapping_add(0x90), (0));
                pc = 0x4FF889;
                continue;
            }
            0x4FF889 => {
                fl_a = ebx & ebx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x4FF892; continue; }
                pc = 0x4FF88D;
                continue;
            }
            0x4FF88D => {
                edx = edx | 0xFFFFFFFF;
                fl_a = edx; fl_b = 0;
                pc = 0x4FF899;
                continue;
            }
            0x4FF892 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ebx & ebx; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                pc = 0x4FF899;
                continue;
            }
            0x4FF899 => {
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x4FF8A2; continue; }
                pc = 0x4FF89D;
                continue;
            }
            0x4FF89D => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x4FF8A9;
                continue;
            }
            0x4FF8A2 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx & ecx; fl_b = 0;
                eax = (eax & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                pc = 0x4FF8A9;
                continue;
            }
            0x4FF8A9 => {
                fl_a = edx; fl_b = eax;
                if fl_a != fl_b { pc = 0x4FF8D1; continue; }
                pc = 0x4FF8AD;
                continue;
            }
            0x4FF8AD => {
                eax = self.m.r32(edi.wrapping_add(0x94));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ecx = eax;
                eax = self.m.r32(esi.wrapping_add(0x94));
                ecx = ecx ^ edx;
                fl_a = ecx; fl_b = 0;
                fl_a = ecx; fl_b = edx;
                ecx = ecx.wrapping_sub(edx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = ecx; fl_b = eax;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x4FF9C9; continue; }
                pc = 0x4FF8CD;
                continue;
            }
            0x4FF8CD => {
                ecx = self.m.r32(esp.wrapping_add(0xC));
                pc = 0x4FF8D1;
                continue;
            }
            0x4FF8D1 => {
                fl_a = ebx; fl_b = ecx;
                ebx = ebx.wrapping_sub(ecx);
                eax = ebx;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(edx.wrapping_add(0x528));
                fl_a = eax; fl_b = self.m.r32(ecx.wrapping_add(0x234));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4FF8FD; continue; }
                pc = 0x4FF8EB;
                continue;
            }
            0x4FF8EB => {
                eax = ebx;
                edx = 0x8000;
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                ebx = eax;
                ebx = (ebx >> 16) | (edx.wrapping_shl(16));
                fl_a = ebx; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                pc = 0x4FF8FD;
                continue;
            }
            0x4FF8FD => {
                self.m.w32(esp.wrapping_add(0xC), (0));
                pc = 0x4FF90D;
                continue;
            }
            0x4FF907 => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                pc = 0x4FF90D;
                continue;
            }
            0x4FF90D => {
                eax = self.m.r32(esi.wrapping_add(0x4C));
                ecx = self.m.r32(esp.wrapping_add(0xC));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FF91B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b3501(&mut r) { self.gen_bt.push(0x4FF91B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FF720, 0x4FF91B);
                edx = self.m.r32(esi.wrapping_add(0x4C));
                let addo = eax;
                { let v = (self.m.r32(esi.wrapping_add(0x90)).wrapping_add(eax)); self.m.w32(esi.wrapping_add(0x90), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x90)); fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FF92B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b3501(&mut r) { self.gen_bt.push(0x4FF92B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FF720, 0x4FF92B);
                let addo = eax;
                { let v = (self.m.r32(esi.wrapping_add(0x94)).wrapping_add(eax)); self.m.w32(esi.wrapping_add(0x94), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x94)); fl_b = addo;
                eax = self.m.r32(edi.wrapping_add(0x4C));
                ecx = self.m.r32(esp.wrapping_add(0xC));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FF93F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b3501(&mut r) { self.gen_bt.push(0x4FF93F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FF720, 0x4FF93F);
                edx = self.m.r32(edi.wrapping_add(0x4C));
                fl_a = self.m.r32(edi.wrapping_add(0x90)); fl_b = eax;
                { let v = (self.m.r32(edi.wrapping_add(0x90)).wrapping_sub(eax)); self.m.w32(edi.wrapping_add(0x90), v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FF94F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b3501(&mut r) { self.gen_bt.push(0x4FF94F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FF720, 0x4FF94F);
                fl_a = self.m.r32(edi.wrapping_add(0x94)); fl_b = eax;
                { let v = (self.m.r32(edi.wrapping_add(0x94)).wrapping_sub(eax)); self.m.w32(edi.wrapping_add(0x94), v); }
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
                edx = self.m.r32(esi.wrapping_add(0x2C));
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                eax = self.m.r32(edx.wrapping_add(0x528));
                fl_a = ecx; fl_b = self.m.r32(eax.wrapping_add(0x23C));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4FF990; continue; }
                pc = 0x4FF980;
                continue;
            }
            0x4FF980 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(edi.wrapping_add(0x94), (ecx));
                self.m.w32(edi.wrapping_add(0x90), (ecx));
                pc = 0x4FF992;
                continue;
            }
            0x4FF990 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x4FF992;
                continue;
            }
            0x4FF992 => {
                eax = self.m.r32(esi.wrapping_add(0x94));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edi = eax;
                eax = self.m.r32(esi.wrapping_add(0x90));
                edi = edi ^ edx;
                fl_a = edi; fl_b = 0;
                fl_a = edi; fl_b = edx;
                edi = edi.wrapping_sub(edx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = self.m.r32(esi.wrapping_add(0x2C));
                let addo = eax;
                edi = edi.wrapping_add(eax);
                fl_a = edi; fl_b = addo;
                eax = self.m.r32(edx.wrapping_add(0x528));
                fl_a = edi; fl_b = self.m.r32(eax.wrapping_add(0x23C));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4FF9C9; continue; }
                pc = 0x4FF9BD;
                continue;
            }
            0x4FF9BD => {
                self.m.w32(esi.wrapping_add(0x94), (ecx));
                self.m.w32(esi.wrapping_add(0x90), (ecx));
                pc = 0x4FF9C9;
                continue;
            }
            0x4FF9C9 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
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

    /// WA 0x4ff9f0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4ff9f0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FF9F0, 0);
        let mut pc = 0x4FF9F0u32;
        loop {
            match pc {
            0x4FF9F0 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(eax.wrapping_add(0x20));
                fl_a = esi; fl_b = 0xF;
                if fl_a == fl_b { pc = 0x4FFA5B; continue; }
                pc = 0x4FF9F9;
                continue;
            }
            0x4FF9F9 => {
                fl_a = esi; fl_b = 0x15;
                if fl_a == fl_b { pc = 0x4FFA5B; continue; }
                pc = 0x4FF9FE;
                continue;
            }
            0x4FF9FE => {
                fl_a = esi; fl_b = 0x1E;
                if fl_a == fl_b { pc = 0x4FFA5B; continue; }
                pc = 0x4FFA03;
                continue;
            }
            0x4FFA03 => {
                fl_a = self.m.r32(eax.wrapping_add(0x58)); fl_b = 0x10000;
                if fl_a != fl_b { pc = 0x4FFA34; continue; }
                pc = 0x4FFA0C;
                continue;
            }
            0x4FFA0C => {
                ecx = self.m.r32(eax.wrapping_add(0x2C));
                ecx = self.m.r32(ecx.wrapping_add(0x24));
                edx = self.m.r32(ecx.wrapping_add(0xD9B8));
                fl_a = edx & edx; fl_b = 0;
                if fl_a == 0 { pc = 0x4FFA34; continue; }
                pc = 0x4FFA1C;
                continue;
            }
            0x4FFA1C => {
                fl_a = (((self.m.r8(ecx.wrapping_add(0xD9BC)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x4FFA2A; continue; }
                pc = 0x4FFA25;
                continue;
            }
            0x4FFA25 => {
                fl_a = esi; fl_b = 0x12;
                if fl_a == fl_b { pc = 0x4FFA34; continue; }
                pc = 0x4FFA2A;
                continue;
            }
            0x4FFA2A => {
                ecx = 0x10000;
                fl_a = ecx; fl_b = edx;
                ecx = ecx.wrapping_sub(edx);
                self.m.w32(eax.wrapping_add(0x58), (ecx));
                pc = 0x4FFA34;
                continue;
            }
            0x4FFA34 => {
                fl_a = self.m.r32(eax.wrapping_add(0x5C)); fl_b = 0;
                if fl_a != fl_b { pc = 0x4FFA5B; continue; }
                pc = 0x4FFA3A;
                continue;
            }
            0x4FFA3A => {
                edx = self.m.r32(eax.wrapping_add(0x2C));
                ecx = self.m.r32(edx.wrapping_add(0x24));
                edx = self.m.r32(ecx.wrapping_add(0xD9C0));
                fl_a = edx & edx; fl_b = 0;
                if fl_a == 0 { pc = 0x4FFA5B; continue; }
                pc = 0x4FFA4A;
                continue;
            }
            0x4FFA4A => {
                fl_a = (((self.m.r8(ecx.wrapping_add(0xD9C4)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x4FFA58; continue; }
                pc = 0x4FFA53;
                continue;
            }
            0x4FFA53 => {
                fl_a = esi; fl_b = 0x12;
                if fl_a == fl_b { pc = 0x4FFA5B; continue; }
                pc = 0x4FFA58;
                continue;
            }
            0x4FFA58 => {
                self.m.w32(eax.wrapping_add(0x5C), (edx));
                pc = 0x4FFA5B;
                continue;
            }
            0x4FFA5B => {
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

    /// WA 0x4ffa60 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4ffa60(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FFA60, 0);
        let mut pc = 0x4FFA60u32;
        loop {
            match pc {
            0x4FFA60 => {
                let addo = eax;
                { let v = (self.m.r32(esi.wrapping_add(0x90)).wrapping_add(eax)); self.m.w32(esi.wrapping_add(0x90), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x90)); fl_b = addo;
                let addo = ecx;
                { let v = (self.m.r32(esi.wrapping_add(0x94)).wrapping_add(ecx)); self.m.w32(esi.wrapping_add(0x94), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x94)); fl_b = addo;
                edx = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(esi.wrapping_add(0x90));
                self.m.w32(esi.wrapping_add(0x60), (0));
                ecx = self.m.r32(edx.wrapping_add(0x24));
                fl_a = (((self.m.r8(ecx.wrapping_add(0xD9B3)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esi.wrapping_add(0x94));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == fl_b { pc = 0x4FFAB6; continue; }
                pc = 0x4FFA90;
                continue;
            }
            0x4FFA90 => {
                ecx = self.m.r32(esi.wrapping_add(0x58));
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x90), (eax));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = ebx;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x94), (eax));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4FFAB6 => {
                edi = self.m.r32(esi.wrapping_add(0x58));
                { let p = (eax as i32 as i64) * (edi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FFAC9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db650(&mut r) { self.gen_bt.push(0x4FFAC9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FFA60, 0x4FFAC9);
                self.m.w32(esi.wrapping_add(0x90), (eax));
                eax = ebx;
                { let p = (eax as i32 as i64) * (edi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FFAE1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db650(&mut r) { self.gen_bt.push(0x4FFAE1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FFA60, 0x4FFAE1);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(esi.wrapping_add(0x94), (eax));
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

    /// WA 0x4ffaf0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4ffaf0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FFAF0, 0);
        let mut pc = 0x4FFAF0u32;
        loop {
            match pc {
            0x4FFAF0 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                fl_a = esp; fl_b = 0x30;
                esp = esp.wrapping_sub(0x30);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(edi.wrapping_add(0x24));
                fl_a = (((self.m.r8(eax.wrapping_add(0xD9C5)) as u32)) & 0xFF); fl_b = ((2) & 0xFF);
                self.m.w32(esp.wrapping_add(0x18), (eax));
                if fl_a < fl_b { pc = 0x4FFDA3; continue; }
                pc = 0x4FFB12;
                continue;
            }
            0x4FFB12 => {
                fl_a = self.m.r32(ebp.wrapping_add(0xC)); fl_b = 0;
                if fl_a != fl_b { pc = 0x4FFB3C; continue; }
                pc = 0x4FFB18;
                continue;
            }
            0x4FFB18 => {
                fl_a = self.m.r32(ebp.wrapping_add(8)); fl_b = 0;
                if fl_a != fl_b { pc = 0x4FFB3C; continue; }
                pc = 0x4FFB1E;
                continue;
            }
            0x4FFB1E => {
                fl_a = self.m.r32(ebp.wrapping_add(0x14)); fl_b = 0;
                if fl_a != fl_b { pc = 0x4FFB3C; continue; }
                pc = 0x4FFB24;
                continue;
            }
            0x4FFB24 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((self.m.r8(eax.wrapping_add(0xD9C6)) as u32)) & 0xFF); fl_b = (((ecx & 0xFF)) & 0xFF);
                ecx = (ecx & !0xFF) | (((fl_a != fl_b) as u32) & 0xFF);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                eax = ecx;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4FFB3C => {
                ecx = edi;
                eax = self.m.r32(ecx.wrapping_add(0x77C0));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edi = eax;
                eax = self.m.r32(esi.wrapping_add(0x84));
                ebx = edx;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = edi; fl_b = eax;
                edi = edi.wrapping_sub(eax);
                eax = self.m.r32(ecx.wrapping_add(0x77C4));
                { let c = (fl_a < fl_b) as u32; let a = ebx; let b = edx; fl_a = a; fl_b = b; fl_c = c; }
                ebx = fl_a.wrapping_sub(fl_b).wrapping_sub(fl_c);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ecx = eax;
                eax = self.m.r32(esi.wrapping_add(0x88));
                self.m.w32(esp.wrapping_add(0x14), (edx));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                eax = self.m.r32(esp.wrapping_add(0x14));
                { let c = (fl_a < fl_b) as u32; let a = eax; let b = edx; fl_a = a; fl_b = b; fl_c = c; }
                eax = fl_a.wrapping_sub(fl_b).wrapping_sub(fl_c);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x30), (edi));
                self.m.w32(esp.wrapping_add(0x34), (ebx));
                self.m.w32(esp.wrapping_add(0x38), (ecx));
                self.m.w32(esp.wrapping_add(0x3C), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FFB99);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db610(&mut r) { self.gen_bt.push(0x4FFB99); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FFAF0, 0x4FFB99);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edx;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                self.m.w32(esp.wrapping_add(0x20), (ecx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FFBAC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db610(&mut r) { self.gen_bt.push(0x4FFBAC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FFAF0, 0x4FFBAC);
                ecx = self.m.r32(esp.wrapping_add(0xC));
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                eax = self.m.r32(esp.wrapping_add(0x10));
                eax = eax.wrapping_add(edx).wrapping_add((fl_a < fl_b) as u32);
                self.m.w32(esp.wrapping_add(0x10), (ecx));
                self.m.w32(esp.wrapping_add(0x14), (eax));
                { let v = ({ let a = esp.wrapping_add(0x10); ((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) as i64 as f64 }); self.fpu.push(v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FFBC9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_606210(&mut r) { self.gen_bt.push(0x4FFBC9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FFAF0, 0x4FFBC9);
                edx = self.m.r32(esp.wrapping_add(0x18));
                fl_a = (((self.m.r8(edx.wrapping_add(0xD9B1)) as u32)) & 0xFF); fl_b = ((0xA) & 0xFF);
                if fl_a == fl_b { pc = 0x4FFBDE; continue; }
                pc = 0x4FFBD6;
                continue;
            }
            0x4FFBD6 => {
                { let v = ((self.fpu[self.fpu.len() - 1 - 0]) as f32).to_bits(); self.m.w32(esp.wrapping_add(0x18), v); }
                self.fpu.pop();
                { let v = (f32::from_bits(self.m.r32(esp.wrapping_add(0x18))) as f64); self.fpu.push(v); }
                pc = 0x4FFBDE;
                continue;
            }
            0x4FFBDE => {
                self.fpu.push(0.0);
                { let a = self.fpu[self.fpu.len() - 1 - 0]; let b = self.fpu[self.fpu.len() - 1 - 1]; self.fpu_sw = if a > b { 0 } else if a < b { 0x100 } else if a == b { 0x4000 } else { 0x4500 }; }
                self.fpu.pop();
                eax = (eax & !0xFFFF) | ((self.fpu_sw) & 0xFFFF);
                fl_a = ((((eax >> 8) & 0xFF) & 0x44) & 0xFF); fl_b = 0;
                if ((fl_a as u8).count_ones() % 2 == 0) == true { pc = 0x4FFC12; continue; }
                pc = 0x4FFBE9;
                continue;
            }
            0x4FFBE9 => {
                eax = self.m.r32(ebp.wrapping_add(0x14));
                { let v = self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 0] = v; }
                self.fpu.pop();
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x4FFBF6; continue; }
                pc = 0x4FFBF2;
                continue;
            }
            0x4FFBF2 => {
                self.fpu.push(0.0);
                { let v = ((self.fpu[self.fpu.len() - 1 - 0]) as f32).to_bits(); self.m.w32(eax, v); }
                self.fpu.pop();
                pc = 0x4FFBF6;
                continue;
            }
            0x4FFBF6 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((self.m.r8(ecx.wrapping_add(0xD9C6)) as u32)) & 0xFF); fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | (((fl_a != fl_b) as u32) & 0xFF);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4FFC12 => {
                edx = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(edx.wrapping_add(0x24));
                ebx = (ebx & !0xFF) | (((self.m.r8(eax.wrapping_add(0xD9B0)) as u32)) & 0xFF);
                fl_a = (((self.m.r8(eax.wrapping_add(0xD9C5)) as u32)) & 0xFF); fl_b = ((3) & 0xFF);
                eax = edx;
                ecx = self.m.r32(eax.wrapping_add(0x528));
                edx = self.m.r32(eax.wrapping_add(0x24));
                eax = self.m.r32(ecx.wrapping_add(0x22C));
                self.m.w8(esp.wrapping_add(0xB), ((ebx & 0xFF)) as u8);
                if fl_a != fl_b { pc = 0x4FFC6A; continue; }
                pc = 0x4FFC3C;
                continue;
            }
            0x4FFC3C => {
                { let p = (eax as i32 as i64) * (self.m.r32(edx.wrapping_add(0xD9C8)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                fl_a = (((ebx & 0xFF) & (ebx & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w32(esp.wrapping_add(0x18), (eax));
                self.m.w32(esp.wrapping_add(0x1C), (edx));
                { let v = ({ let a = esp.wrapping_add(0x18); ((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) as i64 as f64 }); self.fpu.push(v); }
                { let v = self.fpu[self.fpu.len() - 1 - 1] / self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 1] = v; }
                if fl_a == 0 { pc = 0x4FFC63; continue; }
                pc = 0x4FFC54;
                continue;
            }
            0x4FFC54 => {
                { let v = ((self.fpu[self.fpu.len() - 1 - 0]) as f32).to_bits(); self.m.w32(esp.wrapping_add(0x18), v); }
                self.fpu.pop();
                { let v = (f32::from_bits(self.m.r32(esp.wrapping_add(0x18))) as f64); self.fpu.push(v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FFC61);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db596(&mut r) { self.gen_bt.push(0x4FFC61); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FFAF0, 0x4FFC61);
                pc = 0x4FFC7E;
                continue;
            }
            0x4FFC63 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FFC68);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db596(&mut r) { self.gen_bt.push(0x4FFC68); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FFAF0, 0x4FFC68);
                pc = 0x4FFC7E;
                continue;
            }
            0x4FFC6A => {
                { let p = (eax as i32 as i64) * (self.m.r32(edx.wrapping_add(0xD9C8)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FFC7E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db650(&mut r) { self.gen_bt.push(0x4FFC7E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FFAF0, 0x4FFC7E);
                pc = 0x4FFC7E;
                continue;
            }
            0x4FFC7E => {
                fl_a = self.m.r32(ebp.wrapping_add(8)); fl_b = 0;
                self.m.w32(esp.wrapping_add(0x10), (eax));
                self.m.w32(esp.wrapping_add(0x14), (edx));
                if fl_a == fl_b { pc = 0x4FFD19; continue; }
                pc = 0x4FFC90;
                continue;
            }
            0x4FFC90 => {
                ecx = self.m.r32(esp.wrapping_add(0x24));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x24));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FFCA1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db610(&mut r) { self.gen_bt.push(0x4FFCA1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FFAF0, 0x4FFCA1);
                fl_a = (((ebx & 0xFF) & (ebx & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w32(esp.wrapping_add(0x20), (eax));
                self.m.w32(esp.wrapping_add(0x24), (edx));
                { let v = ({ let a = esp.wrapping_add(0x20); ((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) as i64 as f64 }); self.fpu.push(v); }
                { let v = self.fpu[self.fpu.len() - 1 - 1] / self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 1] = v; }
                if fl_a == 0 { pc = 0x4FFCC2; continue; }
                pc = 0x4FFCB3;
                continue;
            }
            0x4FFCB3 => {
                { let v = ((self.fpu[self.fpu.len() - 1 - 0]) as f32).to_bits(); self.m.w32(esp.wrapping_add(0x18), v); }
                self.fpu.pop();
                { let v = (f32::from_bits(self.m.r32(esp.wrapping_add(0x18))) as f64); self.fpu.push(v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FFCC0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db596(&mut r) { self.gen_bt.push(0x4FFCC0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FFAF0, 0x4FFCC0);
                pc = 0x4FFCC7;
                continue;
            }
            0x4FFCC2 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FFCC7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db596(&mut r) { self.gen_bt.push(0x4FFCC7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FFAF0, 0x4FFCC7);
                pc = 0x4FFCC7;
                continue;
            }
            0x4FFCC7 => {
                self.m.w32(esp.wrapping_add(0x20), (eax));
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = edx;
                edx = self.m.r32(eax.wrapping_add(0x528));
                eax = self.m.r32(edx.wrapping_add(0x230));
                eax = eax.wrapping_mul(self.m.r32(esi.wrapping_add(0x5C)));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x24));
                edi = eax;
                eax = self.m.r32(esi.wrapping_add(0x60));
                ebx = edx;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FFCF6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db610(&mut r) { self.gen_bt.push(0x4FFCF6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FFAF0, 0x4FFCF6);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = eax;
                edi = edi.wrapping_add(eax);
                fl_a = edi; fl_b = addo;
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = ebx.wrapping_add(edx).wrapping_add((fl_a < fl_b) as u32);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FFD08);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db650(&mut r) { self.gen_bt.push(0x4FFD08); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FFAF0, 0x4FFD08);
                edx = self.m.r32(ebp.wrapping_add(8));
                ebx = (ebx & !0xFF) | (((self.m.r8(esp.wrapping_add(0xB)) as u32)) & 0xFF);
                self.m.w32(edx, (eax));
                eax = self.m.r32(esp.wrapping_add(0x10));
                edx = self.m.r32(esp.wrapping_add(0x14));
                pc = 0x4FFD19;
                continue;
            }
            0x4FFD19 => {
                fl_a = self.m.r32(ebp.wrapping_add(0xC)); fl_b = 0;
                if fl_a == fl_b { pc = 0x4FFD7A; continue; }
                pc = 0x4FFD1F;
                continue;
            }
            0x4FFD1F => {
                ecx = self.m.r32(esp.wrapping_add(0x2C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x2C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FFD30);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db610(&mut r) { self.gen_bt.push(0x4FFD30); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FFAF0, 0x4FFD30);
                fl_a = (((ebx & 0xFF) & (ebx & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w32(esp.wrapping_add(0x28), (eax));
                self.m.w32(esp.wrapping_add(0x2C), (edx));
                { let v = ({ let a = esp.wrapping_add(0x28); ((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) as i64 as f64 }); self.fpu.push(v); }
                { let v = self.fpu[self.fpu.len() - 1 - 1] / self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 1] = v; }
                if fl_a == 0 { pc = 0x4FFD51; continue; }
                pc = 0x4FFD42;
                continue;
            }
            0x4FFD42 => {
                { let v = ((self.fpu[self.fpu.len() - 1 - 0]) as f32).to_bits(); self.m.w32(esp.wrapping_add(0x18), v); }
                self.fpu.pop();
                { let v = (f32::from_bits(self.m.r32(esp.wrapping_add(0x18))) as f64); self.fpu.push(v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FFD4F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db596(&mut r) { self.gen_bt.push(0x4FFD4F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FFAF0, 0x4FFD4F);
                pc = 0x4FFD56;
                continue;
            }
            0x4FFD51 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FFD56);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db596(&mut r) { self.gen_bt.push(0x4FFD56); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FFAF0, 0x4FFD56);
                pc = 0x4FFD56;
                continue;
            }
            0x4FFD56 => {
                ecx = eax;
                eax = self.m.r32(esi.wrapping_add(0x60));
                edi = edx;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FFD67);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db610(&mut r) { self.gen_bt.push(0x4FFD67); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FFAF0, 0x4FFD67);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FFD75);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db650(&mut r) { self.gen_bt.push(0x4FFD75); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FFAF0, 0x4FFD75);
                edx = self.m.r32(ebp.wrapping_add(0xC));
                self.m.w32(edx, (eax));
                pc = 0x4FFD7A;
                continue;
            }
            0x4FFD7A => {
                eax = self.m.r32(ebp.wrapping_add(0x14));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x4FFD85; continue; }
                pc = 0x4FFD81;
                continue;
            }
            0x4FFD81 => {
                { let v = ((self.fpu[self.fpu.len() - 1 - 0]) as f32).to_bits(); self.m.w32(eax, v); }
                self.fpu.pop();
                pc = 0x4FFD87;
                continue;
            }
            0x4FFD85 => {
                { let v = self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 0] = v; }
                self.fpu.pop();
                pc = 0x4FFD87;
                continue;
            }
            0x4FFD87 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ecx.wrapping_add(0xD9C8)); fl_b = eax;
                eax = (eax & !0xFF) | ((((fl_a as i32) <= (fl_b as i32)) as u32) & 0xFF);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4FFDA3 => {
                ebx = self.m.r32(ebp.wrapping_add(0xC));
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x4FFE21; continue; }
                pc = 0x4FFDAA;
                continue;
            }
            0x4FFDAA => {
                ecx = self.m.r32(eax.wrapping_add(0xD9C8));
                eax = ecx;
                fl_c = (eax >> (31 - 1)) & 1;
                eax = (eax >> (0x1F & 31));
                fl_a = eax; fl_b = 0;
                edx = ecx.wrapping_add(eax.wrapping_mul(2));
                edx = eax.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(2);
                fl_c = (((edx as i32) >> (2 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (2 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(1);
                eax = self.m.r32(edi.wrapping_add(0x528));
                eax = self.m.r32(eax.wrapping_add(0x22C));
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                fl_a = (((self.m.r8(ebp.wrapping_add(0x10)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x4FFE18; continue; }
                pc = 0x4FFDD9;
                continue;
            }
            0x4FFDD9 => {
                ecx = self.m.r32(esi.wrapping_add(0x60));
                ebx = edx;
                { let p = (eax as u64) * (ecx as u64); eax = p as u32; edx = (p >> 32) as u32; fl_a = (edx != 0) as u32; fl_b = 0; }
                self.m.w32(esp.wrapping_add(0x28), (eax));
                self.m.w32(esp.wrapping_add(0x2C), (edx));
                eax = ebx;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                ecx = 0;
                fl_a = 0; fl_b = 0;
                ebx = 0;
                fl_a = 0; fl_b = 0;
                let addo = self.m.r32(esp.wrapping_add(0x2C));
                eax = eax.wrapping_add(self.m.r32(esp.wrapping_add(0x2C)));
                fl_a = eax; fl_b = addo;
                ecx = ecx.wrapping_add(ebx).wrapping_add((fl_a < fl_b) as u32);
                ebx = self.m.r32(esp.wrapping_add(0x28));
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x30), (ecx));
                ecx = esp.wrapping_add(0x28);
                self.m.w32(esp.wrapping_add(0x28), (ebx));
                self.m.w32(esp.wrapping_add(0x2C), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FFE11);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5758e0(&mut r) { self.gen_bt.push(0x4FFE11); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FFAF0, 0x4FFE11);
                ecx = self.m.r32(ebp.wrapping_add(0xC));
                self.m.w32(ecx, (eax));
                pc = 0x4FFE21;
                continue;
            }
            0x4FFE18 => {
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FFE1F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_575ad0(&mut r) { self.gen_bt.push(0x4FFE1F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FFAF0, 0x4FFE1F);
                self.m.w32(ebx, (eax));
                pc = 0x4FFE21;
                continue;
            }
            0x4FFE21 => {
                ebx = self.m.r32(ebp.wrapping_add(8));
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x4FFE47; continue; }
                pc = 0x4FFE28;
                continue;
            }
            0x4FFE28 => {
                ecx = self.m.r32(edi.wrapping_add(0x528));
                eax = self.m.r32(ecx.wrapping_add(0x230));
                { let p = (eax as i32 as i64) * (self.m.r32(esi.wrapping_add(0x5C)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FFE45);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db650(&mut r) { self.gen_bt.push(0x4FFE45); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FFAF0, 0x4FFE45);
                self.m.w32(ebx, (eax));
                pc = 0x4FFE47;
                continue;
            }
            0x4FFE47 => {
                edx = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(edx.wrapping_add(0x24));
                eax = (eax & !0xFF) | (((self.m.r8(eax.wrapping_add(0xD9C5)) as u32)) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4ffe70 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4ffe70(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FFE70, 0);
        let mut pc = 0x4FFE70u32;
        loop {
            match pc {
            0x4FFE70 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(8));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                ecx = esi.wrapping_sub(1);
                fl_a = ecx; fl_b = 0xFFFE;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a > fl_b { pc = 0x4FFEC7; continue; }
                pc = 0x4FFE84;
                continue;
            }
            0x4FFE84 => {
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x4FFE8E; continue; }
                pc = 0x4FFE88;
                continue;
            }
            0x4FFE88 => {
                fl_a = ebx & ebx; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x4FFE94; continue; }
                pc = 0x4FFE8C;
                continue;
            }
            0x4FFE8C => {
                fl_a = eax & eax; fl_b = 0;
                pc = 0x4FFE8E;
                continue;
            }
            0x4FFE8E => {
                if (fl_a as i32) <= 0 { pc = 0x4FFEC7; continue; }
                pc = 0x4FFE90;
                continue;
            }
            0x4FFE90 => {
                fl_a = ebx & ebx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x4FFEC7; continue; }
                pc = 0x4FFE94;
                continue;
            }
            0x4FFE94 => {
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = 0x10000;
                fl_a = edx; fl_b = esi;
                edx = edx.wrapping_sub(esi);
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                edi = eax;
                ecx = edx;
                eax = ebx;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                let addo = 0x10000;
                esi = esi.wrapping_add(0x10000);
                fl_a = esi; fl_b = addo;
                { let p = (eax as i32 as i64) * (esi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                fl_a = edx; fl_b = ecx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4FFEC7; continue; }
                pc = 0x4FFEB9;
                continue;
            }
            0x4FFEB9 => {
                if (fl_a as i32) > (fl_b as i32) { pc = 0x4FFEBF; continue; }
                pc = 0x4FFEBB;
                continue;
            }
            0x4FFEBB => {
                fl_a = eax; fl_b = edi;
                if fl_a < fl_b { pc = 0x4FFEC7; continue; }
                pc = 0x4FFEBF;
                continue;
            }
            0x4FFEBF => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = (eax & !0xFF) | ((1) & 0xFF);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4FFEC7 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = (eax & !0xFF) | ((0) & 0xFF);
                fl_a = 0; fl_b = 0;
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

    /// WA 0x4ffed0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4ffed0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FFED0, 0);
        let mut pc = 0x4FFED0u32;
        loop {
            match pc {
            0x4FFED0 => {
                fl_a = esp; fl_b = 0xC;
                esp = esp.wrapping_sub(0xC);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                eax = (((self.m.r8(ecx.wrapping_add(0xD9B1)) as u32) as u8 as i8 as i32) as u32);
                edx = eax.wrapping_sub(3);
                fl_a = edx; fl_b = 7;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a >= fl_b { pc = 0x4FFF2B; continue; }
                pc = 0x4FFEEE;
                continue;
            }
            0x4FFEEE => {
                ecx = self.m.r32(esi.wrapping_add(0x20));
                fl_a = ecx; fl_b = 0x12;
                if fl_a == fl_b { pc = 0x4FFF2B; continue; }
                pc = 0x4FFEF6;
                continue;
            }
            0x4FFEF6 => {
                fl_a = ecx; fl_b = 0x1C;
                if fl_a == fl_b { pc = 0x4FFF2B; continue; }
                pc = 0x4FFEFB;
                continue;
            }
            0x4FFEFB => {
                edi = self.m.r32(esp.wrapping_add(0x20));
                ebx = self.m.r32(esp.wrapping_add(0x24));
                eax = self.m.r32(edi);
                edx = self.m.r32(eax.wrapping_add(0x1C));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FFF0E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4FFF0E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FFED0, 0x4FFF0E);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x50005C; continue; }
                pc = 0x4FFF16;
                continue;
            }
            0x4FFF16 => {
                ecx = ebx;
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FFF1F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ff690(&mut r) { self.gen_bt.push(0x4FFF1F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FFED0, 0x4FFF1F);
                eax = (eax & !0xFF) | ((1) & 0xFF);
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
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4FFF2B => {
                ebp = self.m.r32(esp.wrapping_add(0x24));
                edi = self.m.r32(esp.wrapping_add(0x20));
                let addo = 0xFFFFFFF6;
                eax = eax.wrapping_add(0xFFFFFFF6);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0x19;
                ebx = (ebx & !0xFF) | (((fl_a >= fl_b) as u32) & 0xFF);
                fl_a = (((ebx & 0xFF) & (ebx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x4FFF53; continue; }
                pc = 0x4FFF40;
                continue;
            }
            0x4FFF40 => {
                eax = self.m.r32(edi);
                edx = self.m.r32(eax.wrapping_add(0x1C));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FFF4B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4FFF4B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FFED0, 0x4FFF4B);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x50005C; continue; }
                pc = 0x4FFF53;
                continue;
            }
            0x4FFF53 => {
                eax = self.m.r32(esi.wrapping_add(0x6C));
                ecx = self.m.r32(esi.wrapping_add(0x70));
                self.m.w32(esp.wrapping_add(0x14), (eax));
                eax = esi;
                self.m.w32(esp.wrapping_add(0x18), (ecx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FFF68);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ff9f0(&mut r) { self.gen_bt.push(0x4FFF68); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FFED0, 0x4FFF68);
                edx = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(edx.wrapping_add(0x24));
                fl_a = (((self.m.r8(eax.wrapping_add(0xD9B1)) as u32)) & 0xFF); fl_b = ((9) & 0xFF);
                if fl_a != fl_b { pc = 0x4FFF7C; continue; }
                pc = 0x4FFF77;
                continue;
            }
            0x4FFF77 => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x4FFF8F;
                continue;
            }
            0x4FFF7C => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x2C);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x2C);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FFF8F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ffaf0(&mut r) { self.gen_bt.push(0x4FFF8F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FFED0, 0x4FFF8F);
                pc = 0x4FFF8F;
                continue;
            }
            0x4FFF8F => {
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xD9B4)); fl_b = 0;
                if fl_a != fl_b { pc = 0x4FFFCF; continue; }
                pc = 0x4FFF9E;
                continue;
            }
            0x4FFF9E => {
                fl_a = eax; fl_b = 0xFFFFFFFF;
                if fl_a != fl_b { pc = 0x4FFFCF; continue; }
                pc = 0x4FFFA3;
                continue;
            }
            0x4FFFA3 => {
                fl_a = (((ebx & 0xFF) & (ebx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x4FFFBA; continue; }
                pc = 0x4FFFA7;
                continue;
            }
            0x4FFFA7 => {
                edx = self.m.r32(edi);
                eax = self.m.r32(edx.wrapping_add(0x1C));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FFFB2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4FFFB2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FFED0, 0x4FFFB2);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x50005C; continue; }
                pc = 0x4FFFBA;
                continue;
            }
            0x4FFFBA => {
                ecx = ebp;
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FFFC3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ff690(&mut r) { self.gen_bt.push(0x4FFFC3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FFED0, 0x4FFFC3);
                eax = (eax & !0xFF) | ((1) & 0xFF);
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
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4FFFCF => {
                fl_a = ebp; fl_b = 4;
                if fl_a == fl_b { pc = 0x500006; continue; }
                pc = 0x4FFFD4;
                continue;
            }
            0x4FFFD4 => {
                fl_a = ebp; fl_b = 2;
                if fl_a != fl_b { pc = 0x4FFFE2; continue; }
                pc = 0x4FFFD9;
                continue;
            }
            0x4FFFD9 => {
                fl_a = (((self.m.r8(ecx.wrapping_add(0xD9B1)) as u32)) & 0xFF); fl_b = ((0x23) & 0xFF);
                if (fl_a as u8 as i8) >= (fl_b as u8 as i8) { pc = 0x500006; continue; }
                pc = 0x4FFFE2;
                continue;
            }
            0x4FFFE2 => {
                eax = self.m.r32(esp.wrapping_add(0x24));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x500028; continue; }
                pc = 0x4FFFEA;
                continue;
            }
            0x4FFFEA => {
                ecx = self.m.r32(esi.wrapping_add(0x70));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x94));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FFFF9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ffe70(&mut r) { self.gen_bt.push(0x4FFFF9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FFED0, 0x4FFFF9);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x500028; continue; }
                pc = 0x4FFFFD;
                continue;
            }
            0x4FFFFD => {
                self.m.w32(esi.wrapping_add(0x70), (0));
                pc = 0x500028;
                continue;
            }
            0x500006 => {
                eax = self.m.r32(esp.wrapping_add(0x20));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x500028; continue; }
                pc = 0x50000E;
                continue;
            }
            0x50000E => {
                ecx = self.m.r32(esi.wrapping_add(0x6C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x90));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50001D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ffe70(&mut r) { self.gen_bt.push(0x50001D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FFED0, 0x50001D);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x500028; continue; }
                pc = 0x500021;
                continue;
            }
            0x500021 => {
                self.m.w32(esi.wrapping_add(0x6C), (0));
                pc = 0x500028;
                continue;
            }
            0x500028 => {
                fl_a = (((ebx & 0xFF) & (ebx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x50003B; continue; }
                pc = 0x50002C;
                continue;
            }
            0x50002C => {
                edx = self.m.r32(edi);
                eax = self.m.r32(edx.wrapping_add(0x1C));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x500037);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x500037); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FFED0, 0x500037);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x500044; continue; }
                pc = 0x50003B;
                continue;
            }
            0x50003B => {
                ecx = ebp;
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x500044);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ff690(&mut r) { self.gen_bt.push(0x500044); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FFED0, 0x500044);
                pc = 0x500044;
                continue;
            }
            0x500044 => {
                fl_a = (((ebx & 0xFF) & (ebx & 0xFF)) & 0xFF); fl_b = 0;
                ecx = self.m.r32(esp.wrapping_add(0x14));
                eax = self.m.r32(esp.wrapping_add(0x18));
                self.m.w32(esi.wrapping_add(0x6C), (ecx));
                self.m.w32(esi.wrapping_add(0x70), (eax));
                if fl_a != 0 { pc = 0x50005C; continue; }
                pc = 0x500056;
                continue;
            }
            0x500056 => {
                fl_a = self.m.r32(esi.wrapping_add(0x20)); fl_b = 0x12;
                if fl_a == fl_b { pc = 0x50005E; continue; }
                pc = 0x50005C;
                continue;
            }
            0x50005C => {
                eax = (eax & !0xFF) | ((1) & 0xFF);
                pc = 0x50005E;
                continue;
            }
            0x50005E => {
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
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

}
