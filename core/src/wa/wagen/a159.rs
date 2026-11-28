//! Part of wagen.rs (generated: do not edit).

use crate::wa::call::Regs;
use crate::wa::{Gap, Wa};

impl Wa {
    /// WA 0x5640b0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5640b0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5640B0, 0);
        let mut pc = 0x5640B0u32;
        loop {
            match pc {
            0x5640B0 => {
                edx = self.m.r32(ecx.wrapping_add(0x43C));
                eax = 0;
                fl_a = 0; fl_b = 0;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(ecx.wrapping_add(0x444));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ecx.wrapping_add(0x14), (eax));
                self.m.w32(ecx.wrapping_add(0xC), (eax));
                self.m.w32(ecx.wrapping_add(0x10), (eax));
                self.m.w32(ecx.wrapping_add(0x20), (eax));
                self.m.w32(ecx.wrapping_add(0x24), (eax));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ecx.wrapping_add(0x440));
                self.m.w32(ecx.wrapping_add(0x18), (1));
                ecx = self.m.r32(ecx);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5640E5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f66e0(&mut r) { self.gen_bt.push(0x5640E5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5640B0, 0x5640E5);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5640f0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5640f0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5640F0, 0);
        let mut pc = 0x5640F0u32;
        loop {
            match pc {
            0x5640F0 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                eax = self.m.r32(esi);
                ebp = self.m.r32(eax.wrapping_add(0x14));
                ecx = self.m.r32(esi.wrapping_add(0x24));
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx; fl_b = self.m.r32(esi.wrapping_add(0x1C));
                if fl_a == fl_b { pc = 0x5641D9; continue; }
                pc = 0x564108;
                continue;
            }
            0x564108 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(0x20)); fl_b = eax;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x564126; continue; }
                pc = 0x564110;
                continue;
            }
            0x564110 => {
                edx = (edx & !0xFF) | (((self.m.r8(esi.wrapping_add(edi.wrapping_mul(1)).wrapping_add(0x28)) as u32)) & 0xFF);
                self.m.w8(esi.wrapping_add(edi.wrapping_mul(1)).wrapping_add(0x228), ((edx & 0xFF)) as u8);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(0x20));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x564110; continue; }
                pc = 0x564126;
                continue;
            }
            0x564126 => {
                ecx = (ecx & !0xFF) | (((self.m.r8(esp.wrapping_add(0x14)) as u32)) & 0xFF);
                self.m.w8(edi.wrapping_add(esi.wrapping_mul(1)).wrapping_add(0x228), ((ecx & 0xFF)) as u8);
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = self.m.r32(esi.wrapping_add(0x428)); fl_b = 0;
                if fl_a == fl_b { pc = 0x564140; continue; }
                pc = 0x56413D;
                continue;
            }
            0x56413D => {
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                pc = 0x564140;
                continue;
            }
            0x564140 => {
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(0x24));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x564166; continue; }
                pc = 0x564145;
                continue;
            }
            0x564145 => {
                pc = 0x564150;
                continue;
            }
            0x564150 => {
                edx = (edx & !0xFF) | (((self.m.r8(esi.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x28)) as u32)) & 0xFF);
                self.m.w8(esi.wrapping_add(edi.wrapping_mul(1)).wrapping_add(0x228), ((edx & 0xFF)) as u8);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(0x24));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x564150; continue; }
                pc = 0x564166;
                continue;
            }
            0x564166 => {
                self.m.w8(edi.wrapping_add(esi.wrapping_mul(1)).wrapping_add(0x228), (0) as u8);
                fl_a = self.m.r32(esi.wrapping_add(0x42C)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5641AC; continue; }
                pc = 0x564177;
                continue;
            }
            0x564177 => {
                ecx = self.m.r32(esi.wrapping_add(4));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x28));
                edx = esp.wrapping_add(0xC);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x18);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esi.wrapping_add(0x228);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esi.wrapping_add(8));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x564196);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x564196); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5640F0, 0x564196);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5641A3; continue; }
                pc = 0x56419A;
                continue;
            }
            0x56419A => {
                let addo = 0xFFFFFFFE;
                ebp = ebp.wrapping_add(0xFFFFFFFE);
                fl_a = ebp; fl_b = addo;
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = ebp;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5641AC; continue; }
                pc = 0x5641A3;
                continue;
            }
            0x5641A3 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5641AC => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi.wrapping_add(0x228);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esi.wrapping_add(0x28);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5641BD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x5641BD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5640F0, 0x5641BD);
                let addo = 1;
                { let v = (self.m.r32(esi.wrapping_add(0x20)).wrapping_add(1)); self.m.w32(esi.wrapping_add(0x20), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x20)); fl_b = addo;
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esi.wrapping_add(0x24), (edi));
                self.m.w32(esi.wrapping_add(0x18), (1));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5641D3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5641e0(&mut r) { self.gen_bt.push(0x5641D3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5640F0, 0x5641D3);
                eax = 1;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5641D9;
                continue;
            }
            0x5641D9 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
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

    /// WA 0x5641e0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5641e0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5641E0, 0);
        let mut pc = 0x5641E0u32;
        loop {
            match pc {
            0x5641E0 => {
                eax = self.m.r32(esi);
                eax = self.m.r32(eax.wrapping_add(0x14));
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = esi.wrapping_add(0x228);
                ebp = eax.wrapping_sub(2);
                pc = 0x5641F3;
                continue;
            }
            0x5641F3 => {
                eax = self.m.r32(esi.wrapping_add(0x14));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(0x20));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x564212; continue; }
                pc = 0x5641FD;
                continue;
            }
            0x5641FD => {
                pc = 0x564200;
                continue;
            }
            0x564200 => {
                edx = (edx & !0xFF) | (((self.m.r8(esi.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x28)) as u32)) & 0xFF);
                self.m.w8(edi.wrapping_add(ecx.wrapping_mul(1)), ((edx & 0xFF)) as u8);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(0x20));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x564200; continue; }
                pc = 0x564212;
                continue;
            }
            0x564212 => {
                edx = esp.wrapping_add(0xC);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w8(edi.wrapping_add(ecx.wrapping_mul(1)), (0) as u8);
                ecx = self.m.r32(esi.wrapping_add(4));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x28));
                edx = esp.wrapping_add(0xC);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esi.wrapping_add(8));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56422F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56422F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5641E0, 0x56422F);
                fl_a = self.m.r32(esp.wrapping_add(8)); fl_b = ebp;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x56423B; continue; }
                pc = 0x564235;
                continue;
            }
            0x564235 => {
                let addo = 1;
                { let v = (self.m.r32(esi.wrapping_add(0x14)).wrapping_add(1)); self.m.w32(esi.wrapping_add(0x14), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x14)); fl_b = addo;
                pc = 0x5641F3;
                continue;
            }
            0x56423B => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

    /// WA 0x564250 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_564250(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x564250, 0);
        let mut pc = 0x564250u32;
        loop {
            match pc {
            0x564250 => {
                ecx = self.m.r32(eax.wrapping_add(0x20));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x56425A; continue; }
                pc = 0x564257;
                continue;
            }
            0x564257 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x56425A => {
                let addo = 0xFFFFFFFF;
                ecx = ecx.wrapping_add(0xFFFFFFFF);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = self.m.r32(eax.wrapping_add(0x24));
                self.m.w32(eax.wrapping_add(0x20), (ecx));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x564275; continue; }
                pc = 0x564265;
                continue;
            }
            0x564265 => {
                edx = (edx & !0xFF) | (((self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x29)) as u32)) & 0xFF);
                self.m.w8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x28), ((edx & 0xFF)) as u8);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = self.m.r32(eax.wrapping_add(0x24));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x564265; continue; }
                pc = 0x564275;
                continue;
            }
            0x564275 => {
                ecx = self.m.r32(eax.wrapping_add(0x20));
                let addo = 0xFFFFFFFF;
                { let v = (self.m.r32(eax.wrapping_add(0x24)).wrapping_add(0xFFFFFFFF)); self.m.w32(eax.wrapping_add(0x24), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x24)); fl_b = addo;
                fl_a = ecx; fl_b = self.m.r32(eax.wrapping_add(0x14));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x564284; continue; }
                pc = 0x564281;
                continue;
            }
            0x564281 => {
                self.m.w32(eax.wrapping_add(0x14), (ecx));
                pc = 0x564284;
                continue;
            }
            0x564284 => {
                self.m.w32(eax.wrapping_add(0x18), (1));
                eax = 1;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5642a0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5642a0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5642A0, 0);
        let mut pc = 0x5642A0u32;
        loop {
            match pc {
            0x5642A0 => {
                eax = self.m.r32(ecx.wrapping_add(0x20));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = eax; fl_b = edx;
                if fl_a != fl_b { pc = 0x5642AD; continue; }
                pc = 0x5642AA;
                continue;
            }
            0x5642AA => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5642AD => {
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5642C0; continue; }
                pc = 0x5642AF;
                continue;
            }
            0x5642AF => {
                pc = 0x5642B0;
                continue;
            }
            0x5642B0 => {
                edx = (edx & !0xFF) | (((self.m.r8(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x29)) as u32)) & 0xFF);
                self.m.w8(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x28), ((edx & 0xFF)) as u8);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = self.m.r32(ecx.wrapping_add(0x24));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5642B0; continue; }
                pc = 0x5642C0;
                continue;
            }
            0x5642C0 => {
                let addo = 0xFFFFFFFF;
                { let v = (self.m.r32(ecx.wrapping_add(0x24)).wrapping_add(0xFFFFFFFF)); self.m.w32(ecx.wrapping_add(0x24), v); }
                fl_a = self.m.r32(ecx.wrapping_add(0x24)); fl_b = addo;
                self.m.w32(ecx.wrapping_add(0x18), (1));
                eax = 1;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5642e0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5642e0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5642E0, 0);
        let mut pc = 0x5642E0u32;
        loop {
            match pc {
            0x5642E0 => {
                fl_a = self.m.r32(eax.wrapping_add(0x20)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5642E9; continue; }
                pc = 0x5642E6;
                continue;
            }
            0x5642E6 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5642E9 => {
                edx = edx | 0xFFFFFFFF;
                fl_a = edx; fl_b = 0;
                pc = 0x5642F0;
                continue;
            }
            0x5642F0 => {
                let addo = edx;
                { let v = (self.m.r32(eax.wrapping_add(0x20)).wrapping_add(edx)); self.m.w32(eax.wrapping_add(0x20), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x20)); fl_b = addo;
                ecx = self.m.r32(eax.wrapping_add(0x20));
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x564301; continue; }
                pc = 0x5642FA;
                continue;
            }
            0x5642FA => {
                fl_a = (((self.m.r8(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x27)) as u32)) & 0xFF); fl_b = ((0x20) & 0xFF);
                if fl_a != fl_b { pc = 0x5642F0; continue; }
                pc = 0x564301;
                continue;
            }
            0x564301 => {
                fl_a = ecx; fl_b = self.m.r32(eax.wrapping_add(0x14));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x564309; continue; }
                pc = 0x564306;
                continue;
            }
            0x564306 => {
                self.m.w32(eax.wrapping_add(0x14), (ecx));
                pc = 0x564309;
                continue;
            }
            0x564309 => {
                self.m.w32(eax.wrapping_add(0x18), (1));
                eax = 1;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x564320 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_564320(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x564320, 0);
        let mut pc = 0x564320u32;
        loop {
            match pc {
            0x564320 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                ecx = self.m.r32(esi.wrapping_add(0x24));
                fl_a = self.m.r32(esi.wrapping_add(0x20)); fl_b = ecx;
                if fl_a != fl_b { pc = 0x56432F; continue; }
                pc = 0x56432B;
                continue;
            }
            0x56432B => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x56432F => {
                edx = (edx & !0xFF) | ((0x20) & 0xFF);
                pc = 0x564331;
                continue;
            }
            0x564331 => {
                let addo = 1;
                { let v = (self.m.r32(esi.wrapping_add(0x20)).wrapping_add(1)); self.m.w32(esi.wrapping_add(0x20), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x20)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0x20));
                fl_a = eax; fl_b = ecx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x564342; continue; }
                pc = 0x56433C;
                continue;
            }
            0x56433C => {
                fl_a = (((self.m.r8(eax.wrapping_add(esi.wrapping_mul(1)).wrapping_add(0x27)) as u32)) & 0xFF); fl_b = (((edx & 0xFF)) & 0xFF);
                if fl_a != fl_b { pc = 0x564331; continue; }
                pc = 0x564342;
                continue;
            }
            0x564342 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x564347);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5641e0(&mut r) { self.gen_bt.push(0x564347); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x564320, 0x564347);
                self.m.w32(esi.wrapping_add(0x18), (1));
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

    /// WA 0x564360 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_564360(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x564360, 0);
        let mut pc = 0x564360u32;
        loop {
            match pc {
            0x564360 => {
                ecx = self.m.r32(eax.wrapping_add(0x20));
                fl_a = ecx; fl_b = self.m.r32(eax.wrapping_add(0x24));
                if fl_a != fl_b { pc = 0x56436B; continue; }
                pc = 0x564368;
                continue;
            }
            0x564368 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x56436B => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x564370;
                continue;
            }
            0x564370 => {
                ecx = self.m.r32(eax.wrapping_add(0x20));
                fl_a = ecx; fl_b = self.m.r32(eax.wrapping_add(0x24));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x564398; continue; }
                pc = 0x564378;
                continue;
            }
            0x564378 => {
                fl_a = (((self.m.r8(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x28)) as u32)) & 0xFF); fl_b = ((0x20) & 0xFF);
                edx = (edx & !0xFF) | (((fl_a == fl_b) as u32) & 0xFF);
                pc = 0x564380;
                continue;
            }
            0x564380 => {
                ebx = (ebx & !0xFF) | (((self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x29)) as u32)) & 0xFF);
                self.m.w8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x28), ((ebx & 0xFF)) as u8);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = self.m.r32(eax.wrapping_add(0x24));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x564380; continue; }
                pc = 0x564390;
                continue;
            }
            0x564390 => {
                let addo = 0xFFFFFFFF;
                { let v = (self.m.r32(eax.wrapping_add(0x24)).wrapping_add(0xFFFFFFFF)); self.m.w32(eax.wrapping_add(0x24), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x24)); fl_b = addo;
                fl_a = (((edx & 0xFF) & (edx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x564370; continue; }
                pc = 0x564398;
                continue;
            }
            0x564398 => {
                self.m.w32(eax.wrapping_add(0x18), (1));
                eax = 1;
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

    /// WA 0x5643b0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5643b0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5643B0, 0);
        let mut pc = 0x5643B0u32;
        loop {
            match pc {
            0x5643B0 => {
                fl_a = self.m.r32(eax.wrapping_add(0x20)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5643B9; continue; }
                pc = 0x5643B6;
                continue;
            }
            0x5643B6 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5643B9 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5643C0;
                continue;
            }
            0x5643C0 => {
                ecx = self.m.r32(eax.wrapping_add(0x20));
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x5643F8; continue; }
                pc = 0x5643C7;
                continue;
            }
            0x5643C7 => {
                let addo = 0xFFFFFFFF;
                ecx = ecx.wrapping_add(0xFFFFFFFF);
                fl_a = ecx; fl_b = addo;
                self.m.w32(eax.wrapping_add(0x20), (ecx));
                fl_a = (((self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x28)) as u32)) & 0xFF); fl_b = ((0x20) & 0xFF);
                edx = (edx & !0xFF) | (((fl_a == fl_b) as u32) & 0xFF);
                fl_a = ecx; fl_b = self.m.r32(eax.wrapping_add(0x24));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5643F0; continue; }
                pc = 0x5643DA;
                continue;
            }
            0x5643DA => {
                pc = 0x5643E0;
                continue;
            }
            0x5643E0 => {
                ebx = (ebx & !0xFF) | (((self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x29)) as u32)) & 0xFF);
                self.m.w8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x28), ((ebx & 0xFF)) as u8);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = self.m.r32(eax.wrapping_add(0x24));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5643E0; continue; }
                pc = 0x5643F0;
                continue;
            }
            0x5643F0 => {
                let addo = 0xFFFFFFFF;
                { let v = (self.m.r32(eax.wrapping_add(0x24)).wrapping_add(0xFFFFFFFF)); self.m.w32(eax.wrapping_add(0x24), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x24)); fl_b = addo;
                fl_a = (((edx & 0xFF) & (edx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5643C0; continue; }
                pc = 0x5643F8;
                continue;
            }
            0x5643F8 => {
                ecx = self.m.r32(eax.wrapping_add(0x20));
                fl_a = ecx; fl_b = self.m.r32(eax.wrapping_add(0x14));
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x564404; continue; }
                pc = 0x564401;
                continue;
            }
            0x564401 => {
                self.m.w32(eax.wrapping_add(0x14), (ecx));
                pc = 0x564404;
                continue;
            }
            0x564404 => {
                self.m.w32(eax.wrapping_add(0x18), (1));
                eax = 1;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x564420 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_564420(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x564420, 0);
        let mut pc = 0x564420u32;
        loop {
            match pc {
            0x564420 => {
                eax = self.m.r32(esi.wrapping_add(0x43C));
                ecx = self.m.r32(esi.wrapping_add(0x444));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = 0;
                fl_a = 0; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x440));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esi);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x14), (ebx));
                self.m.w32(esi.wrapping_add(0xC), (ebx));
                self.m.w32(esi.wrapping_add(0x10), (ebx));
                self.m.w32(esi.wrapping_add(0x20), (ebx));
                self.m.w32(esi.wrapping_add(0x24), (ebx));
                self.m.w32(esi.wrapping_add(0x18), (1));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x564456);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f66e0(&mut r) { self.gen_bt.push(0x564456); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x564420, 0x564456);
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(0x1C)); fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x56447A; continue; }
                pc = 0x56445D;
                continue;
            }
            0x56445D => {
                pc = 0x564460;
                continue;
            }
            0x564460 => {
                ecx = (ecx & !0xFF) | (((self.m.r8(eax.wrapping_add(edi.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x56447A; continue; }
                pc = 0x564467;
                continue;
            }
            0x564467 => {
                edx = self.m.r32(esi.wrapping_add(0x24));
                self.m.w8(esi.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x28), ((ecx & 0xFF)) as u8);
                let addo = 1;
                { let v = (self.m.r32(esi.wrapping_add(0x24)).wrapping_add(1)); self.m.w32(esi.wrapping_add(0x24), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x24)); fl_b = addo;
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(0x1C));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x564460; continue; }
                pc = 0x56447A;
                continue;
            }
            0x56447A => {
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

    /// WA 0x564480 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_564480(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x564480, 0);
        let mut pc = 0x564480u32;
        loop {
            match pc {
            0x564480 => {
                fl_a = self.m.r32(esi.wrapping_add(0x18)); fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x10));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                if fl_a != fl_b { pc = 0x5644C1; continue; }
                pc = 0x56448F;
                continue;
            }
            0x56448F => {
                eax = self.m.r32(esp.wrapping_add(0x10));
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(0x430));
                if fl_a != fl_b { pc = 0x5644C1; continue; }
                pc = 0x56449B;
                continue;
            }
            0x56449B => {
                fl_a = self.m.r32(esp.wrapping_add(0x20)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5644C1; continue; }
                pc = 0x5644A2;
                continue;
            }
            0x5644A2 => {
                ebx = self.m.r32(esp.wrapping_add(0x18));
                fl_a = ebx; fl_b = self.m.r32(esi.wrapping_add(0x438));
                if fl_a != fl_b { pc = 0x5644C5; continue; }
                pc = 0x5644AE;
                continue;
            }
            0x5644AE => {
                ecx = self.m.r32(esi.wrapping_add(0xC));
                self.m.w32(edi, (ecx));
                edx = self.m.r32(esi.wrapping_add(0x10));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ebp, (edx));
                eax = self.m.r32(esi);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x18);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5644C1 => {
                ebx = self.m.r32(esp.wrapping_add(0x18));
                pc = 0x5644C5;
                continue;
            }
            0x5644C5 => {
                eax = self.m.r32(esi.wrapping_add(0x43C));
                ecx = self.m.r32(esi.wrapping_add(0x444));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x440));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esi);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5644E4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f66e0(&mut r) { self.gen_bt.push(0x5644E4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x564480, 0x5644E4);
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x564543; continue; }
                pc = 0x5644E8;
                continue;
            }
            0x5644E8 => {
                ecx = self.m.r32(esi.wrapping_add(4));
                edx = self.m.r32(ecx);
                eax = self.m.r32(esp.wrapping_add(0x1C));
                edx = self.m.r32(edx.wrapping_add(0x28));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5644FA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5644FA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x564480, 0x5644FA);
                eax = self.m.r32(esi.wrapping_add(0x440));
                fl_a = eax; fl_b = self.m.r32(edi);
                eax = eax.wrapping_sub(self.m.r32(edi));
                ecx = self.m.r32(esi.wrapping_add(4));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x1C));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = eax;
                eax = self.m.r32(esp.wrapping_add(0x1C));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = (((ebx as i32) >> (1 - 1)) as u32) & 1;
                ebx = (((ebx as i32) >> (1 & 31)) as u32);
                fl_a = ebx; fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x34));
                eax = eax | 0x10000;
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56452A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56452A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x564480, 0x56452A);
                let addo = ebx;
                { let v = (self.m.r32(edi).wrapping_add(ebx)); self.m.w32(edi, v); }
                fl_a = self.m.r32(edi); fl_b = addo;
                edi = self.m.r32(edi);
                self.m.w32(esi.wrapping_add(0xC), (edi));
                eax = self.m.r32(ebp);
                self.m.w32(esi.wrapping_add(0x430), (0));
                pc = 0x56462D;
                continue;
            }
            0x564543 => {
                eax = self.m.r32(esi.wrapping_add(0x14));
                ecx = self.m.r32(esi.wrapping_add(0x20));
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = eax.wrapping_add(esi.wrapping_mul(1)).wrapping_add(0x28);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = esi.wrapping_add(0x228);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56455D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x56455D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x564480, 0x56455D);
                eax = self.m.r32(esi.wrapping_add(0x20));
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(0x14));
                eax = eax.wrapping_sub(self.m.r32(esi.wrapping_add(0x14)));
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w8(eax.wrapping_add(esi.wrapping_mul(1)).wrapping_add(0x228), (0) as u8);
                eax = self.m.r32(esi);
                ecx = self.m.r32(esi.wrapping_add(4));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x1C));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(8));
                eax = eax | 0x10000;
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56458B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56458B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x564480, 0x56458B);
                eax = self.m.r32(edi);
                ecx = self.m.r32(esi.wrapping_add(0x24));
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                eax = self.m.r32(esi.wrapping_add(0x20));
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = eax.wrapping_add(esi.wrapping_mul(1)).wrapping_add(0x28);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5645A5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x5645A5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x564480, 0x5645A5);
                eax = self.m.r32(esi.wrapping_add(0x24));
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(0x20));
                eax = eax.wrapping_sub(self.m.r32(esi.wrapping_add(0x20)));
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x28));
                self.m.w8(eax.wrapping_add(esi.wrapping_mul(1)).wrapping_add(0x228), (0) as u8);
                eax = self.m.r32(esi);
                ecx = self.m.r32(esi.wrapping_add(4));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x1C));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(8));
                eax = eax | 0x10000;
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5645D6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5645D6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x564480, 0x5645D6);
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = 0;
                if fl_a == fl_b { pc = 0x564616; continue; }
                pc = 0x5645DD;
                continue;
            }
            0x5645DD => {
                eax = self.m.r32(esi.wrapping_add(0x434));
                ecx = self.m.r32(esi);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = 1;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5645F8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f68a0(&mut r) { self.gen_bt.push(0x5645F8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x564480, 0x5645F8);
                edx = self.m.r32(esi.wrapping_add(0x434));
                eax = self.m.r32(ebp);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esi);
                ecx = ebx.wrapping_add(1);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                edx = 1;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x564616);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f68a0(&mut r) { self.gen_bt.push(0x564616); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x564480, 0x564616);
                pc = 0x564616;
                continue;
            }
            0x564616 => {
                ecx = self.m.r32(esp.wrapping_add(0x10));
                let addo = 2;
                ebx = ebx.wrapping_add(2);
                fl_a = ebx; fl_b = addo;
                let addo = ebx;
                { let v = (self.m.r32(edi).wrapping_add(ebx)); self.m.w32(edi, v); }
                fl_a = self.m.r32(edi); fl_b = addo;
                edi = self.m.r32(edi);
                self.m.w32(esi.wrapping_add(0xC), (edi));
                eax = self.m.r32(ebp);
                self.m.w32(esi.wrapping_add(0x430), (ecx));
                pc = 0x56462D;
                continue;
            }
            0x56462D => {
                edx = self.m.r32(esp.wrapping_add(0x18));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(esi.wrapping_add(0x10), (eax));
                eax = self.m.r32(esi);
                self.m.w32(esi.wrapping_add(0x18), (0));
                self.m.w32(esi.wrapping_add(0x438), (edx));
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x18);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x564650 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_564650(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x564650, 0);
        let mut pc = 0x564650u32;
        loop {
            match pc {
            0x564650 => {
                eax = 0x2000;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56465A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9540(&mut r) { self.gen_bt.push(0x56465A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x564650, 0x56465A);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x2000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(8);
                { let v = 0xFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x564671);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x564671); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x564650, 0x564671);
                eax = self.m.r32(esp.wrapping_add(0x2014));
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = eax; fl_b = 0x2000;
                eax = eax.wrapping_sub(0x2000);
                fl_a = self.m.r32(esi.wrapping_add(0xBC)); fl_b = 0;
                if fl_a != fl_b { pc = 0x564696; continue; }
                pc = 0x564689;
                continue;
            }
            0x564689 => {
                ecx = esp.wrapping_add(0x8004);
                self.m.w32(esi.wrapping_add(0xBC), (ecx));
                pc = 0x564696;
                continue;
            }
            0x564696 => {
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) > 0 { pc = 0x5646BC; continue; }
                pc = 0x56469A;
                continue;
            }
            0x56469A => {
                edx = esp.wrapping_add(4);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0xC0), (edx));
                self.m.w32(esp.wrapping_add(8), (0xAC1DCAFE));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5646B2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5646d0(&mut r) { self.gen_bt.push(0x5646B2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x564650, 0x5646B2);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x2000;
                esp = esp.wrapping_add(0x2000);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5646BC => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5646C4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_564650(&mut r) { self.gen_bt.push(0x5646C4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x564650, 0x5646C4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x2000;
                esp = esp.wrapping_add(0x2000);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5646d0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5646d0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5646D0, 0);
        let mut pc = 0x5646D0u32;
        loop {
            match pc {
            0x5646D0 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                eax = self.m.r32(ebp.wrapping_add(8));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x38;
                eax = eax.wrapping_add(0x38);
                fl_a = eax; fl_b = addo;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5646E2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_6062cc(&mut r) { self.gen_bt.push(0x5646E2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5646D0, 0x5646E2);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x564722; continue; }
                pc = 0x5646E9;
                continue;
            }
            0x5646E9 => {
                esi = self.m.r32(ebp.wrapping_add(8));
                edx = self.m.r32(esi);
                eax = self.m.r32(edx.wrapping_add(0x1C));
                ecx = esi;
                self.m.w32(esi.wrapping_add(0x34), (1));
                self.m.w32(esi.wrapping_add(0xB8), (1));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x564706);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x564706); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5646D0, 0x564706);
                self.m.w32(esi.wrapping_add(0xB8), (0));
                self.m.w32(esi.wrapping_add(0x34), (2));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x38;
                esi = esi.wrapping_add(0x38);
                fl_a = esi; fl_b = addo;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x564722);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d687c(&mut r) { self.gen_bt.push(0x564722); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5646D0, 0x564722);
                pc = 0x564722;
                continue;
            }
            0x564722 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

    /// WA 0x564730 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_564730(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x564730, 0);
        let mut pc = 0x564730u32;
        loop {
            match pc {
            0x564730 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                eax = self.m.r32(ebp.wrapping_add(8));
                let addo = 0x78;
                eax = eax.wrapping_add(0x78);
                fl_a = eax; fl_b = addo;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x564741);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_6062cc(&mut r) { self.gen_bt.push(0x564741); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x564730, 0x564741);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x564756; continue; }
                pc = 0x564748;
                continue;
            }
            0x564748 => {
                ecx = self.m.r32(ebp.wrapping_add(8));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x38;
                ecx = ecx.wrapping_add(0x38);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x564756);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d687c(&mut r) { self.gen_bt.push(0x564756); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x564730, 0x564756);
                pc = 0x564756;
                continue;
            }
            0x564756 => {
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

    /// WA 0x564760 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_564760(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x564760, 0);
        let mut pc = 0x564760u32;
        loop {
            match pc {
            0x564760 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                ecx = self.m.r32(ebp.wrapping_add(8));
                eax = self.m.r32(ecx.wrapping_add(0x34));
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_sub(0);
                if fl_a == fl_b { pc = 0x5647CB; continue; }
                pc = 0x56476E;
                continue;
            }
            0x56476E => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                if fl_a == fl_b { pc = 0x56478E; continue; }
                pc = 0x564773;
                continue;
            }
            0x564773 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                if fl_a == fl_b { pc = 0x564788; continue; }
                pc = 0x564778;
                continue;
            }
            0x564778 => {
                self.m.w32(ecx.wrapping_add(0x34), (2));
                eax = 1;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x564788 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x56478E => {
                let addo = 0x38;
                ecx = ecx.wrapping_add(0x38);
                fl_a = ecx; fl_b = addo;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x564799);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_6062cc(&mut r) { self.gen_bt.push(0x564799); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x564760, 0x564799);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                eax = self.m.r32(ebp.wrapping_add(8));
                if fl_a != 0 { pc = 0x5647B8; continue; }
                pc = 0x5647A3;
                continue;
            }
            0x5647A3 => {
                self.m.w32(eax.wrapping_add(0xB8), (1));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x78;
                eax = eax.wrapping_add(0x78);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5647B8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d687c(&mut r) { self.gen_bt.push(0x5647B8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x564760, 0x5647B8);
                pc = 0x5647B8;
                continue;
            }
            0x5647B8 => {
                self.m.w32(eax.wrapping_add(0xB8), (0));
                eax = 1;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5647CB => {
                edx = self.m.r32(ecx.wrapping_add(0xC4));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ecx.wrapping_add(0xC0), (0));
                self.m.w32(ecx.wrapping_add(0xBC), (0));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5647EB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_564650(&mut r) { self.gen_bt.push(0x5647EB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x564760, 0x5647EB);
                eax = 1;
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

    /// WA 0x564800 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_564800(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x564800, 0);
        let mut pc = 0x564800u32;
        loop {
            match pc {
            0x564800 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                fl_a = esp; fl_b = 0x408;
                esp = esp.wrapping_sub(0x408);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = 0;
                fl_a = 0; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x564812;
                continue;
            }
            0x564812 => {
                eax = self.m.r32(esi.wrapping_add(0x14));
                fl_a = eax; fl_b = edx;
                if fl_a == fl_b { pc = 0x5648A0; continue; }
                pc = 0x56481D;
                continue;
            }
            0x56481D => {
                ecx = self.m.r32(eax);
                edi = eax.wrapping_add(8);
                fl_a = edi; fl_b = edx;
                if fl_a == fl_b { pc = 0x5648A0; continue; }
                pc = 0x564826;
                continue;
            }
            0x564826 => {
                fl_a = ecx; fl_b = 0x40C;
                if fl_a > fl_b { pc = 0x5648A0; continue; }
                pc = 0x56482E;
                continue;
            }
            0x56482E => {
                fl_a = ecx; fl_b = 4;
                ecx = ecx.wrapping_sub(4);
                if fl_a == fl_b { pc = 0x564847; continue; }
                pc = 0x564833;
                continue;
            }
            0x564833 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edi.wrapping_add(4);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x10);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x564842);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x564842); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x564800, 0x564842);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                edx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x564847;
                continue;
            }
            0x564847 => {
                eax = self.m.r32(ebp.wrapping_add(0xC));
                fl_a = eax; fl_b = ebx;
                eax = eax.wrapping_sub(ebx);
                edi = self.m.r32(edi);
                if fl_a != fl_b { pc = 0x564855; continue; }
                pc = 0x564850;
                continue;
            }
            0x564850 => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x564870;
                continue;
            }
            0x564855 => {
                edx = self.m.r32(ebp.wrapping_add(0x14));
                ecx = self.m.r32(ebp.wrapping_add(0x10));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(ebp.wrapping_add(8));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx.wrapping_add(edx.wrapping_mul(1));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x18);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56486E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5648b0(&mut r) { self.gen_bt.push(0x56486E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x564800, 0x56486E);
                edx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x564870;
                continue;
            }
            0x564870 => {
                let addo = eax;
                ebx = ebx.wrapping_add(eax);
                fl_a = ebx; fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0x14));
                fl_a = eax; fl_b = edx;
                if fl_a == fl_b { pc = 0x564812; continue; }
                pc = 0x564879;
                continue;
            }
            0x564879 => {
                eax = self.m.r32(eax.wrapping_add(4));
                fl_a = eax; fl_b = edx;
                self.m.w32(esi.wrapping_add(0x14), (eax));
                if fl_a != fl_b { pc = 0x564892; continue; }
                pc = 0x564883;
                continue;
            }
            0x564883 => {
                let addo = 0xFFFFFFFF;
                { let v = (self.m.r32(esi.wrapping_add(0x18)).wrapping_add(0xFFFFFFFF)); self.m.w32(esi.wrapping_add(0x18), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x18)); fl_b = addo;
                self.m.w32(esi.wrapping_add(0x10), (edx));
                self.m.w32(esi.wrapping_add(0xC), (edx));
                self.m.w32(esi.wrapping_add(8), (edx));
                pc = 0x564812;
                continue;
            }
            0x564892 => {
                fl_a = eax; fl_b = self.m.r32(esi);
                eax = eax.wrapping_sub(self.m.r32(esi));
                let addo = 0xFFFFFFFF;
                { let v = (self.m.r32(esi.wrapping_add(0x18)).wrapping_add(0xFFFFFFFF)); self.m.w32(esi.wrapping_add(0x18), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x18)); fl_b = addo;
                self.m.w32(esi.wrapping_add(0xC), (eax));
                pc = 0x564812;
                continue;
            }
            0x5648A0 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = ebx;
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

    /// WA 0x5648b0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5648b0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5648B0, 0);
        let mut pc = 0x5648B0u32;
        loop {
            match pc {
            0x5648B0 => {
                eax = self.m.r32(esp.wrapping_add(8));
                fl_a = eax; fl_b = 0x74;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x14));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x10));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0x1C));
                self.m.w8(ecx, ((eax & 0xFF)) as u8);
                if fl_a > fl_b { pc = 0x5649F0; continue; }
                pc = 0x5648CF;
                continue;
            }
            0x5648CF => {
                eax = (self.m.r8(eax.wrapping_add(0x564E24)) as u32);
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x564DA8));
                continue;
            }
            0x5648DD => {
                fl_a = ebx; fl_b = 0xFFFFFFFF;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5649F0; continue; }
                pc = 0x5648E6;
                continue;
            }
            0x5648E6 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5648F2 => {
                fl_a = esi; fl_b = 3;
                if fl_a >= fl_b { pc = 0x564901; continue; }
                pc = 0x5648F7;
                continue;
            }
            0x5648F7 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x564901 => {
                eax = (eax & !0xFF) | (((self.m.r8(edx) as u32)) & 0xFF);
                edx = (edx & !0xFF) | (((self.m.r8(edx.wrapping_add(4)) as u32)) & 0xFF);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w8(ecx.wrapping_add(1), ((eax & 0xFF)) as u8);
                self.m.w8(ecx.wrapping_add(2), ((edx & 0xFF)) as u8);
                eax = 3;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x564918 => {
                fl_a = esi; fl_b = 6;
                if fl_a < fl_b { pc = 0x5648F7; continue; }
                pc = 0x56491D;
                continue;
            }
            0x56491D => {
                eax = (self.m.r8(edx) as u32);
                self.m.w8(ecx.wrapping_add(1), ((eax & 0xFF)) as u8);
                eax = (self.m.r8(edx.wrapping_add(4)) as u32);
                self.m.w8(ecx.wrapping_add(2), ((eax & 0xFF)) as u8);
                eax = self.m.r32(edx.wrapping_add(4));
                fl_c = (((eax as i32) >> (8 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (8 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w8(ecx.wrapping_add(3), ((eax & 0xFF)) as u8);
                eax = (self.m.r8(edx.wrapping_add(8)) as u32);
                edx = self.m.r32(edx.wrapping_add(8));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                fl_c = (((edx as i32) >> (8 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (8 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w8(ecx.wrapping_add(4), ((eax & 0xFF)) as u8);
                self.m.w8(ecx.wrapping_add(5), ((edx & 0xFF)) as u8);
                eax = 6;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x56494F => {
                fl_a = esi; fl_b = 6;
                if fl_a < fl_b { pc = 0x5648F7; continue; }
                pc = 0x564954;
                continue;
            }
            0x564954 => {
                eax = (self.m.r8(edx.wrapping_add(4)) as u32);
                self.m.w8(ecx.wrapping_add(1), ((eax & 0xFF)) as u8);
                eax = (self.m.r8(edx) as u32);
                edx = self.m.r32(edx);
                self.m.w8(ecx.wrapping_add(2), ((eax & 0xFF)) as u8);
                eax = edx;
                fl_c = (((eax as i32) >> (8 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (8 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                self.m.w8(ecx.wrapping_add(3), ((eax & 0xFF)) as u8);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = edx;
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                fl_c = (((edx as i32) >> (24 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x18 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w8(ecx.wrapping_add(4), ((eax & 0xFF)) as u8);
                self.m.w8(ecx.wrapping_add(5), ((edx & 0xFF)) as u8);
                eax = 6;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x564985 => {
                edi = edx.wrapping_add(0xC);
                self.m.w32(esp.wrapping_add(0x18), (edi));
                ebp = edi.wrapping_add(1);
                pc = 0x564990;
                continue;
            }
            0x564990 => {
                eax = (eax & !0xFF) | (((self.m.r8(edi) as u32)) & 0xFF);
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x564990; continue; }
                pc = 0x564999;
                continue;
            }
            0x564999 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edi; fl_b = ebp;
                edi = edi.wrapping_sub(ebp);
                fl_a = ebx & ebx; fl_b = 0;
                eax = (eax & !0xFF) | ((((fl_a as i32) < 0) as u32) & 0xFF);
                ebp = eax;
                eax = edi.wrapping_add(ebp.wrapping_mul(1)).wrapping_add(4);
                fl_a = esi; fl_b = eax;
                self.m.w32(esp.wrapping_add(0x20), (eax));
                if fl_a < fl_b { pc = 0x5648F7; continue; }
                pc = 0x5649B4;
                continue;
            }
            0x5649B4 => {
                fl_a = ebx & ebx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x5649BD; continue; }
                pc = 0x5649B8;
                continue;
            }
            0x5649B8 => {
                eax = (eax & !0xFF) | (((self.m.r8(edx) as u32)) & 0xFF);
                self.m.w8(ecx.wrapping_add(1), ((eax & 0xFF)) as u8);
                pc = 0x5649BD;
                continue;
            }
            0x5649BD => {
                eax = (eax & !0xFF) | (((self.m.r8(edx.wrapping_add(4)) as u32)) & 0xFF);
                edx = (edx & !0xFF) | (((self.m.r8(edx.wrapping_add(8)) as u32)) & 0xFF);
                self.m.w8(ecx.wrapping_add(ebp.wrapping_mul(1)).wrapping_add(1), ((eax & 0xFF)) as u8);
                eax = self.m.r32(esp.wrapping_add(0x18));
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w8(ecx.wrapping_add(ebp.wrapping_mul(1)).wrapping_add(2), ((edx & 0xFF)) as u8);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ecx.wrapping_add(ebp.wrapping_mul(1)).wrapping_add(3);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5649DE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x5649DE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5648B0, 0x5649DE);
                eax = self.m.r32(esp.wrapping_add(0x2C));
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5649EC => {
                fl_a = ebx & ebx; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x5649FD; continue; }
                pc = 0x5649F0;
                continue;
            }
            0x5649F0 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5649F2;
                continue;
            }
            0x5649F2 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5649F9 => {
                fl_a = ebx & ebx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x5649F0; continue; }
                pc = 0x5649FD;
                continue;
            }
            0x5649FD => {
                edi = self.m.r32(edx.wrapping_add(4));
                ebp = edi.wrapping_add(4);
                fl_a = esi; fl_b = ebp;
                if fl_a < fl_b { pc = 0x5648F7; continue; }
                pc = 0x564A0B;
                continue;
            }
            0x564A0B => {
                eax = (eax & !0xFF) | (((self.m.r8(edx) as u32)) & 0xFF);
                self.m.w8(ecx.wrapping_add(1), ((eax & 0xFF)) as u8);
                eax = (eax & !0xFFFF) | (((edi & 0xFFFF)) & 0xFFFF);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 8;
                edx = edx.wrapping_add(8);
                fl_a = edx; fl_b = addo;
                self.m.w16(ecx.wrapping_add(2), ((eax & 0xFFFF)) as u16);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x564A25);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x564A25); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5648B0, 0x564A25);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x564A31 => {
                fl_a = ebx & ebx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x5649F0; continue; }
                pc = 0x564A35;
                continue;
            }
            0x564A35 => {
                fl_a = esi; fl_b = 5;
                if fl_a < fl_b { pc = 0x5648F7; continue; }
                pc = 0x564A3E;
                continue;
            }
            0x564A3E => {
                eax = (self.m.r8(edx) as u32);
                self.m.w8(ecx.wrapping_add(1), ((eax & 0xFF)) as u8);
                eax = (self.m.r8(edx.wrapping_add(4)) as u32);
                edx = self.m.r32(edx.wrapping_add(4));
                self.m.w8(ecx.wrapping_add(2), ((eax & 0xFF)) as u8);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = edx;
                fl_c = (((eax as i32) >> (8 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (8 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w8(ecx.wrapping_add(3), ((eax & 0xFF)) as u8);
                self.m.w8(ecx.wrapping_add(4), ((edx & 0xFF)) as u8);
                eax = 5;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x564A68 => {
                fl_a = ebx & ebx; fl_b = 0;
                eax = (eax & !0xFF) | ((((fl_a as i32) < 0) as u32) & 0xFF);
                fl_a = edi; fl_b = 0x11;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x564A7A; continue; }
                pc = 0x564A72;
                continue;
            }
            0x564A72 => {
                fl_a = ebx & ebx; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x564A7A; continue; }
                pc = 0x564A76;
                continue;
            }
            0x564A76 => {
                ebx = (ebx & !0xFF) | ((0) & 0xFF);
                fl_a = 0; fl_b = 0;
                pc = 0x564A7C;
                continue;
            }
            0x564A7A => {
                ebx = (ebx & !0xFF) | ((1) & 0xFF);
                pc = 0x564A7C;
                continue;
            }
            0x564A7C => {
                edi = (eax & 0xFF);
                ebp = (ebx & 0xFF);
                ebp = edi.wrapping_add(ebp.wrapping_mul(1)).wrapping_add(1);
                fl_a = esi; fl_b = ebp;
                if fl_a < fl_b { pc = 0x5648F7; continue; }
                pc = 0x564A8E;
                continue;
            }
            0x564A8E => {
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x564A97; continue; }
                pc = 0x564A92;
                continue;
            }
            0x564A92 => {
                eax = (eax & !0xFF) | (((self.m.r8(edx) as u32)) & 0xFF);
                self.m.w8(ecx.wrapping_add(1), ((eax & 0xFF)) as u8);
                pc = 0x564A97;
                continue;
            }
            0x564A97 => {
                fl_a = (((ebx & 0xFF) & (ebx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x564AA2; continue; }
                pc = 0x564A9B;
                continue;
            }
            0x564A9B => {
                edx = (edx & !0xFF) | (((self.m.r8(edx.wrapping_add(4)) as u32)) & 0xFF);
                self.m.w8(edi.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(1), ((edx & 0xFF)) as u8);
                pc = 0x564AA2;
                continue;
            }
            0x564AA2 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x564AAB => {
                fl_a = ebx & ebx; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x564AF2; continue; }
                pc = 0x564AAF;
                continue;
            }
            0x564AAF => {
                fl_a = edi; fl_b = 0x79;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5649F0; continue; }
                pc = 0x564AB8;
                continue;
            }
            0x564AB8 => {
                edi = self.m.r32(edx.wrapping_add(4));
                eax = edi.wrapping_sub(1);
                fl_c = (eax >> (8 - 1)) & 1;
                eax = (eax >> (8 & 31));
                fl_a = eax; fl_b = 0;
                let addo = ((0x70) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF).wrapping_add(0x70)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = addo;
                ebp = edi.wrapping_add(2);
                fl_a = esi; fl_b = ebp;
                self.m.w8(ecx, ((eax & 0xFF)) as u8);
                if fl_a < fl_b { pc = 0x5648F7; continue; }
                pc = 0x564AD0;
                continue;
            }
            0x564AD0 => {
                eax = (eax & !0xFF) | (((self.m.r8(edx.wrapping_add(4)) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((1) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF).wrapping_sub(1)) & 0xFF);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 8;
                edx = edx.wrapping_add(8);
                fl_a = edx; fl_b = addo;
                self.m.w8(ecx.wrapping_add(1), ((eax & 0xFF)) as u8);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 2;
                ecx = ecx.wrapping_add(2);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x564AE6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x564AE6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5648B0, 0x564AE6);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x564AF2 => {
                edi = self.m.r32(edx.wrapping_add(4));
                eax = edi.wrapping_sub(1);
                fl_c = (eax >> (8 - 1)) & 1;
                eax = (eax >> (8 & 31));
                fl_a = eax; fl_b = 0;
                let addo = ((0x70) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF).wrapping_add(0x70)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = addo;
                ebp = edi.wrapping_add(3);
                fl_a = esi; fl_b = ebp;
                self.m.w8(ecx, ((eax & 0xFF)) as u8);
                if fl_a < fl_b { pc = 0x5648F7; continue; }
                pc = 0x564B0A;
                continue;
            }
            0x564B0A => {
                eax = (self.m.r8(edx) as u32);
                self.m.w8(ecx.wrapping_add(1), ((eax & 0xFF)) as u8);
                eax = (self.m.r8(edx.wrapping_add(4)) as u32);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((1) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF).wrapping_sub(1)) & 0xFF);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 8;
                edx = edx.wrapping_add(8);
                fl_a = edx; fl_b = addo;
                self.m.w8(ecx.wrapping_add(2), ((eax & 0xFF)) as u8);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 3;
                ecx = ecx.wrapping_add(3);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x564B27);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x564B27); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5648B0, 0x564B27);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x564B33 => {
                fl_a = ebx & ebx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x5649F0; continue; }
                pc = 0x564B3B;
                continue;
            }
            0x564B3B => {
                pc = 0x5648F2;
                continue;
            }
            0x564B40 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ebx & ebx; fl_b = 0;
                eax = (eax & !0xFF) | ((((fl_a as i32) < 0) as u32) & 0xFF);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = esi; fl_b = eax;
                if fl_a < fl_b { pc = 0x5648F7; continue; }
                pc = 0x564B52;
                continue;
            }
            0x564B52 => {
                fl_a = ebx & ebx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x5649F2; continue; }
                pc = 0x564B5A;
                continue;
            }
            0x564B5A => {
                edx = (edx & !0xFF) | (((self.m.r8(edx) as u32)) & 0xFF);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w8(ecx.wrapping_add(1), ((edx & 0xFF)) as u8);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x564B66 => {
                fl_a = ebx & ebx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x5649F0; continue; }
                pc = 0x564B6E;
                continue;
            }
            0x564B6E => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x564B7A => {
                fl_a = ebx & ebx; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x564B87; continue; }
                pc = 0x564B7E;
                continue;
            }
            0x564B7E => {
                fl_a = edi; fl_b = 0xFFFFFFFF;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5649F0; continue; }
                pc = 0x564B87;
                continue;
            }
            0x564B87 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x564B93 => {
                fl_a = ebx & ebx; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x564BA0; continue; }
                pc = 0x564B97;
                continue;
            }
            0x564B97 => {
                fl_a = edi; fl_b = 0xFFFFFFFF;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5649F0; continue; }
                pc = 0x564BA0;
                continue;
            }
            0x564BA0 => {
                fl_a = esi; fl_b = 2;
                if fl_a < fl_b { pc = 0x5648F7; continue; }
                pc = 0x564BA9;
                continue;
            }
            0x564BA9 => {
                eax = (eax & !0xFF) | (((self.m.r8(edx) as u32)) & 0xFF);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w8(ecx.wrapping_add(1), ((eax & 0xFF)) as u8);
                eax = 2;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x564BBA => {
                fl_a = esi; fl_b = 9;
                if fl_a < fl_b { pc = 0x5648F7; continue; }
                pc = 0x564BC3;
                continue;
            }
            0x564BC3 => {
                eax = (self.m.r8(edx) as u32);
                esi = self.m.r32(edx);
                self.m.w8(ecx.wrapping_add(1), ((eax & 0xFF)) as u8);
                eax = esi;
                fl_c = (((eax as i32) >> (8 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (8 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                self.m.w8(ecx.wrapping_add(2), ((eax & 0xFF)) as u8);
                eax = esi;
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                self.m.w8(ecx.wrapping_add(3), ((eax & 0xFF)) as u8);
                eax = esi;
                fl_c = (((eax as i32) >> (24 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x18 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                self.m.w8(ecx.wrapping_add(4), ((eax & 0xFF)) as u8);
                eax = (self.m.r8(edx.wrapping_add(4)) as u32);
                edx = self.m.r32(edx.wrapping_add(4));
                self.m.w8(ecx.wrapping_add(5), ((eax & 0xFF)) as u8);
                eax = edx;
                fl_c = (eax >> (8 - 1)) & 1;
                eax = (eax >> (8 & 31));
                fl_a = eax; fl_b = 0;
                self.m.w8(ecx.wrapping_add(6), ((eax & 0xFF)) as u8);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = edx;
                fl_c = (eax >> (16 - 1)) & 1;
                eax = (eax >> (0x10 & 31));
                fl_a = eax; fl_b = 0;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                fl_c = (edx >> (24 - 1)) & 1;
                edx = (edx >> (0x18 & 31));
                fl_a = edx; fl_b = 0;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w8(ecx.wrapping_add(7), ((eax & 0xFF)) as u8);
                self.m.w8(ecx.wrapping_add(8), ((edx & 0xFF)) as u8);
                eax = 9;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x564C0F => {
                fl_a = edi; fl_b = 0xFFFFFFFF;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5649F0; continue; }
                pc = 0x564C18;
                continue;
            }
            0x564C18 => {
                fl_a = esi; fl_b = 2;
                if fl_a < fl_b { pc = 0x5648F7; continue; }
                pc = 0x564C21;
                continue;
            }
            0x564C21 => {
                edx = (edx & !0xFF) | (((self.m.r8(edx) as u32)) & 0xFF);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w8(ecx.wrapping_add(1), ((edx & 0xFF)) as u8);
                eax = 2;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x564C32 => {
                fl_a = edi; fl_b = 0x1D;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5649F0; continue; }
                pc = 0x564C3B;
                continue;
            }
            0x564C3B => {
                fl_a = esi; fl_b = 2;
                if fl_a >= fl_b { pc = 0x564BA9; continue; }
                pc = 0x564C44;
                continue;
            }
            0x564C44 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x564C4E => {
                fl_a = edi; fl_b = 0xFFFFFFFF;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5649F0; continue; }
                pc = 0x564C57;
                continue;
            }
            0x564C57 => {
                fl_a = esi; fl_b = 2;
                if fl_a >= fl_b { pc = 0x564C21; continue; }
                pc = 0x564C5C;
                continue;
            }
            0x564C5C => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x564C66 => {
                fl_a = esi; fl_b = 3;
                if fl_a < fl_b { pc = 0x5648F7; continue; }
                pc = 0x564C6F;
                continue;
            }
            0x564C6F => {
                eax = (eax & !0xFF) | (((self.m.r8(edx) as u32)) & 0xFF);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                fl_c = (((((eax & 0xFF)) & 0xFF) as u64) >> (8 - 4)) as u32 & 1;
                eax = (eax & !0xFF) | (((eax & 0xFF).wrapping_shl(4 & 31)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                let addo = (((self.m.r8(edx.wrapping_add(4)) as u32)) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF).wrapping_add((self.m.r8(edx.wrapping_add(4)) as u32))) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = addo;
                edx = (edx & !0xFF) | (((self.m.r8(edx.wrapping_add(8)) as u32)) & 0xFF);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w8(ecx.wrapping_add(1), ((eax & 0xFF)) as u8);
                self.m.w8(ecx.wrapping_add(2), ((edx & 0xFF)) as u8);
                eax = 3;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x564C8C => {
                fl_a = esi; fl_b = 8;
                if fl_a < fl_b { pc = 0x5648F7; continue; }
                pc = 0x564C95;
                continue;
            }
            0x564C95 => {
                eax = (self.m.r8(edx) as u32);
                fl_c = (((((eax & 0xFF)) & 0xFF) as u64) >> (8 - 4)) as u32 & 1;
                eax = (eax & !0xFF) | (((eax & 0xFF).wrapping_shl(4 & 31)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                let addo = (((self.m.r8(edx.wrapping_add(4)) as u32)) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF).wrapping_add((self.m.r8(edx.wrapping_add(4)) as u32))) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = addo;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w8(ecx.wrapping_add(1), ((eax & 0xFF)) as u8);
                eax = (self.m.r8(edx.wrapping_add(0xC)) as u32);
                self.m.w8(ecx.wrapping_add(2), ((eax & 0xFF)) as u8);
                eax = (self.m.r8(edx.wrapping_add(0x10)) as u32);
                self.m.w8(ecx.wrapping_add(3), ((eax & 0xFF)) as u8);
                eax = (self.m.r8(edx.wrapping_add(8)) as u32);
                self.m.w8(ecx.wrapping_add(4), ((eax & 0xFF)) as u8);
                eax = (self.m.r8(edx.wrapping_add(9)) as u32);
                self.m.w8(ecx.wrapping_add(5), ((eax & 0xFF)) as u8);
                eax = (self.m.r8(edx.wrapping_add(0xA)) as u32);
                edx = (edx & !0xFF) | (((self.m.r8(edx.wrapping_add(0xB)) as u32)) & 0xFF);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w8(ecx.wrapping_add(6), ((eax & 0xFF)) as u8);
                self.m.w8(ecx.wrapping_add(7), ((edx & 0xFF)) as u8);
                eax = 8;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x564CD6 => {
                fl_a = esi; fl_b = 4;
                if fl_a < fl_b { pc = 0x5648F7; continue; }
                pc = 0x564CDF;
                continue;
            }
            0x564CDF => {
                eax = (self.m.r8(edx) as u32);
                fl_c = (((((eax & 0xFF)) & 0xFF) as u64) >> (8 - 4)) as u32 & 1;
                eax = (eax & !0xFF) | (((eax & 0xFF).wrapping_shl(4 & 31)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                let addo = (((self.m.r8(edx.wrapping_add(4)) as u32)) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF).wrapping_add((self.m.r8(edx.wrapping_add(4)) as u32))) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = addo;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w8(ecx.wrapping_add(1), ((eax & 0xFF)) as u8);
                eax = (self.m.r8(edx.wrapping_add(8)) as u32);
                edx = (edx & !0xFF) | (((self.m.r8(edx.wrapping_add(0xC)) as u32)) & 0xFF);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w8(ecx.wrapping_add(2), ((eax & 0xFF)) as u8);
                self.m.w8(ecx.wrapping_add(3), ((edx & 0xFF)) as u8);
                eax = 4;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x564D04 => {
                fl_a = ebx & ebx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x564D11; continue; }
                pc = 0x564D08;
                continue;
            }
            0x564D08 => {
                fl_a = ebx; fl_b = 0xFFFFFFFE;
                if fl_a != fl_b { pc = 0x5649F0; continue; }
                pc = 0x564D11;
                continue;
            }
            0x564D11 => {
                fl_a = esi; fl_b = 2;
                if fl_a >= fl_b { pc = 0x564BA9; continue; }
                pc = 0x564D1A;
                continue;
            }
            0x564D1A => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x564D24 => {
                fl_a = esi; fl_b = 5;
                if fl_a < fl_b { pc = 0x5648F7; continue; }
                pc = 0x564D2D;
                continue;
            }
            0x564D2D => {
                eax = (eax & !0xFF) | (((self.m.r8(edx) as u32)) & 0xFF);
                edx = self.m.r32(edx);
                self.m.w8(ecx.wrapping_add(1), ((eax & 0xFF)) as u8);
                eax = edx;
                fl_c = (eax >> (8 - 1)) & 1;
                eax = (eax >> (8 & 31));
                fl_a = eax; fl_b = 0;
                self.m.w8(ecx.wrapping_add(2), ((eax & 0xFF)) as u8);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = edx;
                fl_c = (eax >> (16 - 1)) & 1;
                eax = (eax >> (0x10 & 31));
                fl_a = eax; fl_b = 0;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                fl_c = (edx >> (24 - 1)) & 1;
                edx = (edx >> (0x18 & 31));
                fl_a = edx; fl_b = 0;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w8(ecx.wrapping_add(3), ((eax & 0xFF)) as u8);
                self.m.w8(ecx.wrapping_add(4), ((edx & 0xFF)) as u8);
                eax = 5;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x564D56 => {
                fl_a = ebx; fl_b = 0xFFFFFFFE;
                if fl_a != fl_b { pc = 0x5649F0; continue; }
                pc = 0x564D5F;
                continue;
            }
            0x564D5F => {
                fl_a = esi; fl_b = 6;
                if fl_a < fl_b { pc = 0x5648F7; continue; }
                pc = 0x564D68;
                continue;
            }
            0x564D68 => {
                eax = (eax & !0xFF) | (((self.m.r8(edx) as u32)) & 0xFF);
                edx = self.m.r32(edx.wrapping_add(4));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w8(ecx.wrapping_add(1), ((eax & 0xFF)) as u8);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = ebx.wrapping_add(8);
                self.m.w32(ecx.wrapping_add(2), (edx));
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x564D7D => {
                fl_a = ebx & ebx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x5649F0; continue; }
                pc = 0x564D85;
                continue;
            }
            0x564D85 => {
                fl_a = esi; fl_b = 6;
                if fl_a < fl_b { pc = 0x5648F7; continue; }
                pc = 0x564D8E;
                continue;
            }
            0x564D8E => {
                eax = (eax & !0xFF) | (((self.m.r8(edx.wrapping_add(4)) as u32)) & 0xFF);
                edx = self.m.r32(edx);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w8(ecx.wrapping_add(1), ((eax & 0xFF)) as u8);
                self.m.w32(ecx.wrapping_add(2), (edx));
                eax = 6;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// the replay message decoder 0x564EA0 (ECX = bytes, EAX = &message, ESI = data; available, &size, game version, stream format, flag): the bytes taken, -1 short
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_564ea0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x564EA0, 0);
        let mut pc = 0x564EA0u32;
        loop {
            match pc {
            0x564EA0 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                edx = self.m.r32(ebp.wrapping_add(0x18));
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(ebp.wrapping_add(8));
                fl_a = ebx & ebx; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                if fl_a != 0 { pc = 0x564EC2; continue; }
                pc = 0x564EB7;
                continue;
            }
            0x564EB7 => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                edi = self.m.r32(esp);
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
            0x564EC2 => {
                eax = (self.m.r8(ecx) as u32);
                self.m.w32(edi, (eax));
                eax = (self.m.r8(ecx) as u32);
                fl_a = eax; fl_b = 0x74;
                if fl_a > fl_b { pc = 0x56508A; continue; }
                pc = 0x564ED3;
                continue;
            }
            0x564ED3 => {
                eax = (self.m.r8(eax.wrapping_add(0x565844)) as u32);
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x5657BC));
                continue;
            }
            0x564EE1 => {
                fl_a = edx; fl_b = 0xFFFFFFFF;
                ecx = self.m.r32(ebp.wrapping_add(0xC));
                self.m.w32(ecx, (0));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x56508A; continue; }
                pc = 0x564EF3;
                continue;
            }
            0x564EF3 => {
                eax = 1;
                edi = self.m.r32(esp);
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
            0x564F00 => {
                fl_a = ebx; fl_b = 3;
                if fl_a < fl_b { pc = 0x564EB7; continue; }
                pc = 0x564F05;
                continue;
            }
            0x564F05 => {
                edx = (self.m.r8(ecx.wrapping_add(1)) as u32);
                self.m.w32(esi, (edx));
                eax = (((self.m.r8(ecx.wrapping_add(2)) as u32) as u8 as i8 as i32) as u32);
                ecx = self.m.r32(ebp.wrapping_add(0xC));
                self.m.w32(esi.wrapping_add(4), (eax));
                self.m.w32(ecx, (8));
                eax = 3;
                edi = self.m.r32(esp);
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
            0x564F28 => {
                fl_a = ebx; fl_b = 6;
                if fl_a < fl_b { pc = 0x564EB7; continue; }
                pc = 0x564F2D;
                continue;
            }
            0x564F2D => {
                edx = (self.m.r8(ecx.wrapping_add(1)) as u32);
                self.m.w32(esi, (edx));
                eax = (self.m.r8(ecx.wrapping_add(3)) as u32);
                edx = (self.m.r8(ecx.wrapping_add(2)) as u32);
                fl_c = (((((eax & 0xFFFF)) & 0xFFFF) as u64) >> (16 - 8)) as u32 & 1;
                eax = (eax & !0xFFFF) | (((eax & 0xFFFF).wrapping_shl(8 & 31)) & 0xFFFF);
                fl_a = (((eax & 0xFFFF)) & 0xFFFF); fl_b = 0;
                let addo = (((edx & 0xFFFF)) & 0xFFFF);
                eax = (eax & !0xFFFF) | (((eax & 0xFFFF).wrapping_add((edx & 0xFFFF))) & 0xFFFF);
                fl_a = (((eax & 0xFFFF)) & 0xFFFF); fl_b = addo;
                eax = (((eax & 0xFFFF) as u16 as i16 as i32) as u32);
                self.m.w32(esi.wrapping_add(4), (eax));
                edx = (self.m.r8(ecx.wrapping_add(5)) as u32);
                eax = (self.m.r8(ecx.wrapping_add(4)) as u32);
                fl_c = (((((edx & 0xFFFF)) & 0xFFFF) as u64) >> (16 - 8)) as u32 & 1;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF).wrapping_shl(8 & 31)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                let addo = (((eax & 0xFFFF)) & 0xFFFF);
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF).wrapping_add((eax & 0xFFFF))) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = addo;
                ecx = (((edx & 0xFFFF) as u16 as i16 as i32) as u32);
                edx = self.m.r32(ebp.wrapping_add(0xC));
                self.m.w32(esi.wrapping_add(8), (ecx));
                self.m.w32(edx, (0xC));
                eax = 6;
                edi = self.m.r32(esp);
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
            0x564F73 => {
                fl_a = ebx; fl_b = 6;
                if fl_a < fl_b { pc = 0x564EB7; continue; }
                pc = 0x564F7C;
                continue;
            }
            0x564F7C => {
                eax = (self.m.r8(ecx.wrapping_add(1)) as u32);
                self.m.w32(esi.wrapping_add(4), (eax));
                edx = (self.m.r8(ecx.wrapping_add(5)) as u32);
                eax = (self.m.r8(ecx.wrapping_add(4)) as u32);
                fl_c = ((edx as u64) >> (32 - 8)) as u32 & 1;
                edx = edx.wrapping_shl(8 & 31);
                fl_a = edx; fl_b = 0;
                let addo = eax;
                edx = edx.wrapping_add(eax);
                fl_a = edx; fl_b = addo;
                eax = (self.m.r8(ecx.wrapping_add(3)) as u32);
                ecx = (self.m.r8(ecx.wrapping_add(2)) as u32);
                fl_c = ((edx as u64) >> (32 - 8)) as u32 & 1;
                edx = edx.wrapping_shl(8 & 31);
                fl_a = edx; fl_b = 0;
                let addo = eax;
                edx = edx.wrapping_add(eax);
                fl_a = edx; fl_b = addo;
                fl_c = ((edx as u64) >> (32 - 8)) as u32 & 1;
                edx = edx.wrapping_shl(8 & 31);
                fl_a = edx; fl_b = 0;
                let addo = ecx;
                edx = edx.wrapping_add(ecx);
                fl_a = edx; fl_b = addo;
                self.m.w32(esi, (edx));
                edx = self.m.r32(ebp.wrapping_add(0xC));
                self.m.w32(edx, (8));
                eax = 6;
                edi = self.m.r32(esp);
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
            0x564FBA => {
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x564FCB; continue; }
                pc = 0x564FBE;
                continue;
            }
            0x564FBE => {
                fl_a = self.m.r32(ebp.wrapping_add(0x14)); fl_b = 5;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x564FCB; continue; }
                pc = 0x564FC4;
                continue;
            }
            0x564FC4 => {
                eax = 1;
                pc = 0x564FCD;
                continue;
            }
            0x564FCB => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x564FCD;
                continue;
            }
            0x564FCD => {
                let addo = 3;
                eax = eax.wrapping_add(3);
                fl_a = eax; fl_b = addo;
                fl_a = ebx; fl_b = eax;
                if fl_a < fl_b { pc = 0x564EB7; continue; }
                pc = 0x564FD8;
                continue;
            }
            0x564FD8 => {
                fl_a = edx & edx; fl_b = 0;
                edi = 1;
                if (fl_a as i32) >= 0 { pc = 0x564FF6; continue; }
                pc = 0x564FE1;
                continue;
            }
            0x564FE1 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x14)); fl_b = 5;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x564FF2; continue; }
                pc = 0x564FE7;
                continue;
            }
            0x564FE7 => {
                edx = (((self.m.r8(ecx.wrapping_add(1)) as u32) as u8 as i8 as i32) as u32);
                edi = 2;
                pc = 0x564FF6;
                continue;
            }
            0x564FF2 => {
                edx = (self.m.r8(ecx.wrapping_add(1)) as u32);
                pc = 0x564FF6;
                continue;
            }
            0x564FF6 => {
                self.m.w32(esi, (edx));
                eax = (((self.m.r8(edi.wrapping_add(ecx.wrapping_mul(1))) as u32) as u8 as i8 as i32) as u32);
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                self.m.w32(esi.wrapping_add(4), (eax));
                edx = (((self.m.r8(edi.wrapping_add(ecx.wrapping_mul(1))) as u32) as u8 as i8 as i32) as u32);
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                self.m.w32(esi.wrapping_add(8), (edx));
                edx = edi.wrapping_add(ecx.wrapping_mul(1));
                ecx = ebx;
                fl_a = ecx; fl_b = edi;
                ecx = ecx.wrapping_sub(edi);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x565018);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_599250(&mut r) { self.gen_bt.push(0x565018); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x564EA0, 0x565018);
                edi = eax.wrapping_add(edi.wrapping_mul(1)).wrapping_add(1);
                fl_a = ebx; fl_b = edi;
                self.m.w32(esp.wrapping_add(0xC), (eax));
                if fl_a < fl_b { pc = 0x564EB7; continue; }
                pc = 0x565028;
                continue;
            }
            0x565028 => {
                ebx = eax;
                fl_a = ebx; fl_b = 0x118;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x565050; continue; }
                pc = 0x565032;
                continue;
            }
            0x565032 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x10)); fl_b = 3;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x56504B; continue; }
                pc = 0x565038;
                continue;
            }
            0x565038 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x18)); fl_b = 0;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x56504B; continue; }
                pc = 0x56503E;
                continue;
            }
            0x56503E => {
                eax = 0xFFFFFFFE;
                edi = self.m.r32(esp);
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
            0x56504B => {
                ebx = 0x118;
                pc = 0x565050;
                continue;
            }
            0x565050 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi.wrapping_add(0xC);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56505B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x56505B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x564EA0, 0x56505B);
                ecx = self.m.r32(ebp.wrapping_add(0xC));
                eax = ebx.wrapping_add(0xD);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = eax; fl_b = 0x408;
                self.m.w8(ebx.wrapping_add(esi.wrapping_mul(1)).wrapping_add(0xC), (0) as u8);
                self.m.w32(ecx, (eax));
                if fl_a > fl_b { pc = 0x564EB7; continue; }
                pc = 0x565076;
                continue;
            }
            0x565076 => {
                eax = edi;
                edi = self.m.r32(esp);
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
            0x565080 => {
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x56508A; continue; }
                pc = 0x565084;
                continue;
            }
            0x565084 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x14)); fl_b = 0x11;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5650A3; continue; }
                pc = 0x56508A;
                continue;
            }
            0x56508A => {
                edx = self.m.r32(ebp.wrapping_add(0xC));
                eax = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(edx, (eax));
                pc = 0x565091;
                continue;
            }
            0x565091 => {
                edi = self.m.r32(esp);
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
            0x565099 => {
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x56508A; continue; }
                pc = 0x56509D;
                continue;
            }
            0x56509D => {
                fl_a = self.m.r32(ebp.wrapping_add(0x14)); fl_b = 0xC;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x56508A; continue; }
                pc = 0x5650A3;
                continue;
            }
            0x5650A3 => {
                fl_a = ebx; fl_b = 4;
                if fl_a < fl_b { pc = 0x564EB7; continue; }
                pc = 0x5650AC;
                continue;
            }
            0x5650AC => {
                edx = (self.m.r8(ecx.wrapping_add(1)) as u32);
                self.m.w32(esi, (edx));
                eax = (self.m.r16(ecx.wrapping_add(2)) as u32);
                fl_a = eax; fl_b = 0x400;
                self.m.w32(esi.wrapping_add(4), (eax));
                if fl_a > fl_b { pc = 0x56508A; continue; }
                pc = 0x5650C0;
                continue;
            }
            0x5650C0 => {
                edx = eax.wrapping_add(4);
                fl_a = ebx; fl_b = edx;
                if fl_a < fl_b { pc = 0x564EB7; continue; }
                pc = 0x5650CB;
                continue;
            }
            0x5650CB => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi.wrapping_add(8);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5650D9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x5650D9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x564EA0, 0x5650D9);
                ecx = self.m.r32(esi.wrapping_add(4));
                edx = self.m.r32(ebp.wrapping_add(0xC));
                let addo = 8;
                ecx = ecx.wrapping_add(8);
                fl_a = ecx; fl_b = addo;
                self.m.w32(edx, (ecx));
                eax = self.m.r32(esi.wrapping_add(4));
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                edi = self.m.r32(esp);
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
            0x5650F5 => {
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x56508A; continue; }
                pc = 0x5650F9;
                continue;
            }
            0x5650F9 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x14)); fl_b = 0x13;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x56508A; continue; }
                pc = 0x5650FF;
                continue;
            }
            0x5650FF => {
                fl_a = ebx; fl_b = 5;
                if fl_a < fl_b { pc = 0x564EB7; continue; }
                pc = 0x565108;
                continue;
            }
            0x565108 => {
                eax = (self.m.r8(ecx.wrapping_add(1)) as u32);
                self.m.w32(esi, (eax));
                edx = (self.m.r8(ecx.wrapping_add(4)) as u32);
                eax = (self.m.r8(ecx.wrapping_add(3)) as u32);
                ecx = (self.m.r8(ecx.wrapping_add(2)) as u32);
                fl_c = ((edx as u64) >> (32 - 8)) as u32 & 1;
                edx = edx.wrapping_shl(8 & 31);
                fl_a = edx; fl_b = 0;
                let addo = eax;
                edx = edx.wrapping_add(eax);
                fl_a = edx; fl_b = addo;
                fl_c = ((edx as u64) >> (32 - 8)) as u32 & 1;
                edx = edx.wrapping_shl(8 & 31);
                fl_a = edx; fl_b = 0;
                let addo = ecx;
                edx = edx.wrapping_add(ecx);
                fl_a = edx; fl_b = addo;
                fl_c = ((edx as u64) >> (32 - 8)) as u32 & 1;
                edx = edx.wrapping_shl(8 & 31);
                fl_a = edx; fl_b = 0;
                fl_c = (((edx as i32) >> (8 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (8 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                self.m.w32(esi.wrapping_add(4), (edx));
                edx = self.m.r32(ebp.wrapping_add(0xC));
                self.m.w32(edx, (8));
                eax = 5;
                edi = self.m.r32(esp);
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
            0x565143 => {
                fl_a = edx & edx; fl_b = 0;
                eax = self.m.r32(ebp.wrapping_add(0x14));
                if (fl_a as i32) >= 0 { pc = 0x56515F; continue; }
                pc = 0x56514A;
                continue;
            }
            0x56514A => {
                fl_a = eax; fl_b = 5;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x56508A; continue; }
                pc = 0x565153;
                continue;
            }
            0x565153 => {
                fl_a = eax; fl_b = 6;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x56515F; continue; }
                pc = 0x565158;
                continue;
            }
            0x565158 => {
                edi = 1;
                pc = 0x565161;
                continue;
            }
            0x56515F => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x565161;
                continue;
            }
            0x565161 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x10)); fl_b = 0x11;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x565174; continue; }
                pc = 0x565167;
                continue;
            }
            0x565167 => {
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x565170; continue; }
                pc = 0x56516B;
                continue;
            }
            0x56516B => {
                fl_a = eax; fl_b = 0x11;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x565174; continue; }
                pc = 0x565170;
                continue;
            }
            0x565170 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x565179;
                continue;
            }
            0x565174 => {
                eax = 1;
                pc = 0x565179;
                continue;
            }
            0x565179 => {
                eax = eax.wrapping_add(edi.wrapping_mul(1)).wrapping_add(1);
                fl_a = ebx; fl_b = eax;
                if fl_a < fl_b { pc = 0x564EB7; continue; }
                pc = 0x565185;
                continue;
            }
            0x565185 => {
                fl_a = edx & edx; fl_b = 0;
                edi = self.m.r32(ebp.wrapping_add(0x14));
                eax = 1;
                if (fl_a as i32) >= 0 { pc = 0x5651A3; continue; }
                pc = 0x565191;
                continue;
            }
            0x565191 => {
                fl_a = edi; fl_b = 6;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5651A3; continue; }
                pc = 0x565196;
                continue;
            }
            0x565196 => {
                eax = (self.m.r8(ecx.wrapping_add(1)) as u32);
                self.m.w32(esi, (eax));
                eax = 2;
                if fl_a != fl_b { pc = 0x5651A5; continue; }
                pc = 0x5651A3;
                continue;
            }
            0x5651A3 => {
                self.m.w32(esi, (edx));
                pc = 0x5651A5;
                continue;
            }
            0x5651A5 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x10)); fl_b = 0x11;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5651CC; continue; }
                pc = 0x5651AB;
                continue;
            }
            0x5651AB => {
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x5651B4; continue; }
                pc = 0x5651AF;
                continue;
            }
            0x5651AF => {
                fl_a = edi; fl_b = 0x11;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5651CC; continue; }
                pc = 0x5651B4;
                continue;
            }
            0x5651B4 => {
                edx = self.m.r32(ebp.wrapping_add(0xC));
                self.m.w32(esi.wrapping_add(4), (0x80));
                self.m.w32(edx, (8));
                edi = self.m.r32(esp);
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
            0x5651CC => {
                ecx = (((self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1))) as u32) as u8 as i8 as i32) as u32);
                edx = self.m.r32(ebp.wrapping_add(0xC));
                self.m.w32(esi.wrapping_add(4), (ecx));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                self.m.w32(edx, (8));
                edi = self.m.r32(esp);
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
            0x5651E7 => {
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x56525E; continue; }
                pc = 0x5651EB;
                continue;
            }
            0x5651EB => {
                fl_a = self.m.r32(ebp.wrapping_add(0x10)); fl_b = 0x79;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x56508A; continue; }
                pc = 0x5651F5;
                continue;
            }
            0x5651F5 => {
                fl_a = ebx; fl_b = 2;
                if fl_a < fl_b { pc = 0x564EB7; continue; }
                pc = 0x5651FE;
                continue;
            }
            0x5651FE => {
                eax = self.m.r32(edi);
                edx = (self.m.r8(ecx.wrapping_add(1)) as u32);
                eax = eax & 3;
                fl_a = eax; fl_b = 0;
                fl_c = ((eax as u64) >> (32 - 8)) as u32 & 1;
                eax = eax.wrapping_shl(8 & 31);
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_add(edx.wrapping_mul(1)).wrapping_add(3);
                fl_a = ebx; fl_b = eax;
                if fl_a < fl_b { pc = 0x564EB7; continue; }
                pc = 0x565216;
                continue;
            }
            0x565216 => {
                edx = self.m.r32(ebp.wrapping_add(0x18));
                self.m.w32(esi, (edx));
                eax = self.m.r32(edi);
                edx = (self.m.r8(ecx.wrapping_add(1)) as u32);
                eax = eax & 3;
                fl_a = eax; fl_b = 0;
                fl_c = ((eax as u64) >> (32 - 8)) as u32 & 1;
                eax = eax.wrapping_shl(8 & 31);
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_add(edx.wrapping_mul(1)).wrapping_add(1);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 2;
                ecx = ecx.wrapping_add(2);
                fl_a = ecx; fl_b = addo;
                self.m.w32(esi.wrapping_add(4), (eax));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi.wrapping_add(8);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56523C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x56523C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x564EA0, 0x56523C);
                ecx = self.m.r32(esi.wrapping_add(4));
                edx = self.m.r32(ebp.wrapping_add(0xC));
                let addo = 8;
                ecx = ecx.wrapping_add(8);
                fl_a = ecx; fl_b = addo;
                self.m.w32(edx, (ecx));
                self.m.w32(edi, (0x70));
                eax = self.m.r32(esi.wrapping_add(4));
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                let addo = 2;
                eax = eax.wrapping_add(2);
                fl_a = eax; fl_b = addo;
                edi = self.m.r32(esp);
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
            0x56525E => {
                fl_a = self.m.r32(ebp.wrapping_add(0x14)); fl_b = 0x11;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x56508A; continue; }
                pc = 0x565268;
                continue;
            }
            0x565268 => {
                fl_a = ebx; fl_b = 3;
                if fl_a < fl_b { pc = 0x564EB7; continue; }
                pc = 0x565271;
                continue;
            }
            0x565271 => {
                eax = self.m.r32(edi);
                edx = (self.m.r8(ecx.wrapping_add(2)) as u32);
                eax = eax & 3;
                fl_a = eax; fl_b = 0;
                fl_c = ((eax as u64) >> (32 - 8)) as u32 & 1;
                eax = eax.wrapping_shl(8 & 31);
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_add(edx.wrapping_mul(1)).wrapping_add(4);
                fl_a = ebx; fl_b = eax;
                if fl_a < fl_b { pc = 0x564EB7; continue; }
                pc = 0x565289;
                continue;
            }
            0x565289 => {
                edx = (((self.m.r8(ecx.wrapping_add(1)) as u32) as u8 as i8 as i32) as u32);
                self.m.w32(esi, (edx));
                eax = self.m.r32(edi);
                edx = (self.m.r8(ecx.wrapping_add(2)) as u32);
                eax = eax & 3;
                fl_a = eax; fl_b = 0;
                fl_c = ((eax as u64) >> (32 - 8)) as u32 & 1;
                eax = eax.wrapping_shl(8 & 31);
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_add(edx.wrapping_mul(1)).wrapping_add(1);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 3;
                ecx = ecx.wrapping_add(3);
                fl_a = ecx; fl_b = addo;
                self.m.w32(esi.wrapping_add(4), (eax));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi.wrapping_add(8);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5652B0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x5652B0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x564EA0, 0x5652B0);
                ecx = self.m.r32(esi.wrapping_add(4));
                edx = self.m.r32(ebp.wrapping_add(0xC));
                let addo = 8;
                ecx = ecx.wrapping_add(8);
                fl_a = ecx; fl_b = addo;
                self.m.w32(edx, (ecx));
                self.m.w32(edi, (0x70));
                eax = self.m.r32(esi.wrapping_add(4));
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                let addo = 3;
                eax = eax.wrapping_add(3);
                fl_a = eax; fl_b = addo;
                edi = self.m.r32(esp);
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
            0x5652D2 => {
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x56508A; continue; }
                pc = 0x5652DA;
                continue;
            }
            0x5652DA => {
                fl_a = self.m.r32(ebp.wrapping_add(0x14)); fl_b = 0x11;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x56508A; continue; }
                pc = 0x5652E4;
                continue;
            }
            0x5652E4 => {
                fl_a = ebx; fl_b = 3;
                if fl_a < fl_b { pc = 0x564EB7; continue; }
                pc = 0x5652ED;
                continue;
            }
            0x5652ED => {
                eax = (self.m.r8(ecx.wrapping_add(1)) as u32);
                edx = self.m.r32(ebp.wrapping_add(0xC));
                self.m.w32(esi, (eax));
                ecx = (self.m.r8(ecx.wrapping_add(2)) as u32);
                self.m.w32(esi.wrapping_add(4), (ecx));
                self.m.w32(edx, (8));
                eax = 3;
                edi = self.m.r32(esp);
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
            0x565310 => {
                fl_a = edx & edx; fl_b = 0;
                edi = self.m.r32(ebp.wrapping_add(0x14));
                if (fl_a as i32) >= 0 { pc = 0x565323; continue; }
                pc = 0x565317;
                continue;
            }
            0x565317 => {
                fl_a = edi; fl_b = 6;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x565323; continue; }
                pc = 0x56531C;
                continue;
            }
            0x56531C => {
                eax = 1;
                pc = 0x565325;
                continue;
            }
            0x565323 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x565325;
                continue;
            }
            0x565325 => {
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = ebx; fl_b = eax;
                if fl_a < fl_b { pc = 0x564EB7; continue; }
                pc = 0x565330;
                continue;
            }
            0x565330 => {
                fl_a = edx & edx; fl_b = 0;
                eax = 1;
                if (fl_a as i32) >= 0 { pc = 0x56534B; continue; }
                pc = 0x565339;
                continue;
            }
            0x565339 => {
                fl_a = edi; fl_b = 6;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x56534B; continue; }
                pc = 0x56533E;
                continue;
            }
            0x56533E => {
                eax = (self.m.r8(ecx.wrapping_add(1)) as u32);
                self.m.w32(esi, (eax));
                eax = 2;
                if fl_a != fl_b { pc = 0x56534D; continue; }
                pc = 0x56534B;
                continue;
            }
            0x56534B => {
                self.m.w32(esi, (edx));
                pc = 0x56534D;
                continue;
            }
            0x56534D => {
                ecx = self.m.r32(ebp.wrapping_add(0xC));
                self.m.w32(ecx, (4));
                edi = self.m.r32(esp);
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
            0x56535E => {
                fl_a = self.m.r32(ebp.wrapping_add(0x10)); fl_b = 0xFFFFFFFF;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x56508A; continue; }
                pc = 0x565368;
                continue;
            }
            0x565368 => {
                edx = self.m.r32(ebp.wrapping_add(0xC));
                eax = 1;
                self.m.w32(edx, (0));
                edi = self.m.r32(esp);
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
            0x56537E => {
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x56508A; continue; }
                pc = 0x565386;
                continue;
            }
            0x565386 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x14)); fl_b = 0x11;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x56508A; continue; }
                pc = 0x565390;
                continue;
            }
            0x565390 => {
                eax = self.m.r32(ebp.wrapping_add(0xC));
                self.m.w32(eax, (0));
                eax = 1;
                edi = self.m.r32(esp);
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
            0x5653A6 => {
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x5653B4; continue; }
                pc = 0x5653AA;
                continue;
            }
            0x5653AA => {
                fl_a = self.m.r32(ebp.wrapping_add(0x10)); fl_b = 0xFFFFFFFF;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x56508A; continue; }
                pc = 0x5653B4;
                continue;
            }
            0x5653B4 => {
                ecx = self.m.r32(ebp.wrapping_add(0xC));
                self.m.w32(ecx, (0));
                eax = 1;
                edi = self.m.r32(esp);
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
            0x5653CA => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x5653DA; continue; }
                pc = 0x5653D1;
                continue;
            }
            0x5653D1 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x10)); fl_b = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x56508A; continue; }
                pc = 0x5653DA;
                continue;
            }
            0x5653DA => {
                fl_a = ebx; fl_b = 2;
                if fl_a < fl_b { pc = 0x565091; continue; }
                pc = 0x5653E3;
                continue;
            }
            0x5653E3 => {
                edx = (self.m.r8(ecx.wrapping_add(1)) as u32);
                eax = self.m.r32(ebp.wrapping_add(0xC));
                self.m.w32(esi, (edx));
                self.m.w32(esi.wrapping_add(4), (1));
                self.m.w32(eax, (8));
                eax = 2;
                edi = self.m.r32(esp);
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
            0x565406 => {
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x56508A; continue; }
                pc = 0x56540E;
                continue;
            }
            0x56540E => {
                edx = self.m.r32(ebp.wrapping_add(0x14));
                let addo = 0xFFFFFFF4;
                edx = edx.wrapping_add(0xFFFFFFF4);
                fl_a = edx; fl_b = addo;
                fl_a = edx; fl_b = 5;
                if fl_a >= fl_b { pc = 0x56508A; continue; }
                pc = 0x56541D;
                continue;
            }
            0x56541D => {
                fl_a = ebx; fl_b = 9;
                if fl_a < fl_b { pc = 0x564EB7; continue; }
                pc = 0x565426;
                continue;
            }
            0x565426 => {
                eax = (self.m.r8(ecx.wrapping_add(4)) as u32);
                edx = (self.m.r8(ecx.wrapping_add(3)) as u32);
                fl_c = ((eax as u64) >> (32 - 8)) as u32 & 1;
                eax = eax.wrapping_shl(8 & 31);
                fl_a = eax; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                edx = (self.m.r8(ecx.wrapping_add(2)) as u32);
                fl_c = ((eax as u64) >> (32 - 8)) as u32 & 1;
                eax = eax.wrapping_shl(8 & 31);
                fl_a = eax; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                edx = (self.m.r8(ecx.wrapping_add(1)) as u32);
                fl_c = ((eax as u64) >> (32 - 8)) as u32 & 1;
                eax = eax.wrapping_shl(8 & 31);
                fl_a = eax; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                self.m.w32(esi, (eax));
                eax = (self.m.r8(ecx.wrapping_add(8)) as u32);
                edx = (self.m.r8(ecx.wrapping_add(7)) as u32);
                fl_c = ((eax as u64) >> (32 - 8)) as u32 & 1;
                eax = eax.wrapping_shl(8 & 31);
                fl_a = eax; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                edx = (self.m.r8(ecx.wrapping_add(6)) as u32);
                ecx = (self.m.r8(ecx.wrapping_add(5)) as u32);
                fl_c = ((eax as u64) >> (32 - 8)) as u32 & 1;
                eax = eax.wrapping_shl(8 & 31);
                fl_a = eax; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                edx = self.m.r32(ebp.wrapping_add(0xC));
                fl_c = ((eax as u64) >> (32 - 8)) as u32 & 1;
                eax = eax.wrapping_shl(8 & 31);
                fl_a = eax; fl_b = 0;
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                self.m.w32(esi.wrapping_add(4), (eax));
                self.m.w32(edx, (8));
                eax = 9;
                edi = self.m.r32(esp);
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
            0x56547F => {
                fl_a = self.m.r32(ebp.wrapping_add(0x10)); fl_b = 0xFFFFFFFF;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x56508A; continue; }
                pc = 0x565489;
                continue;
            }
            0x565489 => {
                fl_a = ebx; fl_b = 2;
                if fl_a < fl_b { pc = 0x564EB7; continue; }
                pc = 0x565492;
                continue;
            }
            0x565492 => {
                eax = (self.m.r8(ecx.wrapping_add(1)) as u32);
                ecx = self.m.r32(ebp.wrapping_add(0xC));
                self.m.w32(esi, (eax));
                self.m.w32(ecx, (4));
                eax = 2;
                edi = self.m.r32(esp);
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
            0x5654AE => {
                fl_a = self.m.r32(ebp.wrapping_add(0x10)); fl_b = 0x1D;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x56508A; continue; }
                pc = 0x5654B8;
                continue;
            }
            0x5654B8 => {
                fl_a = ebx; fl_b = 2;
                if fl_a < fl_b { pc = 0x564EB7; continue; }
                pc = 0x5654C1;
                continue;
            }
            0x5654C1 => {
                edx = (self.m.r8(ecx.wrapping_add(1)) as u32);
                eax = self.m.r32(ebp.wrapping_add(0xC));
                self.m.w32(esi, (edx));
                self.m.w32(eax, (4));
                eax = 2;
                edi = self.m.r32(esp);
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
            0x5654DD => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                fl_a = self.m.r32(ebp.wrapping_add(0x10)); fl_b = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x56508A; continue; }
                pc = 0x5654E9;
                continue;
            }
            0x5654E9 => {
                fl_a = ebx; fl_b = 2;
                if fl_a < fl_b { pc = 0x565091; continue; }
                pc = 0x5654F2;
                continue;
            }
            0x5654F2 => {
                ecx = (self.m.r8(ecx.wrapping_add(1)) as u32);
                edx = self.m.r32(ebp.wrapping_add(0xC));
                self.m.w32(esi, (ecx));
                self.m.w32(edx, (4));
                eax = 2;
                edi = self.m.r32(esp);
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
            0x56550E => {
                fl_a = ebx; fl_b = 3;
                if fl_a < fl_b { pc = 0x564EB7; continue; }
                pc = 0x565517;
                continue;
            }
            0x565517 => {
                eax = (self.m.r8(ecx.wrapping_add(1)) as u32);
                fl_c = (eax >> (4 - 1)) & 1;
                eax = (eax >> (4 & 31));
                fl_a = eax; fl_b = 0;
                self.m.w32(esi, (eax));
                edx = (self.m.r8(ecx.wrapping_add(1)) as u32);
                edx = edx & 0x8000000F;
                fl_a = edx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x565531; continue; }
                pc = 0x56552C;
                continue;
            }
            0x56552C => {
                edx = edx.wrapping_sub(1);
                fl_a = edx; fl_b = 0;
                edx = edx | 0xFFFFFFF0;
                fl_a = edx; fl_b = 0;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = 0;
                pc = 0x565531;
                continue;
            }
            0x565531 => {
                self.m.w32(esi.wrapping_add(4), (edx));
                eax = (self.m.r8(ecx.wrapping_add(2)) as u32);
                ecx = self.m.r32(ebp.wrapping_add(0xC));
                self.m.w32(esi.wrapping_add(8), (eax));
                self.m.w32(ecx, (0xC));
                eax = 3;
                edi = self.m.r32(esp);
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
            0x565551 => {
                fl_a = ebx; fl_b = 3;
                if fl_a < fl_b { pc = 0x564EB7; continue; }
                pc = 0x56555A;
                continue;
            }
            0x56555A => {
                edx = (self.m.r8(ecx.wrapping_add(1)) as u32);
                fl_c = (edx >> (4 - 1)) & 1;
                edx = (edx >> (4 & 31));
                fl_a = edx; fl_b = 0;
                self.m.w32(esi, (edx));
                eax = (self.m.r8(ecx.wrapping_add(1)) as u32);
                eax = eax & 0x8000000F;
                fl_a = eax; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x565573; continue; }
                pc = 0x56556E;
                continue;
            }
            0x56556E => {
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                eax = eax | 0xFFFFFFF0;
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                pc = 0x565573;
                continue;
            }
            0x565573 => {
                self.m.w32(esi.wrapping_add(4), (eax));
                ecx = (ecx & !0xFF) | (((self.m.r8(ecx.wrapping_add(2)) as u32)) & 0xFF);
                eax = self.m.r32(ebp.wrapping_add(0xC));
                let addo = ((1) & 0xFF);
                ecx = (ecx & !0xFF) | (((ecx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = addo;
                edx = (ecx & 0xFF);
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                self.m.w32(esi.wrapping_add(8), (edx));
                self.m.w32(eax, (0xC));
                eax = 3;
                edi = self.m.r32(esp);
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
            0x56559B => {
                fl_a = ebx; fl_b = 3;
                if fl_a < fl_b { pc = 0x564EB7; continue; }
                pc = 0x5655A4;
                continue;
            }
            0x5655A4 => {
                edx = (self.m.r8(ecx.wrapping_add(1)) as u32);
                fl_c = (edx >> (4 - 1)) & 1;
                edx = (edx >> (4 & 31));
                fl_a = edx; fl_b = 0;
                self.m.w32(esi, (edx));
                eax = (self.m.r8(ecx.wrapping_add(1)) as u32);
                eax = eax & 0x8000000F;
                fl_a = eax; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x5655BD; continue; }
                pc = 0x5655B8;
                continue;
            }
            0x5655B8 => {
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                eax = eax | 0xFFFFFFF0;
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                pc = 0x5655BD;
                continue;
            }
            0x5655BD => {
                edx = self.m.r32(ebp.wrapping_add(0xC));
                self.m.w32(esi.wrapping_add(4), (eax));
                ecx = (self.m.r8(ecx.wrapping_add(2)) as u32);
                self.m.w32(esi.wrapping_add(8), (ecx));
                self.m.w32(edx, (0xC));
                eax = 3;
                edi = self.m.r32(esp);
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
            0x5655DD => {
                fl_a = ebx; fl_b = 8;
                if fl_a < fl_b { pc = 0x564EB7; continue; }
                pc = 0x5655E6;
                continue;
            }
            0x5655E6 => {
                eax = (self.m.r8(ecx.wrapping_add(1)) as u32);
                fl_c = (eax >> (4 - 1)) & 1;
                eax = (eax >> (4 & 31));
                fl_a = eax; fl_b = 0;
                self.m.w32(esi, (eax));
                edx = (self.m.r8(ecx.wrapping_add(1)) as u32);
                edx = edx & 0x8000000F;
                fl_a = edx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x565600; continue; }
                pc = 0x5655FB;
                continue;
            }
            0x5655FB => {
                edx = edx.wrapping_sub(1);
                fl_a = edx; fl_b = 0;
                edx = edx | 0xFFFFFFF0;
                fl_a = edx; fl_b = 0;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = 0;
                pc = 0x565600;
                continue;
            }
            0x565600 => {
                self.m.w32(esi.wrapping_add(4), (edx));
                eax = (((self.m.r8(ecx.wrapping_add(2)) as u32) as u8 as i8 as i32) as u32);
                self.m.w32(esi.wrapping_add(0xC), (eax));
                edx = (((self.m.r8(ecx.wrapping_add(3)) as u32) as u8 as i8 as i32) as u32);
                self.m.w32(esi.wrapping_add(0x10), (edx));
                eax = (self.m.r8(ecx.wrapping_add(5)) as u32);
                edx = (edx & !0xFFFF) | (((self.m.r8(ecx.wrapping_add(4)) as u32)) & 0xFFFF);
                fl_c = (((((eax & 0xFFFF)) & 0xFFFF) as u64) >> (16 - 8)) as u32 & 1;
                eax = (eax & !0xFFFF) | (((eax & 0xFFFF).wrapping_shl(8 & 31)) & 0xFFFF);
                fl_a = (((eax & 0xFFFF)) & 0xFFFF); fl_b = 0;
                let addo = (((edx & 0xFFFF)) & 0xFFFF);
                eax = (eax & !0xFFFF) | (((eax & 0xFFFF).wrapping_add((edx & 0xFFFF))) & 0xFFFF);
                fl_a = (((eax & 0xFFFF)) & 0xFFFF); fl_b = addo;
                edx = self.m.r32(ebp.wrapping_add(0xC));
                self.m.w16(esi.wrapping_add(8), ((eax & 0xFFFF)) as u16);
                eax = (self.m.r8(ecx.wrapping_add(7)) as u32);
                ecx = (ecx & !0xFFFF) | (((self.m.r8(ecx.wrapping_add(6)) as u32)) & 0xFFFF);
                fl_c = (((((eax & 0xFFFF)) & 0xFFFF) as u64) >> (16 - 8)) as u32 & 1;
                eax = (eax & !0xFFFF) | (((eax & 0xFFFF).wrapping_shl(8 & 31)) & 0xFFFF);
                fl_a = (((eax & 0xFFFF)) & 0xFFFF); fl_b = 0;
                let addo = (((ecx & 0xFFFF)) & 0xFFFF);
                eax = (eax & !0xFFFF) | (((eax & 0xFFFF).wrapping_add((ecx & 0xFFFF))) & 0xFFFF);
                fl_a = (((eax & 0xFFFF)) & 0xFFFF); fl_b = addo;
                self.m.w16(esi.wrapping_add(0xA), ((eax & 0xFFFF)) as u16);
                self.m.w32(edx, (0x14));
                eax = 8;
                edi = self.m.r32(esp);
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
            0x56564F => {
                fl_a = ebx; fl_b = 4;
                if fl_a < fl_b { pc = 0x564EB7; continue; }
                pc = 0x565658;
                continue;
            }
            0x565658 => {
                eax = (self.m.r8(ecx.wrapping_add(1)) as u32);
                fl_c = (eax >> (4 - 1)) & 1;
                eax = (eax >> (4 & 31));
                fl_a = eax; fl_b = 0;
                self.m.w32(esi, (eax));
                edx = (self.m.r8(ecx.wrapping_add(1)) as u32);
                edx = edx & 0x8000000F;
                fl_a = edx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x565672; continue; }
                pc = 0x56566D;
                continue;
            }
            0x56566D => {
                edx = edx.wrapping_sub(1);
                fl_a = edx; fl_b = 0;
                edx = edx | 0xFFFFFFF0;
                fl_a = edx; fl_b = 0;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = 0;
                pc = 0x565672;
                continue;
            }
            0x565672 => {
                self.m.w32(esi.wrapping_add(4), (edx));
                eax = (self.m.r8(ecx.wrapping_add(2)) as u32);
                edx = self.m.r32(ebp.wrapping_add(0xC));
                self.m.w32(esi.wrapping_add(8), (eax));
                ecx = (self.m.r8(ecx.wrapping_add(3)) as u32);
                self.m.w32(esi.wrapping_add(0xC), (ecx));
                self.m.w32(edx, (0x10));
                eax = 4;
                edi = self.m.r32(esp);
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
            0x565699 => {
                fl_a = ebx; fl_b = 5;
                if fl_a < fl_b { pc = 0x564EB7; continue; }
                pc = 0x5656A2;
                continue;
            }
            0x5656A2 => {
                eax = (self.m.r8(ecx.wrapping_add(4)) as u32);
                edx = (self.m.r8(ecx.wrapping_add(3)) as u32);
                fl_c = ((eax as u64) >> (32 - 8)) as u32 & 1;
                eax = eax.wrapping_shl(8 & 31);
                fl_a = eax; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                edx = (self.m.r8(ecx.wrapping_add(2)) as u32);
                ecx = (self.m.r8(ecx.wrapping_add(1)) as u32);
                fl_c = ((eax as u64) >> (32 - 8)) as u32 & 1;
                eax = eax.wrapping_shl(8 & 31);
                fl_a = eax; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                edx = self.m.r32(ebp.wrapping_add(0xC));
                fl_c = ((eax as u64) >> (32 - 8)) as u32 & 1;
                eax = eax.wrapping_shl(8 & 31);
                fl_a = eax; fl_b = 0;
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                self.m.w32(esi, (eax));
                self.m.w32(edx, (4));
                eax = 5;
                edi = self.m.r32(esp);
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
            0x5656D9 => {
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x5656F0; continue; }
                pc = 0x5656DD;
                continue;
            }
            0x5656DD => {
                fl_a = edx; fl_b = 0xFFFFFFFE;
                if fl_a != fl_b { pc = 0x56508A; continue; }
                pc = 0x5656E6;
                continue;
            }
            0x5656E6 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x14)); fl_b = 0xD;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x56508A; continue; }
                pc = 0x5656F0;
                continue;
            }
            0x5656F0 => {
                fl_a = ebx; fl_b = 2;
                if fl_a >= fl_b { pc = 0x565492; continue; }
                pc = 0x5656F9;
                continue;
            }
            0x5656F9 => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                edi = self.m.r32(esp);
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
            0x565704 => {
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x56508A; continue; }
                pc = 0x56570C;
                continue;
            }
            0x56570C => {
                fl_a = self.m.r32(ebp.wrapping_add(0x14)); fl_b = 0xB;
                if fl_a != fl_b { pc = 0x56508A; continue; }
                pc = 0x565716;
                continue;
            }
            0x565716 => {
                fl_a = ebx; fl_b = 9;
                if fl_a < fl_b { pc = 0x564EB7; continue; }
                pc = 0x56571F;
                continue;
            }
            0x56571F => {
                edx = self.m.r32(ecx.wrapping_add(1));
                self.m.w32(esi, (edx));
                eax = self.m.r32(ecx.wrapping_add(5));
                ecx = self.m.r32(ebp.wrapping_add(0xC));
                self.m.w32(esi.wrapping_add(4), (eax));
                self.m.w32(ecx, (8));
                eax = 9;
                edi = self.m.r32(esp);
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
            0x565740 => {
                fl_a = edx; fl_b = 0xFFFFFFFE;
                if fl_a != fl_b { pc = 0x56508A; continue; }
                pc = 0x565749;
                continue;
            }
            0x565749 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x14)); fl_b = 0xD;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x56508A; continue; }
                pc = 0x565753;
                continue;
            }
            0x565753 => {
                fl_a = ebx; fl_b = 6;
                if fl_a < fl_b { pc = 0x564EB7; continue; }
                pc = 0x56575C;
                continue;
            }
            0x56575C => {
                edx = (self.m.r8(ecx.wrapping_add(1)) as u32);
                self.m.w32(esi, (edx));
                eax = self.m.r32(ecx.wrapping_add(2));
                ecx = self.m.r32(ebp.wrapping_add(0xC));
                self.m.w32(esi.wrapping_add(4), (eax));
                self.m.w32(ecx, (8));
                eax = 6;
                edi = self.m.r32(esp);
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
            0x56577E => {
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x56508A; continue; }
                pc = 0x565786;
                continue;
            }
            0x565786 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x14)); fl_b = 0xF;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x56508A; continue; }
                pc = 0x565790;
                continue;
            }
            0x565790 => {
                fl_a = ebx; fl_b = 6;
                if fl_a < fl_b { pc = 0x564EB7; continue; }
                pc = 0x565799;
                continue;
            }
            0x565799 => {
                edx = (self.m.r8(ecx.wrapping_add(1)) as u32);
                self.m.w32(esi.wrapping_add(4), (edx));
                eax = self.m.r32(ecx.wrapping_add(2));
                ecx = self.m.r32(ebp.wrapping_add(0xC));
                self.m.w32(esi, (eax));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ecx, (8));
                eax = 6;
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

    /// WA 0x5658c0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5658c0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5658C0, 0);
        let mut pc = 0x5658C0u32;
        loop {
            match pc {
            0x5658C0 => {
                let addo = 0xFFFFFFFC;
                eax = eax.wrapping_add(0xFFFFFFFC);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0x32;
                if fl_a > fl_b { pc = 0x5658DC; continue; }
                pc = 0x5658C8;
                continue;
            }
            0x5658C8 => {
                eax = (self.m.r8(eax.wrapping_add(0x5658E8)) as u32);
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x5658E0));
                continue;
            }
            0x5658D6 => {
                eax = 1;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5658DC => {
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

    /// WA 0x565920 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_565920(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x565920, 0);
        let mut pc = 0x565920u32;
        loop {
            match pc {
            0x565920 => {
                let addo = 0xFFFFFFE4;
                eax = eax.wrapping_add(0xFFFFFFE4);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0x16;
                if fl_a > fl_b { pc = 0x56593C; continue; }
                pc = 0x565928;
                continue;
            }
            0x565928 => {
                eax = (self.m.r8(eax.wrapping_add(0x565948)) as u32);
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x565940));
                continue;
            }
            0x565936 => {
                eax = 1;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x56593C => {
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

    /// WA 0x565960 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_565960(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x565960, 0);
        let mut pc = 0x565960u32;
        loop {
            match pc {
            0x565960 => {
                let addo = 0xFFFFFFF6;
                eax = eax.wrapping_add(0xFFFFFFF6);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0x33;
                if fl_a > fl_b { pc = 0x565982; continue; }
                pc = 0x565968;
                continue;
            }
            0x565968 => {
                eax = (self.m.r8(eax.wrapping_add(0x565994)) as u32);
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x565988));
                continue;
            }
            0x565976 => {
                eax = (eax & !0xFF) | ((1) & 0xFF);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x56597B => {
                eax = (eax & !0xFF) | (((self.m.r8(esp.wrapping_add(4)) as u32)) & 0xFF);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x565982 => {
                eax = (eax & !0xFF) | ((0) & 0xFF);
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5659d0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5659d0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5659D0, 0);
        let mut pc = 0x5659D0u32;
        loop {
            match pc {
            0x5659D0 => {
                fl_a = eax; fl_b = 0x3E;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5659E0; continue; }
                pc = 0x5659D5;
                continue;
            }
            0x5659D5 => {
                fl_a = eax; fl_b = 0x46;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5659E0; continue; }
                pc = 0x5659DA;
                continue;
            }
            0x5659DA => {
                eax = 1;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5659E0 => {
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

    /// WA 0x5659f0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5659f0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5659F0, 0);
        let mut pc = 0x5659F0u32;
        loop {
            match pc {
            0x5659F0 => {
                fl_a = eax; fl_b = 0x43;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x565A00; continue; }
                pc = 0x5659F5;
                continue;
            }
            0x5659F5 => {
                fl_a = eax; fl_b = 0x46;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x565A00; continue; }
                pc = 0x5659FA;
                continue;
            }
            0x5659FA => {
                eax = 1;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x565A00 => {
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

    /// WA 0x565a10 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_565a10(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x565A10, 0);
        let mut pc = 0x565A10u32;
        loop {
            match pc {
            0x565A10 => {
                let addo = 0xFFFFFFFB;
                eax = eax.wrapping_add(0xFFFFFFFB);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0x2D;
                if fl_a > fl_b { pc = 0x565A3E; continue; }
                pc = 0x565A18;
                continue;
            }
            0x565A18 => {
                eax = (self.m.r8(eax.wrapping_add(0x565A50)) as u32);
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x565A44));
                continue;
            }
            0x565A26 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esp.wrapping_add(4)); fl_b = 0x1EA;
                eax = (eax & !0xFF) | ((((fl_a as i32) >= (fl_b as i32)) as u32) & 0xFF);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x565A36 => {
                eax = 1;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x565A3E => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x565a80 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_565a80(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x565A80, 0);
        let mut pc = 0x565A80u32;
        loop {
            match pc {
            0x565A80 => {
                ecx = self.m.r32(eax.wrapping_add(0x30));
                fl_a = ecx; fl_b = 3;
                edx = 1;
                if fl_a == fl_b { pc = 0x565AC6; continue; }
                pc = 0x565A8D;
                continue;
            }
            0x565A8D => {
                fl_a = ecx; fl_b = edx;
                if fl_a != fl_b { pc = 0x565A9F; continue; }
                pc = 0x565A91;
                continue;
            }
            0x565A91 => {
                fl_a = self.m.r32(eax.wrapping_add(0x38)); fl_b = 3;
                if fl_a != fl_b { pc = 0x565A9F; continue; }
                pc = 0x565A97;
                continue;
            }
            0x565A97 => {
                fl_a = self.m.r32(eax.wrapping_add(0xA4)); fl_b = edx;
                if fl_a == fl_b { pc = 0x565AC6; continue; }
                pc = 0x565A9F;
                continue;
            }
            0x565A9F => {
                fl_a = ecx; fl_b = 2;
                if fl_a != fl_b { pc = 0x565AB1; continue; }
                pc = 0x565AA4;
                continue;
            }
            0x565AA4 => {
                fl_a = self.m.r32(eax.wrapping_add(0x38)); fl_b = ecx;
                if fl_a != fl_b { pc = 0x565AB1; continue; }
                pc = 0x565AA9;
                continue;
            }
            0x565AA9 => {
                fl_a = self.m.r32(eax.wrapping_add(0xA4)); fl_b = edx;
                if fl_a == fl_b { pc = 0x565AC6; continue; }
                pc = 0x565AB1;
                continue;
            }
            0x565AB1 => {
                fl_a = ecx; fl_b = 4;
                if fl_a != fl_b { pc = 0x565AC3; continue; }
                pc = 0x565AB6;
                continue;
            }
            0x565AB6 => {
                eax = self.m.r32(eax.wrapping_add(0x34));
                fl_a = eax; fl_b = 0xA;
                if fl_a == fl_b { pc = 0x565AC6; continue; }
                pc = 0x565ABE;
                continue;
            }
            0x565ABE => {
                fl_a = eax; fl_b = 0x11;
                if fl_a == fl_b { pc = 0x565AC6; continue; }
                pc = 0x565AC3;
                continue;
            }
            0x565AC3 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x565AC6 => {
                eax = edx;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x565ad0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_565ad0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x565AD0, 0);
        let mut pc = 0x565AD0u32;
        loop {
            match pc {
            0x565AD0 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0xC));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0;
                fl_a = 0; fl_b = 0;
                ebx = (ebx & !0xFF) | ((0) & 0xFF);
                fl_a = 0; fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                esi = ebp;
                if (fl_a as i32) >= 0 { pc = 0x565AE6; continue; }
                pc = 0x565AE2;
                continue;
            }
            0x565AE2 => {
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                ebx = (ebx & !0xFF) | ((1) & 0xFF);
                pc = 0x565AE6;
                continue;
            }
            0x565AE6 => {
                { let v = 0xA; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x565AEE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d8786(&mut r) { self.gen_bt.push(0x565AEE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x565AD0, 0x565AEE);
                let addo = ((0x30) & 0xFF);
                edx = (edx & !0xFF) | (((edx & 0xFF).wrapping_add(0x30)) & 0xFF);
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = addo;
                self.m.w8(esi, ((edx & 0xFF)) as u8);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x565AE6; continue; }
                pc = 0x565B00;
                continue;
            }
            0x565B00 => {
                fl_a = (((ebx & 0xFF) & (ebx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x565B0D; continue; }
                pc = 0x565B04;
                continue;
            }
            0x565B04 => {
                self.m.w8(esi, (0x2D) as u8);
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                pc = 0x565B0D;
                continue;
            }
            0x565B0D => {
                eax = edi;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                self.m.w8(esi, (0) as u8);
                esi = eax;
                fl_c = (((esi as i32) >> (1 - 1)) as u32) & 1;
                esi = (((esi as i32) >> (1 & 31)) as u32);
                fl_a = esi; fl_b = 0;
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x565B37; continue; }
                pc = 0x565B1F;
                continue;
            }
            0x565B1F => {
                edx = edi.wrapping_add(ebp.wrapping_mul(1)).wrapping_sub(1);
                pc = 0x565B23;
                continue;
            }
            0x565B23 => {
                ebx = (ebx & !0xFF) | (((self.m.r8(edx) as u32)) & 0xFF);
                eax = (eax & !0xFF) | (((self.m.r8(ecx.wrapping_add(ebp.wrapping_mul(1))) as u32)) & 0xFF);
                self.m.w8(ecx.wrapping_add(ebp.wrapping_mul(1)), ((ebx & 0xFF)) as u8);
                self.m.w8(edx, ((eax & 0xFF)) as u8);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                fl_a = ecx; fl_b = esi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x565B23; continue; }
                pc = 0x565B37;
                continue;
            }
            0x565B37 => {
                eax = edi;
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

    /// WA 0x565b40 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_565b40(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x565B40, 0);
        let mut pc = 0x565B40u32;
        loop {
            match pc {
            0x565B40 => {
                fl_a = self.m.r32(eax.wrapping_add(0x44)); fl_b = 0;
                if fl_a != fl_b { pc = 0x565B4C; continue; }
                pc = 0x565B46;
                continue;
            }
            0x565B46 => {
                self.m.w32(ecx, (1));
                pc = 0x565B4C;
                continue;
            }
            0x565B4C => {
                fl_a = self.m.r32(eax.wrapping_add(0x58)); fl_b = 0;
                if fl_a == fl_b { pc = 0x565B5C; continue; }
                pc = 0x565B52;
                continue;
            }
            0x565B52 => {
                edx = self.m.r32(esp.wrapping_add(0xC));
                self.m.w32(edx, (1));
                pc = 0x565B5C;
                continue;
            }
            0x565B5C => {
                ecx = self.m.r32(eax.wrapping_add(0x5C));
                let addo = 0xFFFFFFFF;
                ecx = ecx.wrapping_add(0xFFFFFFFF);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = 4;
                if fl_a > fl_b { pc = 0x565B8B; continue; }
                pc = 0x565B67;
                continue;
            }
            0x565B67 => {
                pc = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x565B90));
                continue;
            }
            0x565B6E => {
                fl_a = self.m.r32(eax.wrapping_add(0x64)); fl_b = 0;
                if fl_a != fl_b { pc = 0x565B8B; continue; }
                pc = 0x565B74;
                continue;
            }
            0x565B74 => {
                eax = self.m.r32(esp.wrapping_add(4));
                self.m.w32(eax, (1));
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x565B81 => {
                ecx = self.m.r32(esp.wrapping_add(8));
                self.m.w32(ecx, (1));
                pc = 0x565B8B;
                continue;
            }
            0x565B8B => {
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x565bb0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_565bb0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x565BB0, 0);
        let mut pc = 0x565BB0u32;
        loop {
            match pc {
            0x565BB0 => {
                fl_a = self.m.r32(esi.wrapping_add(4)); fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x10));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x10));
                if fl_a != fl_b { pc = 0x565BC6; continue; }
                pc = 0x565BC0;
                continue;
            }
            0x565BC0 => {
                self.m.w32(eax, (1));
                pc = 0x565BC6;
                continue;
            }
            0x565BC6 => {
                ecx = self.m.r32(esp.wrapping_add(0xC));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi.wrapping_add(0xC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x565BD5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_565b40(&mut r) { self.gen_bt.push(0x565BD5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x565BB0, 0x565BD5);
                eax = self.m.r32(esi.wrapping_add(0xB4));
                fl_a = eax; fl_b = 3;
                if fl_a > fl_b { pc = 0x565BF9; continue; }
                pc = 0x565BE0;
                continue;
            }
            0x565BE0 => {
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x565C00));
                continue;
            }
            0x565BE7 => {
                ecx = self.m.r32(esp.wrapping_add(0xC));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi.wrapping_add(0xD0);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x565BF9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_565b40(&mut r) { self.gen_bt.push(0x565BF9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x565BB0, 0x565BF9);
                pc = 0x565BF9;
                continue;
            }
            0x565BF9 => {
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x565c10 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_565c10(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x565C10, 0);
        let mut pc = 0x565C10u32;
        loop {
            match pc {
            0x565C10 => {
                ecx = self.m.r32(esp.wrapping_add(0x10));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(8));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x14));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x14));
                self.m.w32(esi, (0));
                self.m.w32(edx, (0));
                self.m.w32(ebp, (0));
                self.m.w32(ecx, (0));
                ecx = self.m.r32(esp.wrapping_add(0x20));
                self.m.w32(eax, (0));
                self.m.w32(ecx, (0));
                ecx = self.m.r32(esp.wrapping_add(0x28));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0x28));
                self.m.w32(edi, (0));
                self.m.w32(ecx, (0));
                ecx = self.m.r32(ebx.wrapping_add(0x30));
                let addo = 0xFFFFFFFF;
                ecx = ecx.wrapping_add(0xFFFFFFFF);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = 3;
                if fl_a > fl_b { pc = 0x565D18; continue; }
                pc = 0x565C70;
                continue;
            }
            0x565C70 => {
                pc = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x565D20));
                continue;
            }
            0x565C77 => {
                ecx = self.m.r32(ebx.wrapping_add(0x38));
                let addo = 0xFFFFFFFF;
                ecx = ecx.wrapping_add(0xFFFFFFFF);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = 3;
                if fl_a > fl_b { pc = 0x565D18; continue; }
                pc = 0x565C86;
                continue;
            }
            0x565C86 => {
                pc = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x565D30));
                continue;
            }
            0x565C8D => {
                fl_a = self.m.r32(ebx.wrapping_add(0x34)); fl_b = 0;
                if fl_a == fl_b { pc = 0x565C9D; continue; }
                pc = 0x565C93;
                continue;
            }
            0x565C93 => {
                ecx = self.m.r32(esp.wrapping_add(0x2C));
                self.m.w32(ecx, (1));
                pc = 0x565C9D;
                continue;
            }
            0x565C9D => {
                ecx = self.m.r32(ebx.wrapping_add(0x38));
                fl_a = ecx; fl_b = 1;
                ecx = ecx.wrapping_sub(1);
                if fl_a == fl_b { pc = 0x565D18; continue; }
                pc = 0x565CA5;
                continue;
            }
            0x565CA5 => {
                fl_a = ecx; fl_b = 1;
                ecx = ecx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x565D18; continue; }
                pc = 0x565CAA;
                continue;
            }
            0x565CAA => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ebx.wrapping_add(0x3C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x565CB5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_565bb0(&mut r) { self.gen_bt.push(0x565CB5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x565C10, 0x565CB5);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x20);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x565CBC => {
                fl_a = self.m.r32(ebx.wrapping_add(0x4C)); fl_b = 2;
                if fl_a != fl_b { pc = 0x565CCD; continue; }
                pc = 0x565CC2;
                continue;
            }
            0x565CC2 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ebx.wrapping_add(0x50);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x565CCD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_565bb0(&mut r) { self.gen_bt.push(0x565CCD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x565C10, 0x565CCD);
                pc = 0x565CCD;
                continue;
            }
            0x565CCD => {
                edx = self.m.r32(esp.wrapping_add(0x24));
                self.m.w32(edx, (1));
                fl_a = self.m.r32(ebx.wrapping_add(0x44)); fl_b = 0;
                if fl_a == fl_b { pc = 0x565D11; continue; }
                pc = 0x565CDD;
                continue;
            }
            0x565CDD => {
                eax = self.m.r32(esp.wrapping_add(0x20));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(eax, (1));
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x20);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x565CEE => {
                ebx = self.m.r32(ebx.wrapping_add(0x34));
                eax = ebx.wrapping_sub(1);
                fl_a = eax; fl_b = 0x17;
                if fl_a > fl_b { pc = 0x565D18; continue; }
                pc = 0x565CF9;
                continue;
            }
            0x565CF9 => {
                ecx = (self.m.r8(eax.wrapping_add(0x565D48)) as u32);
                pc = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x565D40));
                continue;
            }
            0x565D07 => {
                edx = self.m.r32(esp.wrapping_add(0x24));
                self.m.w32(edx, (1));
                pc = 0x565D11;
                continue;
            }
            0x565D11 => {
                self.m.w32(ebp, (1));
                pc = 0x565D18;
                continue;
            }
            0x565D18 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x20);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x565d60 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_565d60(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x565D60, 0);
        let mut pc = 0x565D60u32;
        loop {
            match pc {
            0x565D60 => {
                edx = ecx;
                edx = edx & 0xFFFF;
                fl_a = edx; fl_b = 0;
                eax = ecx;
                let addo = 0xFFFFFFF2;
                edx = edx.wrapping_add(0xFFFFFFF2);
                fl_a = edx; fl_b = addo;
                eax = eax & 0xFFFF0000;
                fl_a = eax; fl_b = 0;
                fl_a = edx; fl_b = 0xA4;
                if fl_a > fl_b { pc = 0x565F1A; continue; }
                pc = 0x565D7E;
                continue;
            }
            0x565D7E => {
                edx = (self.m.r8(edx.wrapping_add(0x565FEC)) as u32);
                pc = self.m.r32(edx.wrapping_mul(4).wrapping_add(0x565F20));
                continue;
            }
            0x565D8C => {
                ecx = 0x28C;
                eax = eax | ecx;
                fl_a = eax; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x565D94 => {
                ecx = 0x297;
                eax = eax | ecx;
                fl_a = eax; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x565D9C => {
                ecx = 0x27F;
                eax = eax | ecx;
                fl_a = eax; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x565DA4 => {
                ecx = 0x2A3;
                eax = eax | ecx;
                fl_a = eax; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x565DAC => {
                ecx = 0x2A4;
                eax = eax | ecx;
                fl_a = eax; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x565DB4 => {
                ecx = 0x281;
                eax = eax | ecx;
                fl_a = eax; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x565DBC => {
                ecx = 0x274;
                eax = eax | ecx;
                fl_a = eax; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x565DC4 => {
                ecx = 0x275;
                eax = eax | ecx;
                fl_a = eax; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x565DCC => {
                ecx = 0x276;
                eax = eax | ecx;
                fl_a = eax; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x565DD4 => {
                ecx = 0x277;
                eax = eax | ecx;
                fl_a = eax; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x565DDC => {
                ecx = 0x278;
                eax = eax | ecx;
                fl_a = eax; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x565DE4 => {
                ecx = 0x279;
                eax = eax | ecx;
                fl_a = eax; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x565DEC => {
                ecx = 0x27A;
                eax = eax | ecx;
                fl_a = eax; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x565DF4 => {
                ecx = 0x27C;
                eax = eax | ecx;
                fl_a = eax; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x565DFC => {
                ecx = 0x27E;
                eax = eax | ecx;
                fl_a = eax; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x565E04 => {
                ecx = 0x27D;
                eax = eax | ecx;
                fl_a = eax; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x565E0C => {
                ecx = 0x296;
                eax = eax | ecx;
                fl_a = eax; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x565E14 => {
                ecx = 0x294;
                eax = eax | ecx;
                fl_a = eax; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x565E1C => {
                ecx = 0x295;
                eax = eax | ecx;
                fl_a = eax; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x565E24 => {
                ecx = 0x298;
                eax = eax | ecx;
                fl_a = eax; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x565E2C => {
                ecx = 0x28D;
                eax = eax | ecx;
                fl_a = eax; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x565E34 => {
                ecx = 0x283;
                eax = eax | ecx;
                fl_a = eax; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x565E3C => {
                ecx = 0x284;
                eax = eax | ecx;
                fl_a = eax; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x565E44 => {
                ecx = 0x285;
                eax = eax | ecx;
                fl_a = eax; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x565E4C => {
                ecx = 0x282;
                eax = eax | ecx;
                fl_a = eax; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x565E54 => {
                ecx = 0x29F;
                eax = eax | ecx;
                fl_a = eax; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x565E5C => {
                ecx = 0x2A1;
                eax = eax | ecx;
                fl_a = eax; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x565E64 => {
                ecx = 0x2A2;
                eax = eax | ecx;
                fl_a = eax; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x565E6C => {
                ecx = 0x286;
                eax = eax | ecx;
                fl_a = eax; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x565E74 => {
                ecx = 0x2AA;
                eax = eax | ecx;
                fl_a = eax; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x565E7C => {
                ecx = 0x2AB;
                eax = eax | ecx;
                fl_a = eax; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x565E84 => {
                ecx = 0x2A5;
                eax = eax | ecx;
                fl_a = eax; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x565E8C => {
                ecx = 0x2A6;
                eax = eax | ecx;
                fl_a = eax; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x565E94 => {
                ecx = 0x2A7;
                eax = eax | ecx;
                fl_a = eax; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x565E9C => {
                ecx = 0x2A8;
                eax = eax | ecx;
                fl_a = eax; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x565EA4 => {
                ecx = 0x287;
                eax = eax | ecx;
                fl_a = eax; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x565EAC => {
                ecx = 0x2A0;
                eax = eax | ecx;
                fl_a = eax; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x565EB4 => {
                ecx = 0x288;
                eax = eax | ecx;
                fl_a = eax; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x565EBC => {
                ecx = 0x289;
                eax = eax | ecx;
                fl_a = eax; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x565EC4 => {
                ecx = 0x28A;
                eax = eax | ecx;
                fl_a = eax; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x565ECC => {
                ecx = 0x29D;
                eax = eax | ecx;
                fl_a = eax; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x565ED4 => {
                ecx = 0x29E;
                eax = eax | ecx;
                fl_a = eax; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x565EDC => {
                ecx = 0x2A9;
                eax = eax | ecx;
                fl_a = eax; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x565EE4 => {
                ecx = 0x2AC;
                eax = eax | ecx;
                fl_a = eax; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x565EEC => {
                ecx = 0x292;
                eax = eax | ecx;
                fl_a = eax; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x565EF4 => {
                ecx = 0x28E;
                eax = eax | ecx;
                fl_a = eax; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x565EFC => {
                ecx = 0x28F;
                eax = eax | ecx;
                fl_a = eax; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x565F04 => {
                ecx = 0x28B;
                eax = eax | ecx;
                fl_a = eax; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x565F0C => {
                ecx = 0x290;
                eax = eax | ecx;
                fl_a = eax; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x565F14 => {
                let addo = 0x1EA;
                ecx = ecx.wrapping_add(0x1EA);
                fl_a = ecx; fl_b = addo;
                pc = 0x565F1A;
                continue;
            }
            0x565F1A => {
                eax = eax | ecx;
                fl_a = eax; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5660a0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5660a0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5660A0, 0);
        let mut pc = 0x5660A0u32;
        loop {
            match pc {
            0x5660A0 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5660A8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_522f60(&mut r) { self.gen_bt.push(0x5660A8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5660A0, 0x5660A8);
                fl_a = (((self.m.r8(esp.wrapping_add(8)) as u32) & 1) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5660B8; continue; }
                pc = 0x5660AF;
                continue;
            }
            0x5660AF => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5660B5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x5660B5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5660A0, 0x5660B5);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x5660B8;
                continue;
            }
            0x5660B8 => {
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

    /// WA 0x5660c0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5660c0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5660C0, 0);
        let mut pc = 0x5660C0u32;
        loop {
            match pc {
            0x5660C0 => {
                eax = 1;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5660d0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5660d0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5660D0, 0);
        let mut pc = 0x5660D0u32;
        loop {
            match pc {
            0x5660D0 => {
                esp = esp.wrapping_add(0x18);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5660e0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5660e0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5660E0, 0);
        let mut pc = 0x5660E0u32;
        loop {
            match pc {
            0x5660E0 => {
                eax = 1;
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5660f0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5660f0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5660F0, 0);
        let mut pc = 0x5660F0u32;
        loop {
            match pc {
            0x5660F0 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                ecx = self.m.r32(esp.wrapping_add(8));
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x14));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x566101);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x566101); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5660F0, 0x566101);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x566114; continue; }
                pc = 0x566105;
                continue;
            }
            0x566105 => {
                ecx = self.m.r32(esp.wrapping_add(0xC));
                edx = self.m.r32(esi);
                edx = self.m.r32(edx.wrapping_add(0x60));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x566114);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x566114); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5660F0, 0x566114);
                pc = 0x566114;
                continue;
            }
            0x566114 => {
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

    /// WA 0x566120 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_566120(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x566120, 0);
        let mut pc = 0x566120u32;
        loop {
            match pc {
            0x566120 => {
                edx = self.m.r32(esp.wrapping_add(4));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = (self.m.r16(edx.wrapping_add(0x606)) as u32);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = (((edi & 0xFFFF)) & 0xFFFF);
                ebx = 0x100;
                self.m.w16(edx.wrapping_add(0x70A), ((edi & 0xFFFF)) as u16);
                if (fl_a as u16 as i16) <= (fl_b as u16 as i16) { pc = 0x566180; continue; }
                pc = 0x566141;
                continue;
            }
            0x566141 => {
                eax = (self.m.r8(edx.wrapping_add(0x608)) as u32);
                self.m.w16(edx.wrapping_add(0x70A), (1) as u16);
                pc = 0x566151;
                continue;
            }
            0x566151 => {
                fl_a = eax; fl_b = ebx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x566157; continue; }
                pc = 0x566155;
                continue;
            }
            0x566155 => {
                ebx = eax;
                pc = 0x566157;
                continue;
            }
            0x566157 => {
                fl_a = eax; fl_b = edi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x56615D; continue; }
                pc = 0x56615B;
                continue;
            }
            0x56615B => {
                edi = eax;
                pc = 0x56615D;
                continue;
            }
            0x56615D => {
                ecx = (self.m.r16(edx.wrapping_add(0x70A)) as u32);
                fl_a = (((ecx & 0xFFFF)) & 0xFFFF); fl_b = (((esi & 0xFFFF)) & 0xFFFF);
                if (fl_a as u16 as i16) >= (fl_b as u16 as i16) { pc = 0x566180; continue; }
                pc = 0x566169;
                continue;
            }
            0x566169 => {
                eax = (((ecx & 0xFFFF) as u16 as i16 as i32) as u32);
                eax = (self.m.r8(eax.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x608)) as u32);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                self.m.w16(edx.wrapping_add(0x70A), ((ecx & 0xFFFF)) as u16);
                pc = 0x566151;
                continue;
            }
            0x566180 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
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

    /// WA 0x566190 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_566190(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x566190, 0);
        let mut pc = 0x566190u32;
        loop {
            match pc {
            0x566190 => {
                esp = esp.wrapping_add(0x1C);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5661a0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5661a0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5661A0, 0);
        let mut pc = 0x5661A0u32;
        loop {
            match pc {
            0x5661A0 => {
                eax = self.m.r32(esp.wrapping_add(4));
                ecx = self.m.r32(esp.wrapping_add(8));
                self.m.w32(eax, (0));
                self.m.w32(ecx, (0));
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5661c0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5661c0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5661C0, 0);
        let mut pc = 0x5661C0u32;
        loop {
            match pc {
            0x5661C0 => {
                fl_a = (((self.m.r8(esp.wrapping_add(4)) as u32) & 1) & 0xFF); fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                self.m.w32(esi, (0x66A198));
                if fl_a == 0 { pc = 0x5661D9; continue; }
                pc = 0x5661D0;
                continue;
            }
            0x5661D0 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5661D6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x5661D6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5661C0, 0x5661D6);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x5661D9;
                continue;
            }
            0x5661D9 => {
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

    /// WA 0x5661e0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5661e0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5661E0, 0);
        let mut pc = 0x5661E0u32;
        loop {
            match pc {
            0x5661E0 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                eax = self.m.r32(esi.wrapping_add(8));
                self.m.w32(esi, (0x66A1C0));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5661F1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_566640(&mut r) { self.gen_bt.push(0x5661F1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5661E0, 0x5661F1);
                fl_a = (((self.m.r8(esp.wrapping_add(8)) as u32) & 1) & 0xFF); fl_b = 0;
                self.m.w32(esi, (0x66A198));
                if fl_a == 0 { pc = 0x566207; continue; }
                pc = 0x5661FE;
                continue;
            }
            0x5661FE => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x566204);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x566204); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5661E0, 0x566204);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x566207;
                continue;
            }
            0x566207 => {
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

    /// WA 0x566210 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_566210(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x566210, 0);
        let mut pc = 0x566210u32;
        loop {
            match pc {
            0x566210 => {
                edx = self.m.r32(ecx.wrapping_add(8));
                fl_a = edx & edx; fl_b = 0;
                if fl_a != 0 { pc = 0x56621A; continue; }
                pc = 0x566217;
                continue;
            }
            0x566217 => {
                eax = (eax & !0xFF) | ((0) & 0xFF);
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x56621A => {
                eax = self.m.r32(ecx.wrapping_add(4));
                fl_a = eax; fl_b = 0xF;
                if fl_a > fl_b { pc = 0x566217; continue; }
                pc = 0x566222;
                continue;
            }
            0x566222 => {
                fl_c = ((eax as u64) >> (32 - 4)) as u32 & 1;
                eax = eax.wrapping_shl(4 & 31);
                fl_a = eax; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_a = self.m.r32(eax.wrapping_add(0xC)); fl_b = 0;
                if fl_a == fl_b { pc = 0x566217; continue; }
                pc = 0x56622D;
                continue;
            }
            0x56622D => {
                ecx = self.m.r32(eax.wrapping_add(0x18));
                fl_a = ecx; fl_b = self.m.r32(eax.wrapping_add(0x14));
                eax = (eax & !0xFF) | ((((fl_a as i32) < (fl_b as i32)) as u32) & 0xFF);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x566240 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_566240(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x566240, 0);
        let mut pc = 0x566240u32;
        loop {
            match pc {
            0x566240 => {
                edx = self.m.r32(ecx.wrapping_add(8));
                fl_a = edx & edx; fl_b = 0;
                if fl_a != 0 { pc = 0x56624A; continue; }
                pc = 0x566247;
                continue;
            }
            0x566247 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x56624A => {
                eax = self.m.r32(ecx.wrapping_add(4));
                fl_a = eax; fl_b = 0xF;
                if fl_a > fl_b { pc = 0x566247; continue; }
                pc = 0x566252;
                continue;
            }
            0x566252 => {
                fl_c = ((eax as u64) >> (32 - 4)) as u32 & 1;
                eax = eax.wrapping_shl(4 & 31);
                fl_a = eax; fl_b = 0;
                fl_a = self.m.r32(eax.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0xC)); fl_b = 0;
                ecx = eax.wrapping_add(edx.wrapping_mul(1));
                if fl_a == fl_b { pc = 0x566247; continue; }
                pc = 0x56625F;
                continue;
            }
            0x56625F => {
                eax = self.m.r32(ecx.wrapping_add(0x18));
                fl_a = eax; fl_b = self.m.r32(ecx.wrapping_add(0x10));
                eax = eax.wrapping_sub(self.m.r32(ecx.wrapping_add(0x10)));
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x566270 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_566270(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x566270, 0);
        let mut pc = 0x566270u32;
        loop {
            match pc {
            0x566270 => {
                edx = self.m.r32(ecx.wrapping_add(8));
                fl_a = edx & edx; fl_b = 0;
                if fl_a != 0 { pc = 0x56627C; continue; }
                pc = 0x566277;
                continue;
            }
            0x566277 => {
                eax = (eax & !0xFF) | ((0) & 0xFF);
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x56627C => {
                eax = self.m.r32(ecx.wrapping_add(4));
                fl_a = eax; fl_b = 0xF;
                if fl_a > fl_b { pc = 0x566277; continue; }
                pc = 0x566284;
                continue;
            }
            0x566284 => {
                fl_c = ((eax as u64) >> (32 - 4)) as u32 & 1;
                eax = eax.wrapping_shl(4 & 31);
                fl_a = eax; fl_b = 0;
                fl_a = self.m.r32(eax.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0xC)); fl_b = 0;
                ecx = eax.wrapping_add(edx.wrapping_mul(1));
                if fl_a == fl_b { pc = 0x566277; continue; }
                pc = 0x566291;
                continue;
            }
            0x566291 => {
                edx = self.m.r32(ecx.wrapping_add(0x10));
                eax = self.m.r32(esp.wrapping_add(4));
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = edx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5662A0; continue; }
                pc = 0x56629E;
                continue;
            }
            0x56629E => {
                eax = edx;
                pc = 0x5662A0;
                continue;
            }
            0x5662A0 => {
                edx = self.m.r32(ecx.wrapping_add(0x14));
                fl_a = eax; fl_b = edx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5662A9; continue; }
                pc = 0x5662A7;
                continue;
            }
            0x5662A7 => {
                eax = edx;
                pc = 0x5662A9;
                continue;
            }
            0x5662A9 => {
                self.m.w32(ecx.wrapping_add(0x18), (eax));
                eax = (eax & !0xFF) | ((1) & 0xFF);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5662c0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5662c0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5662C0, 0);
        let mut pc = 0x5662C0u32;
        loop {
            match pc {
            0x5662C0 => {
                edx = self.m.r32(ecx.wrapping_add(8));
                fl_a = edx & edx; fl_b = 0;
                if fl_a != 0 { pc = 0x5662CB; continue; }
                pc = 0x5662C7;
                continue;
            }
            0x5662C7 => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5662CB => {
                eax = self.m.r32(ecx.wrapping_add(4));
                fl_a = eax; fl_b = 0xF;
                if fl_a > fl_b { pc = 0x5662E0; continue; }
                pc = 0x5662D3;
                continue;
            }
            0x5662D3 => {
                fl_c = ((eax as u64) >> (32 - 4)) as u32 & 1;
                eax = eax.wrapping_shl(4 & 31);
                fl_a = eax; fl_b = 0;
                fl_a = self.m.r32(eax.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0xC)); fl_b = 0;
                ecx = eax.wrapping_add(edx.wrapping_mul(1));
                if fl_a != fl_b { pc = 0x5662E3; continue; }
                pc = 0x5662E0;
                continue;
            }
            0x5662E0 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5662E3 => {
                eax = self.m.r32(ecx.wrapping_add(0x14));
                fl_a = eax; fl_b = self.m.r32(ecx.wrapping_add(0x10));
                eax = eax.wrapping_sub(self.m.r32(ecx.wrapping_add(0x10)));
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5662f0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5662f0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5662F0, 0);
        let mut pc = 0x5662F0u32;
        loop {
            match pc {
            0x5662F0 => {
                eax = self.m.r32(ecx.wrapping_add(8));
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5662FA; continue; }
                pc = 0x5662F7;
                continue;
            }
            0x5662F7 => {
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5662FA => {
                edx = self.m.r32(esp.wrapping_add(8));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(8));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ecx.wrapping_add(4));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56630D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_566760(&mut r) { self.gen_bt.push(0x56630D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5662F0, 0x56630D);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x566310 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_566310(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x566310, 0);
        let mut pc = 0x566310u32;
        loop {
            match pc {
            0x566310 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x566318);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_566330(&mut r) { self.gen_bt.push(0x566318); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x566310, 0x566318);
                fl_a = (((self.m.r8(esp.wrapping_add(8)) as u32) & 1) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x566328; continue; }
                pc = 0x56631F;
                continue;
            }
            0x56631F => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x566325);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x566325); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x566310, 0x566325);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x566328;
                continue;
            }
            0x566328 => {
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

    /// WA 0x566330 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_566330(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x566330, 0);
        let mut pc = 0x566330u32;
        loop {
            match pc {
            0x566330 => {
                fl_a = self.m.r32(ecx.wrapping_add(0x194)); fl_b = 0;
                self.m.w32(ecx, (0x66A1B0));
                if fl_a == fl_b { pc = 0x566386; continue; }
                pc = 0x56633F;
                continue;
            }
            0x56633F => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ecx.wrapping_add(0x190)); fl_b = edx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x566376; continue; }
                pc = 0x566349;
                continue;
            }
            0x566349 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx.wrapping_add(0x14C);
                pc = 0x566350;
                continue;
            }
            0x566350 => {
                eax = self.m.r32(esi);
                fl_c = ((eax as u64) >> (32 - 4)) as u32 & 1;
                eax = eax.wrapping_shl(4 & 31);
                fl_a = eax; fl_b = 0;
                eax = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0xC));
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                self.m.w32(eax.wrapping_add(8), (0));
                self.m.w32(eax.wrapping_add(4), (0xFFFFFFFF));
                let addo = 4;
                esi = esi.wrapping_add(4);
                fl_a = esi; fl_b = addo;
                fl_a = edx; fl_b = self.m.r32(ecx.wrapping_add(0x190));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x566350; continue; }
                pc = 0x566375;
                continue;
            }
            0x566375 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x566376;
                continue;
            }
            0x566376 => {
                fl_a = self.m.r32(ecx.wrapping_add(8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x566386; continue; }
                pc = 0x56637C;
                continue;
            }
            0x56637C => {
                ecx = self.m.r32(ecx.wrapping_add(4));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x566385);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x566385); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x566330, 0x566385);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x566386;
                continue;
            }
            0x566386 => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x566390 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_566390(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x566390, 0);
        let mut pc = 0x566390u32;
        loop {
            match pc {
            0x566390 => {
                edx = (edx & !0xFF) | (((self.m.r8(0x8ACF58) as u32)) & 0xFF);
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((edx & 0xFF) & (edx & 0xFF)) & 0xFF); fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = 0x8ACF58;
                if fl_a == 0 { pc = 0x5663D4; continue; }
                pc = 0x5663A2;
                continue;
            }
            0x5663A2 => {
                ecx = eax;
                fl_c = (((ecx as i32) >> (9 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (9 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                ecx = ecx & 1;
                fl_a = ecx; fl_b = 0;
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                ecx = ecx | eax;
                fl_a = ecx; fl_b = 0;
                edx = (edx & 0xFF);
                ecx = ecx & 0x3FF;
                fl_a = ecx; fl_b = 0;
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                ecx = ecx & 0x800003FF;
                fl_a = ecx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x5663CC; continue; }
                pc = 0x5663C4;
                continue;
            }
            0x5663C4 => {
                ecx = ecx.wrapping_sub(1);
                fl_a = ecx; fl_b = 0;
                ecx = ecx | 0xFFFFFC00;
                fl_a = ecx; fl_b = 0;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = 0;
                pc = 0x5663CC;
                continue;
            }
            0x5663CC => {
                edx = (edx & !0xFF) | (((self.m.r8(esi) as u32)) & 0xFF);
                fl_a = (((edx & 0xFF) & (edx & 0xFF)) & 0xFF); fl_b = 0;
                eax = ecx;
                if fl_a != 0 { pc = 0x5663A2; continue; }
                pc = 0x5663D4;
                continue;
            }
            0x5663D4 => {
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

    /// WA 0x5663e0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5663e0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5663E0, 0);
        let mut pc = 0x5663E0u32;
        loop {
            match pc {
            0x5663E0 => {
                fl_a = esp; fl_b = 0xC;
                esp = esp.wrapping_sub(0xC);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5663EB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5665f0(&mut r) { self.gen_bt.push(0x5663EB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5663E0, 0x5663EB);
                eax = self.m.r32(esi);
                edx = self.m.r32(eax);
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x10);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5663FA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5663FA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5663E0, 0x5663FA);
                fl_a = eax; fl_b = 4;
                if fl_a == fl_b { pc = 0x566406; continue; }
                pc = 0x5663FF;
                continue;
            }
            0x5663FF => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x566406 => {
                fl_a = self.m.r32(esp.wrapping_add(0xC)); fl_b = 0x1A524944;
                if fl_a != fl_b { pc = 0x5663FF; continue; }
                pc = 0x566410;
                continue;
            }
            0x566410 => {
                eax = self.m.r32(esi);
                edx = self.m.r32(eax);
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0xC);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56641F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56641F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5663E0, 0x56641F);
                fl_a = eax; fl_b = 4;
                if fl_a != fl_b { pc = 0x5663FF; continue; }
                pc = 0x566424;
                continue;
            }
            0x566424 => {
                eax = self.m.r32(esi);
                edx = self.m.r32(eax);
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(8);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x566433);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x566433); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5663E0, 0x566433);
                fl_a = eax; fl_b = 4;
                if fl_a != fl_b { pc = 0x5663FF; continue; }
                pc = 0x566438;
                continue;
            }
            0x566438 => {
                ecx = self.m.r32(esp.wrapping_add(4));
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(8));
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56644A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56644A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5663E0, 0x56644A);
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(esi.wrapping_add(4), (eax));
                if fl_a != 0 { pc = 0x5664B8; continue; }
                pc = 0x566451;
                continue;
            }
            0x566451 => {
                ecx = self.m.r32(esp.wrapping_add(8));
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(4));
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x566462);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x566462); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5663E0, 0x566462);
                edi = self.m.r32(esp.wrapping_add(0xC));
                fl_a = edi; fl_b = self.m.r32(esp.wrapping_add(8));
                edi = edi.wrapping_sub(self.m.r32(esp.wrapping_add(8)));
                fl_a = edi; fl_b = 4;
                edi = edi.wrapping_sub(4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x566472);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53e910(&mut r) { self.gen_bt.push(0x566472); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5663E0, 0x566472);
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(esi.wrapping_add(4), (eax));
                if fl_a == 0 { pc = 0x5664A9; continue; }
                pc = 0x566479;
                continue;
            }
            0x566479 => {
                ecx = self.m.r32(esp.wrapping_add(0xC));
                fl_a = ecx; fl_b = self.m.r32(esp.wrapping_add(8));
                ecx = ecx.wrapping_sub(self.m.r32(esp.wrapping_add(8)));
                edx = self.m.r32(esi);
                edx = self.m.r32(edx);
                fl_a = ecx; fl_b = 4;
                ecx = ecx.wrapping_sub(4);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56648E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56648E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5663E0, 0x56648E);
                ecx = self.m.r32(esp.wrapping_add(0xC));
                fl_a = ecx; fl_b = self.m.r32(esp.wrapping_add(8));
                ecx = ecx.wrapping_sub(self.m.r32(esp.wrapping_add(8)));
                fl_a = ecx; fl_b = 4;
                ecx = ecx.wrapping_sub(4);
                fl_a = eax; fl_b = ecx;
                if fl_a == fl_b { pc = 0x5664B1; continue; }
                pc = 0x56649D;
                continue;
            }
            0x56649D => {
                edx = self.m.r32(esi.wrapping_add(4));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5664A6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x5664A6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5663E0, 0x5664A6);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x5664A9;
                continue;
            }
            0x5664A9 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5664B1 => {
                self.m.w32(esi.wrapping_add(8), (1));
                pc = 0x5664B8;
                continue;
            }
            0x5664B8 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5664C0;
                continue;
            }
            0x5664C0 => {
                eax = self.m.r32(esi.wrapping_add(4));
                ecx = self.m.r32(edx.wrapping_add(eax.wrapping_mul(1)));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x5664F5; continue; }
                pc = 0x5664CA;
                continue;
            }
            0x5664CA => {
                ecx = ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(4);
                self.m.w32(edx.wrapping_add(eax.wrapping_mul(1)), (ecx));
                eax = self.m.r32(esi.wrapping_add(4));
                eax = self.m.r32(edx.wrapping_add(eax.wrapping_mul(1)));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5664F5; continue; }
                pc = 0x5664DB;
                continue;
            }
            0x5664DB => {
                pc = 0x5664E0;
                continue;
            }
            0x5664E0 => {
                ecx = self.m.r32(eax);
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x5664EF; continue; }
                pc = 0x5664E6;
                continue;
            }
            0x5664E6 => {
                edi = self.m.r32(esi.wrapping_add(4));
                ecx = ecx.wrapping_add(edi.wrapping_mul(1)).wrapping_sub(4);
                self.m.w32(eax, (ecx));
                pc = 0x5664EF;
                continue;
            }
            0x5664EF => {
                eax = self.m.r32(eax);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5664E0; continue; }
                pc = 0x5664F5;
                continue;
            }
            0x5664F5 => {
                let addo = 4;
                edx = edx.wrapping_add(4);
                fl_a = edx; fl_b = addo;
                fl_a = edx; fl_b = 0x1000;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5664C0; continue; }
                pc = 0x566500;
                continue;
            }
            0x566500 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(esi.wrapping_add(0x194), (1));
                eax = 1;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

    /// WA 0x566520 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_566520(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x566520, 0);
        let mut pc = 0x566520u32;
        loop {
            match pc {
            0x566520 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0xC));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                pc = 0x566530;
                continue;
            }
            0x566530 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x100; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x8ACF58; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x566540);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d147c(&mut r) { self.gen_bt.push(0x566540); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x566520, 0x566540);
                { let v = 0x7C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x8ACF58; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56654C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d47b0(&mut r) { self.gen_bt.push(0x56654C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x566520, 0x56654C);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x566561; continue; }
                pc = 0x566555;
                continue;
            }
            0x566555 => {
                self.m.w8(eax, (0) as u8);
                fl_a = eax; fl_b = 0x8ACF58;
                eax = eax.wrapping_sub(0x8ACF58);
                edi = eax.wrapping_add(esi.wrapping_mul(1)).wrapping_add(1);
                pc = 0x566561;
                continue;
            }
            0x566561 => {
                fl_a = (((self.m.r8(0x8ACF58) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                ecx = 0x8ACF58;
                if fl_a == fl_b { pc = 0x566586; continue; }
                pc = 0x56656F;
                continue;
            }
            0x56656F => {
                pc = 0x566570;
                continue;
            }
            0x566570 => {
                eax = (eax & !0xFF) | (((self.m.r8(ecx) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((0x41) & 0xFF);
                if (fl_a as u8 as i8) < (fl_b as u8 as i8) { pc = 0x56657E; continue; }
                pc = 0x566576;
                continue;
            }
            0x566576 => {
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((0x5A) & 0xFF);
                if (fl_a as u8 as i8) > (fl_b as u8 as i8) { pc = 0x56657E; continue; }
                pc = 0x56657A;
                continue;
            }
            0x56657A => {
                let addo = ((0x20) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF).wrapping_add(0x20)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = addo;
                self.m.w8(ecx, ((eax & 0xFF)) as u8);
                pc = 0x56657E;
                continue;
            }
            0x56657E => {
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = (((self.m.r8(ecx) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x566570; continue; }
                pc = 0x566586;
                continue;
            }
            0x566586 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56658B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_566390(&mut r) { self.gen_bt.push(0x56658B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x566520, 0x56658B);
                ecx = self.m.r32(ebp.wrapping_add(4));
                eax = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(4)));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5665CF; continue; }
                pc = 0x566595;
                continue;
            }
            0x566595 => {
                edx = 0x8ACF58;
                ecx = eax.wrapping_add(0xC);
                pc = 0x5665A0;
                continue;
            }
            0x5665A0 => {
                ebx = (ebx & !0xFF) | (((self.m.r8(ecx) as u32)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = (((self.m.r8(edx) as u32)) & 0xFF);
                if fl_a != fl_b { pc = 0x5665C0; continue; }
                pc = 0x5665A6;
                continue;
            }
            0x5665A6 => {
                fl_a = (((ebx & 0xFF) & (ebx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5665BC; continue; }
                pc = 0x5665AA;
                continue;
            }
            0x5665AA => {
                ebx = (ebx & !0xFF) | (((self.m.r8(ecx.wrapping_add(1)) as u32)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = (((self.m.r8(edx.wrapping_add(1)) as u32)) & 0xFF);
                if fl_a != fl_b { pc = 0x5665C0; continue; }
                pc = 0x5665B2;
                continue;
            }
            0x5665B2 => {
                let addo = 2;
                ecx = ecx.wrapping_add(2);
                fl_a = ecx; fl_b = addo;
                let addo = 2;
                edx = edx.wrapping_add(2);
                fl_a = edx; fl_b = addo;
                fl_a = (((ebx & 0xFF) & (ebx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5665A0; continue; }
                pc = 0x5665BC;
                continue;
            }
            0x5665BC => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5665C5;
                continue;
            }
            0x5665C0 => {
                ecx = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                { let c = (fl_a < fl_b) as u32; let a = ecx; let b = 0xFFFFFFFF; fl_a = a; fl_b = b; fl_c = c; }
                ecx = fl_a.wrapping_sub(fl_b).wrapping_sub(fl_c);
                pc = 0x5665C5;
                continue;
            }
            0x5665C5 => {
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x5665DC; continue; }
                pc = 0x5665C9;
                continue;
            }
            0x5665C9 => {
                eax = self.m.r32(eax);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x566595; continue; }
                pc = 0x5665CF;
                continue;
            }
            0x5665CF => {
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x5665DA; continue; }
                pc = 0x5665D3;
                continue;
            }
            0x5665D3 => {
                esi = edi;
                pc = 0x566530;
                continue;
            }
            0x5665DA => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5665DC;
                continue;
            }
            0x5665DC => {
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

    /// WA 0x5665f0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5665f0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5665F0, 0);
        let mut pc = 0x5665F0u32;
        loop {
            match pc {
            0x5665F0 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esi.wrapping_add(4), (edi));
                self.m.w32(esi.wrapping_add(8), (edi));
                self.m.w32(esi.wrapping_add(0x194), (edi));
                eax = 0;
                fl_a = 0; fl_b = 0;
                ecx = esi.wrapping_add(0x10C);
                edx = esi.wrapping_add(0xC);
                pc = 0x566610;
                continue;
            }
            0x566610 => {
                self.m.w32(edx, (edi));
                self.m.w32(ecx, (eax));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                let addo = 0x10;
                edx = edx.wrapping_add(0x10);
                fl_a = edx; fl_b = addo;
                fl_a = eax; fl_b = 0x10;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x566610; continue; }
                pc = 0x566622;
                continue;
            }
            0x566622 => {
                self.m.w32(esi.wrapping_add(0x190), (edi));
                self.m.w32(esi.wrapping_add(0x18C), (0x10));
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

    /// WA 0x566640 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_566640(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x566640, 0);
        let mut pc = 0x566640u32;
        loop {
            match pc {
            0x566640 => {
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x566647; continue; }
                pc = 0x566644;
                continue;
            }
            0x566644 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x566647 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ecx.wrapping_add(4));
                fl_a = esi; fl_b = 0xF;
                if fl_a > fl_b { pc = 0x566661; continue; }
                pc = 0x566651;
                continue;
            }
            0x566651 => {
                ecx = esi;
                fl_c = ((ecx as u64) >> (32 - 4)) as u32 & 1;
                ecx = ecx.wrapping_shl(4 & 31);
                fl_a = ecx; fl_b = 0;
                fl_a = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0xC)); fl_b = 0;
                ebx = ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0xC);
                if fl_a != fl_b { pc = 0x566666; continue; }
                pc = 0x566661;
                continue;
            }
            0x566661 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x566666 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(eax.wrapping_add(0x190));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edi & edi; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x56668E; continue; }
                pc = 0x566673;
                continue;
            }
            0x566673 => {
                edx = eax.wrapping_add(0x14C);
                pc = 0x566680;
                continue;
            }
            0x566680 => {
                fl_a = self.m.r32(edx); fl_b = esi;
                if fl_a == fl_b { pc = 0x566694; continue; }
                pc = 0x566684;
                continue;
            }
            0x566684 => {
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 4;
                edx = edx.wrapping_add(4);
                fl_a = edx; fl_b = addo;
                fl_a = ecx; fl_b = edi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x566680; continue; }
                pc = 0x56668E;
                continue;
            }
            0x56668E => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x566694 => {
                edx = edi.wrapping_sub(1);
                self.m.w32(eax.wrapping_add(0x190), (edx));
                edx = self.m.r32(eax.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x14C));
                self.m.w32(eax.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0x14C), (edx));
                ecx = self.m.r32(eax.wrapping_add(0x18C));
                self.m.w32(eax.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0x10C), (esi));
                let addo = 1;
                { let v = (self.m.r32(eax.wrapping_add(0x18C)).wrapping_add(1)); self.m.w32(eax.wrapping_add(0x18C), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x18C)); fl_b = addo;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ebx, (0));
                eax = 1;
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

    /// WA 0x5666d0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5666d0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5666D0, 0);
        let mut pc = 0x5666D0u32;
        loop {
            match pc {
            0x5666D0 => {
                fl_a = self.m.r32(esi.wrapping_add(0x18C)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5666DE; continue; }
                pc = 0x5666D9;
                continue;
            }
            0x5666D9 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5666DE => {
                eax = self.m.r32(esp.wrapping_add(4));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5666E9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_566520(&mut r) { self.gen_bt.push(0x5666E9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5666D0, 0x5666E9);
                ebx = eax;
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a != 0 { pc = 0x5666F3; continue; }
                pc = 0x5666EF;
                continue;
            }
            0x5666EF => {
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5666F3 => {
                let addo = 0xFFFFFFFF;
                { let v = (self.m.r32(esi.wrapping_add(0x18C)).wrapping_add(0xFFFFFFFF)); self.m.w32(esi.wrapping_add(0x18C), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x18C)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0x18C));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esi.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x10C));
                eax = self.m.r32(esi.wrapping_add(0x190));
                self.m.w32(esi.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x14C), (edi));
                let addo = 1;
                { let v = (self.m.r32(esi.wrapping_add(0x190)).wrapping_add(1)); self.m.w32(esi.wrapping_add(0x190), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x190)); fl_b = addo;
                { let v = 0xC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x566723);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ab8(&mut r) { self.gen_bt.push(0x566723); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5666D0, 0x566723);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x566738; continue; }
                pc = 0x56672A;
                continue;
            }
            0x56672A => {
                self.m.w32(eax, (0x66A1C0));
                self.m.w32(eax.wrapping_add(8), (esi));
                self.m.w32(eax.wrapping_add(4), (edi));
                pc = 0x56673A;
                continue;
            }
            0x566738 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x56673A;
                continue;
            }
            0x56673A => {
                fl_c = ((edi as u64) >> (32 - 4)) as u32 & 1;
                edi = edi.wrapping_shl(4 & 31);
                fl_a = edi; fl_b = 0;
                ecx = edi.wrapping_add(esi.wrapping_mul(1));
                self.m.w32(ecx.wrapping_add(0xC), (eax));
                edx = self.m.r32(ebx.wrapping_add(4));
                self.m.w32(ecx.wrapping_add(0x10), (edx));
                edx = self.m.r32(ebx.wrapping_add(8));
                let addo = self.m.r32(ebx.wrapping_add(4));
                edx = edx.wrapping_add(self.m.r32(ebx.wrapping_add(4)));
                fl_a = edx; fl_b = addo;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ecx.wrapping_add(0x14), (edx));
                edx = self.m.r32(ebx.wrapping_add(4));
                self.m.w32(ecx.wrapping_add(0x18), (edx));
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

    /// WA 0x566760 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_566760(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x566760, 0);
        let mut pc = 0x566760u32;
        loop {
            match pc {
            0x566760 => {
                fl_a = eax; fl_b = 0xF;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(8));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a > fl_b { pc = 0x566778; continue; }
                pc = 0x56676B;
                continue;
            }
            0x56676B => {
                fl_c = ((eax as u64) >> (32 - 4)) as u32 & 1;
                eax = eax.wrapping_shl(4 & 31);
                fl_a = eax; fl_b = 0;
                fl_a = self.m.r32(eax.wrapping_add(ebx.wrapping_mul(1)).wrapping_add(0xC)); fl_b = 0;
                esi = eax.wrapping_add(ebx.wrapping_mul(1));
                if fl_a != fl_b { pc = 0x56677F; continue; }
                pc = 0x566778;
                continue;
            }
            0x566778 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x56677F => {
                ecx = self.m.r32(esi.wrapping_add(0x18));
                eax = self.m.r32(esp.wrapping_add(0x14));
                edx = self.m.r32(esi.wrapping_add(0x14));
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = edx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x566791; continue; }
                pc = 0x56678F;
                continue;
            }
            0x56678F => {
                eax = edx;
                pc = 0x566791;
                continue;
            }
            0x566791 => {
                edx = self.m.r32(ebx);
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                eax = self.m.r32(edx.wrapping_add(4));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5667A0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5667A0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x566760, 0x5667A0);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5667BA; continue; }
                pc = 0x5667A4;
                continue;
            }
            0x5667A4 => {
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x5667BA; continue; }
                pc = 0x5667A8;
                continue;
            }
            0x5667A8 => {
                edx = self.m.r32(ebx);
                eax = self.m.r32(esp.wrapping_add(0x14));
                edx = self.m.r32(edx);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5667B6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5667B6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x566760, 0x5667B6);
                fl_a = eax; fl_b = edi;
                if fl_a == fl_b { pc = 0x5667C2; continue; }
                pc = 0x5667BA;
                continue;
            }
            0x5667BA => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5667C2 => {
                let addo = edi;
                { let v = (self.m.r32(esi.wrapping_add(0x18)).wrapping_add(edi)); self.m.w32(esi.wrapping_add(0x18), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x18)); fl_b = addo;
                eax = edi;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5667d0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5667d0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5667D0, 0);
        let mut pc = 0x5667D0u32;
        loop {
            match pc {
            0x5667D0 => {
                eax = self.m.r32(eax.wrapping_add(0x4A4C));
                edx = self.m.r32(eax.wrapping_add(0x34));
                ecx = self.m.r32(eax.wrapping_add(0x2C));
                ecx = self.m.r32(ecx.wrapping_add(0x528));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(eax.wrapping_add(0xDC));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x10));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x10));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5667FB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb9d0(&mut r) { self.gen_bt.push(0x5667FB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5667D0, 0x5667FB);
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                eax = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x566810 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_566810(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x566810, 0);
        let mut pc = 0x566810u32;
        loop {
            match pc {
            0x566810 => {
                eax = self.m.r32(esp.wrapping_add(8));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(8));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x14));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (eax));
                self.m.w32(esp.wrapping_add(0x1C), (ebp));
                pc = 0x566830;
                continue;
            }
            0x566830 => {
                ecx = self.m.r32(ebx.wrapping_add(0x460C));
                esi = self.m.r32(ebx.wrapping_add(0x4A4C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x20);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x1C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0xFFFF0000;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x566851);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_500100(&mut r) { self.gen_bt.push(0x566851); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x566810, 0x566851);
                fl_a = eax; fl_b = 1;
                if fl_a != fl_b { pc = 0x5668CC; continue; }
                pc = 0x566856;
                continue;
            }
            0x566856 => {
                eax = self.m.r32(esp.wrapping_add(0x1C));
                fl_a = eax; fl_b = ebp;
                eax = eax.wrapping_sub(ebp);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = eax; fl_b = 0x40000;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5668CC; continue; }
                pc = 0x566868;
                continue;
            }
            0x566868 => {
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = edi; fl_b = 3;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x566830; continue; }
                pc = 0x566870;
                continue;
            }
            0x566870 => {
                ecx = self.m.r32(esp.wrapping_add(0x18));
                edi = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (ecx));
                self.m.w32(esp.wrapping_add(0x1C), (ebp));
                pc = 0x566880;
                continue;
            }
            0x566880 => {
                edx = self.m.r32(ebx.wrapping_add(0x460C));
                esi = self.m.r32(ebx.wrapping_add(0x4A4C));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x20);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x1C);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0x10000;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5668A1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_500100(&mut r) { self.gen_bt.push(0x5668A1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x566810, 0x5668A1);
                fl_a = eax; fl_b = 1;
                if fl_a != fl_b { pc = 0x5668CC; continue; }
                pc = 0x5668A6;
                continue;
            }
            0x5668A6 => {
                eax = self.m.r32(esp.wrapping_add(0x1C));
                fl_a = eax; fl_b = ebp;
                eax = eax.wrapping_sub(ebp);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = eax; fl_b = 0x40000;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5668CC; continue; }
                pc = 0x5668B8;
                continue;
            }
            0x5668B8 => {
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = edi; fl_b = 3;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x566880; continue; }
                pc = 0x5668C0;
                continue;
            }
            0x5668C0 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5668CC => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5668e0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5668e0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5668E0, 0);
        let mut pc = 0x5668E0u32;
        loop {
            match pc {
            0x5668E0 => {
                fl_a = esp; fl_b = 0xC;
                esp = esp.wrapping_sub(0xC);
                eax = self.m.r32(esi.wrapping_add(0x4634));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x18));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(0x4638));
                self.m.w32(esp.wrapping_add(8), (ebp));
                self.m.w32(esp.wrapping_add(0xC), (0xFFFFFFFF));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x56690F; continue; }
                pc = 0x566905;
                continue;
            }
            0x566905 => {
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x56690F => {
                ecx = self.m.r32(esi.wrapping_add(0x463C));
                edx = self.m.r32(esp.wrapping_add(0x18));
                self.m.w16(ecx.wrapping_add(eax.wrapping_mul(8)), ((edx & 0xFFFF)) as u16);
                ecx = self.m.r32(esi.wrapping_add(0x463C));
                eax = self.m.r32(esi.wrapping_add(0x4634));
                self.m.w16(ecx.wrapping_add(eax.wrapping_mul(8)).wrapping_add(2), ((ebx & 0xFFFF)) as u16);
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esi); fl_b = ebp;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x566A16; continue; }
                pc = 0x566939;
                continue;
            }
            0x566939 => {
                eax = 0xFFFFFFFC;
                fl_a = eax; fl_b = esi;
                eax = eax.wrapping_sub(esi);
                self.m.w32(esp.wrapping_add(0x20), (0xFFFFFFFA));
                edi = esi.wrapping_add(4);
                self.m.w32(esp.wrapping_add(0x14), (eax));
                pc = 0x566950;
                continue;
            }
            0x566950 => {
                eax = 0x400;
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                fl_a = eax; fl_b = 0x10;
                if fl_a < fl_b { pc = 0x566A80; continue; }
                pc = 0x566960;
                continue;
            }
            0x566960 => {
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = 0;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5669A0; continue; }
                pc = 0x566967;
                continue;
            }
            0x566967 => {
                edx = self.m.r32(esp.wrapping_add(0x20));
                edx = (((self.m.r16(edx.wrapping_add(esi.wrapping_mul(1)).wrapping_add(6)) as u32) as u16 as i16 as i32) as u32);
                eax = (((self.m.r16(edi.wrapping_add(2)) as u32) as u16 as i16 as i32) as u32);
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                self.m.w32(esp.wrapping_add(0xC), (eax));
                eax = self.m.r32(esp.wrapping_add(0x20));
                edx = (((self.m.r16(eax.wrapping_add(esi.wrapping_mul(1)).wrapping_add(4)) as u32) as u16 as i16 as i32) as u32);
                eax = (((self.m.r16(edi) as u32) as u16 as i16 as i32) as u32);
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = self.m.r32(esp.wrapping_add(0xC));
                let addo = eax;
                edx = edx.wrapping_add(eax);
                fl_a = edx; fl_b = addo;
                self.m.w32(esp.wrapping_add(0xC), (edx));
                edx = self.m.r32(esp.wrapping_add(0x1C));
                pc = 0x5669A0;
                continue;
            }
            0x5669A0 => {
                fl_a = ebp & ebp; fl_b = 0;
                if fl_a == 0 { pc = 0x5669B5; continue; }
                pc = 0x5669A4;
                continue;
            }
            0x5669A4 => {
                eax = (eax & !0xFFFF) | (((self.m.r16(edi.wrapping_sub(2)) as u32)) & 0xFFFF);
                fl_a = (((eax & 0xFFFF)) & 0xFFFF); fl_b = (((self.m.r16(edi.wrapping_add(4)) as u32)) & 0xFFFF);
                if fl_a != fl_b { pc = 0x5669B5; continue; }
                pc = 0x5669AE;
                continue;
            }
            0x5669AE => {
                fl_a = self.m.r32(esp.wrapping_add(0xC)); fl_b = 0x10;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x566A08; continue; }
                pc = 0x5669B5;
                continue;
            }
            0x5669B5 => {
                eax = (self.m.r8(edi) as u32);
                self.m.w8(esi.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x4640), ((eax & 0xFF)) as u8);
                eax = (self.m.r8(edi.wrapping_add(1)) as u32);
                self.m.w8(esi.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x4641), ((eax & 0xFF)) as u8);
                eax = (self.m.r8(edi.wrapping_add(2)) as u32);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                self.m.w8(esi.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x4641), ((eax & 0xFF)) as u8);
                eax = (self.m.r8(edi.wrapping_add(3)) as u32);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                self.m.w8(esi.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x4640), ((eax & 0xFF)) as u8);
                eax = (self.m.r8(edi.wrapping_add(4)) as u32);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                self.m.w8(esi.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x4640), ((eax & 0xFF)) as u8);
                eax = self.m.r32(esp.wrapping_add(0x14));
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = edi;
                eax = eax.wrapping_add(edi);
                fl_a = eax; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x10), (ebp));
                self.m.w32(esp.wrapping_add(0x20), (eax));
                pc = 0x566A08;
                continue;
            }
            0x566A08 => {
                let addo = 1;
                ebp = ebp.wrapping_add(1);
                fl_a = ebp; fl_b = addo;
                let addo = 6;
                edi = edi.wrapping_add(6);
                fl_a = edi; fl_b = addo;
                fl_a = ebp; fl_b = self.m.r32(esi);
                if (fl_a as i32) < (fl_b as i32) { pc = 0x566950; continue; }
                pc = 0x566A16;
                continue;
            }
            0x566A16 => {
                self.m.w8(ecx.wrapping_add(esi.wrapping_mul(1)).wrapping_add(0x4640), ((edx & 0xFF)) as u8);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_c = (((edx as i32) >> (8 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (8 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                self.m.w8(ecx.wrapping_add(esi.wrapping_mul(1)).wrapping_add(0x4640), ((edx & 0xFF)) as u8);
                self.m.w8(ecx.wrapping_add(esi.wrapping_mul(1)).wrapping_add(0x4641), ((ebx & 0xFF)) as u8);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_c = (((ebx as i32) >> (8 - 1)) as u32) & 1;
                ebx = (((ebx as i32) >> (8 & 31)) as u32);
                fl_a = ebx; fl_b = 0;
                self.m.w8(ecx.wrapping_add(esi.wrapping_mul(1)).wrapping_add(0x4640), ((ebx & 0xFF)) as u8);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                self.m.w8(ecx.wrapping_add(esi.wrapping_mul(1)).wrapping_add(0x4640), (0) as u8);
                edi = self.m.r32(esi.wrapping_add(0x4630));
                edx = self.m.r32(esi.wrapping_add(0x462C));
                eax = ecx.wrapping_add(4);
                eax = eax & 0xFFFFFFFC;
                fl_a = eax; fl_b = 0;
                ecx = edi.wrapping_add(eax.wrapping_mul(1));
                fl_a = ecx; fl_b = edx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x566A76; continue; }
                pc = 0x566A65;
                continue;
            }
            0x566A65 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(esi.wrapping_add(0x4630), (edx));
                eax = 0;
                fl_a = 0; fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x566A76 => {
                fl_a = edi & edi; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x4630), (ecx));
                if (fl_a as i32) >= 0 { pc = 0x566A8B; continue; }
                pc = 0x566A80;
                continue;
            }
            0x566A80 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x566A8B => {
                edx = self.m.r32(esi.wrapping_add(0x4628));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi.wrapping_add(0x4640);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = edi;
                edx = edx.wrapping_add(edi);
                fl_a = edx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x566AA1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x566AA1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5668E0, 0x566AA1);
                eax = self.m.r32(esi.wrapping_add(0x4634));
                ecx = self.m.r32(esi.wrapping_add(0x463C));
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(ecx.wrapping_add(eax.wrapping_mul(8)).wrapping_add(4), (edi));
                let addo = 1;
                { let v = (self.m.r32(esi.wrapping_add(0x4634)).wrapping_add(1)); self.m.w32(esi.wrapping_add(0x4634), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x4634)); fl_b = addo;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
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

    /// WA 0x566ad0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_566ad0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x566AD0, 0);
        let mut pc = 0x566AD0u32;
        loop {
            match pc {
            0x566AD0 => {
                edx = self.m.r32(edx.wrapping_add(0x4A50));
                edx = self.m.r32(edx.wrapping_add(0x528));
                edx = self.m.r32(edx.wrapping_add(0x22C));
                eax = 0;
                fl_a = 0; fl_b = 0;
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edx; fl_b = 0x80000;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x566B00; continue; }
                pc = 0x566AEE;
                continue;
            }
            0x566AEE => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x566AF0;
                continue;
            }
            0x566AF0 => {
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                esi = edx.wrapping_add(ecx.wrapping_mul(1));
                fl_a = esi; fl_b = 0x80000;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x566AF0; continue; }
                pc = 0x566AFF;
                continue;
            }
            0x566AFF => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x566B00;
                continue;
            }
            0x566B00 => {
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

    /// WA 0x566b10 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_566b10(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x566B10, 0);
        let mut pc = 0x566B10u32;
        loop {
            match pc {
            0x566B10 => {
                edx = self.m.r32(ecx.wrapping_add(0x604));
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edx & edx; fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if (fl_a as i32) <= 0 { pc = 0x566B3C; continue; }
                pc = 0x566B1D;
                continue;
            }
            0x566B1D => {
                let addo = 0x60A;
                ecx = ecx.wrapping_add(0x60A);
                fl_a = ecx; fl_b = addo;
                pc = 0x566B23;
                continue;
            }
            0x566B23 => {
                ebx = (((self.m.r16(ecx.wrapping_sub(2)) as u32) as u16 as i16 as i32) as u32);
                fl_a = ebx; fl_b = edi;
                if fl_a != fl_b { pc = 0x566B32; continue; }
                pc = 0x566B2B;
                continue;
            }
            0x566B2B => {
                ebx = (((self.m.r16(ecx) as u32) as u16 as i16 as i32) as u32);
                fl_a = ebx; fl_b = esi;
                if fl_a == fl_b { pc = 0x566B40; continue; }
                pc = 0x566B32;
                continue;
            }
            0x566B32 => {
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                fl_a = eax; fl_b = edx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x566B23; continue; }
                pc = 0x566B3C;
                continue;
            }
            0x566B3C => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x566B40 => {
                eax = 1;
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

    /// WA 0x566b50 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_566b50(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x566B50, 0);
        let mut pc = 0x566B50u32;
        loop {
            match pc {
            0x566B50 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(8));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x461C), (0));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x566B68);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_566b80(&mut r) { self.gen_bt.push(0x566B68); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x566B50, 0x566B68);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = eax;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x566B73);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_566c20(&mut r) { self.gen_bt.push(0x566B73); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x566B50, 0x566B73);
                let addo = ebp;
                eax = eax.wrapping_add(ebp);
                fl_a = eax; fl_b = addo;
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

    /// WA 0x566b80 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_566b80(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x566B80, 0);
        let mut pc = 0x566B80u32;
        loop {
            match pc {
            0x566B80 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(8));
                eax = self.m.r32(ebx.wrapping_add(0x4A50));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0;
                fl_a = 0; fl_b = 0;
                ebp = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ecx.wrapping_add(0xD990)); fl_b = edi;
                if fl_a <= fl_b { pc = 0x566C0E; continue; }
                pc = 0x566B9C;
                continue;
            }
            0x566B9C => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x566BA0;
                continue;
            }
            0x566BA0 => {
                edx = self.m.r32(eax.wrapping_add(0x514));
                esi = self.m.r32(edx.wrapping_add(edi.wrapping_mul(4)));
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x566BF9; continue; }
                pc = 0x566BAD;
                continue;
            }
            0x566BAD => {
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0xC));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x7D6; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x566BBF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x566BBF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x566B80, 0x566BBF);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x566BF9; continue; }
                pc = 0x566BC3;
                continue;
            }
            0x566BC3 => {
                eax = self.m.r32(esp.wrapping_add(0x18));
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(0x84));
                eax = eax.wrapping_sub(self.m.r32(esi.wrapping_add(0x84)));
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ecx = eax;
                eax = self.m.r32(esp.wrapping_add(0x1C));
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(0x88));
                eax = eax.wrapping_sub(self.m.r32(esi.wrapping_add(0x88)));
                ecx = ecx ^ edx;
                fl_a = ecx; fl_b = 0;
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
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
                fl_a = ecx; fl_b = 0x38;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x566BF9; continue; }
                pc = 0x566BF0;
                continue;
            }
            0x566BF0 => {
                eax = 0x38;
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                let addo = eax;
                ebp = ebp.wrapping_add(eax);
                fl_a = ebp; fl_b = addo;
                pc = 0x566BF9;
                continue;
            }
            0x566BF9 => {
                eax = self.m.r32(ebx.wrapping_add(0x4A50));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = edi; fl_b = self.m.r32(ecx.wrapping_add(0xD990));
                if fl_a < fl_b { pc = 0x566BA0; continue; }
                pc = 0x566C0D;
                continue;
            }
            0x566C0D => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x566C0E;
                continue;
            }
            0x566C0E => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x566c20 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_566c20(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x566C20, 0);
        let mut pc = 0x566C20u32;
        loop {
            match pc {
            0x566C20 => {
                eax = self.m.r32(eax.wrapping_add(0x4A50));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                ecx = self.m.r32(ecx.wrapping_add(0xD994));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x566C82; continue; }
                pc = 0x566C36;
                continue;
            }
            0x566C36 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(eax.wrapping_add(0x518));
                ebx = ecx;
                pc = 0x566C41;
                continue;
            }
            0x566C41 => {
                esi = self.m.r32(edi);
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x566C77; continue; }
                pc = 0x566C47;
                continue;
            }
            0x566C47 => {
                eax = self.m.r32(esp.wrapping_add(0x14));
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(0x40));
                eax = eax.wrapping_sub(self.m.r32(esi.wrapping_add(0x40)));
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ecx = eax;
                eax = self.m.r32(esp.wrapping_add(0x18));
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(0x44));
                eax = eax.wrapping_sub(self.m.r32(esi.wrapping_add(0x44)));
                ecx = ecx ^ edx;
                fl_a = ecx; fl_b = 0;
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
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
                fl_a = ecx; fl_b = 0x24;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x566C77; continue; }
                pc = 0x566C6E;
                continue;
            }
            0x566C6E => {
                edx = 0x24;
                fl_a = edx; fl_b = ecx;
                edx = edx.wrapping_sub(ecx);
                let addo = edx;
                ebp = ebp.wrapping_add(edx);
                fl_a = ebp; fl_b = addo;
                pc = 0x566C77;
                continue;
            }
            0x566C77 => {
                let addo = 4;
                edi = edi.wrapping_add(4);
                fl_a = edi; fl_b = addo;
                fl_a = ebx; fl_b = 1;
                ebx = ebx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x566C41; continue; }
                pc = 0x566C7F;
                continue;
            }
            0x566C7F => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x566C82;
                continue;
            }
            0x566C82 => {
                eax = ebp;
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

    /// WA 0x566c90 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_566c90(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x566C90, 0);
        let mut pc = 0x566C90u32;
        loop {
            match pc {
            0x566C90 => {
                fl_a = esp; fl_b = 0x18;
                esp = esp.wrapping_sub(0x18);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x24));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x28));
                ecx = self.m.r32(esi.wrapping_add(0x4A50));
                edx = self.m.r32(ecx.wrapping_add(0x528));
                ecx = self.m.r32(edx.wrapping_add(0x22C));
                let addo = 0xFFFFFFFF;
                { let v = (self.m.r32(esi.wrapping_add(0x4A40)).wrapping_add(0xFFFFFFFF)); self.m.w32(esi.wrapping_add(0x4A40), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x4A40)); fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                fl_c = ((edi as u64) >> (32 - 16)) as u32 & 1;
                edi = edi.wrapping_shl(0x10 & 31);
                fl_a = edi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (eax));
                eax = self.m.r32(esi.wrapping_add(0x4A40));
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x20), (ecx));
                self.m.w32(esp.wrapping_add(0x1C), (edi));
                self.m.w32(esp.wrapping_add(0x30), (edi));
                self.m.w32(esp.wrapping_add(0x10), (ebx));
                if (fl_a as i32) > 0 { pc = 0x566D0E; continue; }
                pc = 0x566CDB;
                continue;
            }
            0x566CDB => {
                eax = self.m.r32(esi.wrapping_add(0x4A48));
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x4A40), (0x28));
                if fl_a == 0 { pc = 0x566D0E; continue; }
                pc = 0x566CEF;
                continue;
            }
            0x566CEF => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x566CF5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_564730(&mut r) { self.gen_bt.push(0x566CF5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x566C90, 0x566CF5);
                eax = self.m.r32(esi.wrapping_add(0x4A4C));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x566D00);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb580(&mut r) { self.gen_bt.push(0x566D00); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x566C90, 0x566D00);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x566D0E; continue; }
                pc = 0x566D04;
                continue;
            }
            0x566D04 => {
                self.m.w32(esi.wrapping_add(0x4608), (1));
                pc = 0x566D0E;
                continue;
            }
            0x566D0E => {
                esi = ebx;
                fl_c = ((esi as u64) >> (32 - 16)) as u32 & 1;
                esi = esi.wrapping_shl(0x10 & 31);
                fl_a = esi; fl_b = 0;
                ecx = 0x10000;
                self.m.w32(esp.wrapping_add(0x18), (esi));
                pc = 0x566D28;
                continue;
            }
            0x566D20 => {
                esi = self.m.r32(esp.wrapping_add(0x18));
                edi = self.m.r32(esp.wrapping_add(0x1C));
                pc = 0x566D28;
                continue;
            }
            0x566D28 => {
                eax = self.m.r32(esp.wrapping_add(0x34));
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                ebp = eax;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = ecx.wrapping_add(0x10000);
                self.m.w32(esp.wrapping_add(0x24), (eax));
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                let addo = esi;
                ebp = ebp.wrapping_add(esi);
                fl_a = ebp; fl_b = addo;
                esi = eax;
                eax = self.m.r32(esp.wrapping_add(0x20));
                esi = (esi >> 16) | (edx.wrapping_shl(16));
                fl_a = esi; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let p = (eax as i32 as i64) * (esi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                esi = eax;
                eax = self.m.r32(esp.wrapping_add(0x38));
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((esi as i32) >> (1 - 1)) as u32) & 1;
                esi = (((esi as i32) >> (1 & 31)) as u32);
                fl_a = esi; fl_b = 0;
                let addo = edi;
                esi = esi.wrapping_add(edi);
                fl_a = esi; fl_b = addo;
                ebx = eax;
                let addo = esi;
                ebx = ebx.wrapping_add(esi);
                fl_a = ebx; fl_b = addo;
                edi = ebp;
                esi = ebx;
                fl_a = esi; fl_b = self.m.r32(esp.wrapping_add(0x30));
                esi = esi.wrapping_sub(self.m.r32(esp.wrapping_add(0x30)));
                fl_c = (((edi as i32) >> (16 - 1)) as u32) & 1;
                edi = (((edi as i32) >> (0x10 & 31)) as u32);
                fl_a = edi; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                fl_a = edi; fl_b = self.m.r32(esp.wrapping_add(0x10));
                self.m.w32(esp.wrapping_add(0x30), (ebx));
                if fl_a != fl_b { pc = 0x566D95; continue; }
                pc = 0x566D8A;
                continue;
            }
            0x566D8A => {
                edx = ebx;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                fl_a = edx; fl_b = self.m.r32(esp.wrapping_add(0x14));
                if fl_a == fl_b { pc = 0x566DC4; continue; }
                pc = 0x566D95;
                continue;
            }
            0x566D95 => {
                eax = self.m.r32(esp.wrapping_add(0x2C));
                eax = self.m.r32(eax.wrapping_add(0x4A4C));
                edx = self.m.r32(eax.wrapping_add(0x34));
                ecx = self.m.r32(eax.wrapping_add(0x2C));
                ecx = self.m.r32(ecx.wrapping_add(0x528));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(eax.wrapping_add(0xDC));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x566DBC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb9d0(&mut r) { self.gen_bt.push(0x566DBC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x566C90, 0x566DBC);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x566FA2; continue; }
                pc = 0x566DC4;
                continue;
            }
            0x566DC4 => {
                eax = ebx;
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = esi; fl_b = 0x10000;
                self.m.w32(esp.wrapping_add(0x10), (edi));
                self.m.w32(esp.wrapping_add(0x14), (eax));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x566E16; continue; }
                pc = 0x566DD9;
                continue;
            }
            0x566DD9 => {
                fl_a = esi; fl_b = 0x80000;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x566FA2; continue; }
                pc = 0x566DE5;
                continue;
            }
            0x566DE5 => {
                edi = self.m.r32(esp.wrapping_add(0x2C));
                eax = self.m.r32(edi.wrapping_add(0x4A4C));
                edx = self.m.r32(eax.wrapping_add(0x34));
                ecx = self.m.r32(eax.wrapping_add(0x2C));
                ecx = self.m.r32(ecx.wrapping_add(0x528));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(eax.wrapping_add(0xDC));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ebx.wrapping_add(0x20000);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x566E12);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb9d0(&mut r) { self.gen_bt.push(0x566E12); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x566C90, 0x566E12);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x566E30; continue; }
                pc = 0x566E16;
                continue;
            }
            0x566E16 => {
                ecx = self.m.r32(esp.wrapping_add(0x24));
                fl_a = ecx; fl_b = 0x400000;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x566D20; continue; }
                pc = 0x566E26;
                continue;
            }
            0x566E26 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x18;
                esp = esp.wrapping_add(0x18);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x1C);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x566E30 => {
                eax = self.m.r32(edi.wrapping_add(0x4A4C));
                edx = self.m.r32(eax.wrapping_add(0x34));
                ecx = self.m.r32(eax.wrapping_add(0x2C));
                ecx = self.m.r32(ecx.wrapping_add(0x528));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(eax.wrapping_add(0xDC));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ebx.wrapping_add(0x10000);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x566E59);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb9d0(&mut r) { self.gen_bt.push(0x566E59); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x566C90, 0x566E59);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x566E8F; continue; }
                pc = 0x566E5D;
                continue;
            }
            0x566E5D => {
                pc = 0x566E60;
                continue;
            }
            0x566E60 => {
                eax = self.m.r32(edi.wrapping_add(0x4A4C));
                edx = self.m.r32(eax.wrapping_add(0x34));
                ecx = self.m.r32(eax.wrapping_add(0x2C));
                ecx = self.m.r32(ecx.wrapping_add(0x528));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(eax.wrapping_add(0xDC));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = esi;
                esi = ebx.wrapping_add(0x10000);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x566E8B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb9d0(&mut r) { self.gen_bt.push(0x566E8B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x566C90, 0x566E8B);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x566E60; continue; }
                pc = 0x566E8F;
                continue;
            }
            0x566E8F => {
                fl_a = self.m.r32(edi.wrapping_add(0x604)); fl_b = 0x1000;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x566F40; continue; }
                pc = 0x566E9F;
                continue;
            }
            0x566E9F => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_c = (((ebp as i32) >> (16 - 1)) as u32) & 1;
                ebp = (((ebp as i32) >> (0x10 & 31)) as u32);
                fl_a = ebp; fl_b = 0;
                eax = edi.wrapping_add(0x60A);
                pc = 0x566EB0;
                continue;
            }
            0x566EB0 => {
                edx = (((self.m.r16(eax.wrapping_sub(2)) as u32) as u16 as i16 as i32) as u32);
                fl_a = edx; fl_b = ebp;
                if fl_a != fl_b { pc = 0x566EC8; continue; }
                pc = 0x566EB8;
                continue;
            }
            0x566EB8 => {
                esi = (((self.m.r16(eax) as u32) as u16 as i16 as i32) as u32);
                edx = ebx;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                fl_a = esi; fl_b = edx;
                if fl_a == fl_b { pc = 0x566FA2; continue; }
                pc = 0x566EC8;
                continue;
            }
            0x566EC8 => {
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                fl_a = ecx; fl_b = 0x1000;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x566EB0; continue; }
                pc = 0x566ED6;
                continue;
            }
            0x566ED6 => {
                eax = self.m.r32(edi.wrapping_add(0x4A50));
                self.m.w32(eax.wrapping_add(0x4624), (6));
                eax = self.m.r32(0x7A0EE0);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x566F06; continue; }
                pc = 0x566EEF;
                continue;
            }
            0x566EEF => {
                ecx = self.m.r32(eax.wrapping_add(8));
                fl_a = self.m.r32(ecx.wrapping_add(0x1C54)); fl_b = 0;
                if fl_a == fl_b { pc = 0x566F06; continue; }
                pc = 0x566EFB;
                continue;
            }
            0x566EFB => {
                eax = self.m.r32(eax.wrapping_add(4));
                let addo = self.m.r32(ecx.wrapping_add(0x1C54));
                eax = eax.wrapping_add(self.m.r32(ecx.wrapping_add(0x1C54)));
                fl_a = eax; fl_b = addo;
                pc = 0x566F20;
                continue;
            }
            0x566F06 => {
                eax = self.m.r32(0x7A0EDC);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x566F1B; continue; }
                pc = 0x566F0F;
                continue;
            }
            0x566F0F => {
                ecx = self.m.r32(eax.wrapping_add(8));
                fl_a = self.m.r32(ecx.wrapping_add(0x1C54)); fl_b = 0;
                if fl_a != fl_b { pc = 0x566EFB; continue; }
                pc = 0x566F1B;
                continue;
            }
            0x566F1B => {
                eax = self.m.r32(0x69935C);
                pc = 0x566F20;
                continue;
            }
            0x566F20 => {
                ecx = self.m.r32(edi.wrapping_add(0x4A50));
                self.m.w32(ecx.wrapping_add(0x7EF4), (eax));
                self.m.w32(edi.wrapping_add(0x4608), (1));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x18;
                esp = esp.wrapping_add(0x18);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x1C);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x566F40 => {
                ecx = self.m.r32(esp.wrapping_add(0x2C));
                esi = ebx;
                edi = ebp;
                fl_c = (((esi as i32) >> (16 - 1)) as u32) & 1;
                esi = (((esi as i32) >> (0x10 & 31)) as u32);
                fl_a = esi; fl_b = 0;
                fl_c = (((edi as i32) >> (16 - 1)) as u32) & 1;
                edi = (((edi as i32) >> (0x10 & 31)) as u32);
                fl_a = edi; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x566F53);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_566b10(&mut r) { self.gen_bt.push(0x566F53); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x566C90, 0x566F53);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x566FA2; continue; }
                pc = 0x566F57;
                continue;
            }
            0x566F57 => {
                edi = self.m.r32(esp.wrapping_add(0x2C));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x566F63);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_566b80(&mut r) { self.gen_bt.push(0x566F63); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x566C90, 0x566F63);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x566F6E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_566c20(&mut r) { self.gen_bt.push(0x566F6E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x566C90, 0x566F6E);
                let addo = eax;
                esi = esi.wrapping_add(eax);
                fl_a = esi; fl_b = addo;
                fl_a = esi; fl_b = self.m.r32(esp.wrapping_add(0x40));
                if (fl_a as i32) > (fl_b as i32) { pc = 0x566FA2; continue; }
                pc = 0x566F76;
                continue;
            }
            0x566F76 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x566F7E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_566810(&mut r) { self.gen_bt.push(0x566F7E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x566C90, 0x566F7E);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x566FA2; continue; }
                pc = 0x566F82;
                continue;
            }
            0x566F82 => {
                edx = self.m.r32(esp.wrapping_add(0x3C));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x566F91);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_567030(&mut r) { self.gen_bt.push(0x566F91); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x566C90, 0x566F91);
                eax = self.m.r32(esp.wrapping_add(0x3C));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x566FA2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_567030(&mut r) { self.gen_bt.push(0x566FA2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x566C90, 0x566FA2);
                pc = 0x566FA2;
                continue;
            }
            0x566FA2 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x18;
                esp = esp.wrapping_add(0x18);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x1C);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x566fb0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_566fb0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x566FB0, 0);
        let mut pc = 0x566FB0u32;
        loop {
            match pc {
            0x566FB0 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                eax = 0x2AAA;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x566FBE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5756b0(&mut r) { self.gen_bt.push(0x566FBE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x566FB0, 0x566FBE);
                eax = eax.wrapping_mul(edi);
                ecx = self.m.r32(esp.wrapping_add(0x14));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = 0; fl_b = edx;
                edx = 0u32.wrapping_sub(edx);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x18));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x20));
                fl_c = (((esi as i32) >> (16 - 1)) as u32) & 1;
                esi = (((esi as i32) >> (0x10 & 31)) as u32);
                fl_a = esi; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x566FE0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_566c90(&mut r) { self.gen_bt.push(0x566FE0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x566FB0, 0x566FE0);
                esi = self.m.r32(esp);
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

    /// WA 0x566ff0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_566ff0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x566FF0, 0);
        let mut pc = 0x566FF0u32;
        loop {
            match pc {
            0x566FF0 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                eax = 0x38E3;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x566FFE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5756b0(&mut r) { self.gen_bt.push(0x566FFE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x566FF0, 0x566FFE);
                eax = eax.wrapping_mul(edi);
                ecx = self.m.r32(esp.wrapping_add(0x14));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = 0; fl_b = edx;
                edx = 0u32.wrapping_sub(edx);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x18));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x20));
                fl_c = (((esi as i32) >> (16 - 1)) as u32) & 1;
                esi = (((esi as i32) >> (0x10 & 31)) as u32);
                fl_a = esi; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x567020);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_566c90(&mut r) { self.gen_bt.push(0x567020); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x566FF0, 0x567020);
                esi = self.m.r32(esp);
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

    /// WA 0x567030 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_567030(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x567030, 0);
        let mut pc = 0x567030u32;
        loop {
            match pc {
            0x567030 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                fl_a = esp; fl_b = 0xC;
                esp = esp.wrapping_sub(0xC);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = ecx;
                let addo = 0xFFFFFFFF;
                { let v = (self.m.r32(ebx.wrapping_add(0x4A40)).wrapping_add(0xFFFFFFFF)); self.m.w32(ebx.wrapping_add(0x4A40), v); }
                fl_a = self.m.r32(ebx.wrapping_add(0x4A40)); fl_b = addo;
                eax = self.m.r32(ebx.wrapping_add(0x4A40));
                fl_a = eax & eax; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebx.wrapping_add(0x4614), (0));
                if (fl_a as i32) > 0 { pc = 0x56708C; continue; }
                pc = 0x567059;
                continue;
            }
            0x567059 => {
                eax = self.m.r32(ebx.wrapping_add(0x4A48));
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(ebx.wrapping_add(0x4A40), (0x28));
                if fl_a == 0 { pc = 0x56708C; continue; }
                pc = 0x56706D;
                continue;
            }
            0x56706D => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x567073);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_564730(&mut r) { self.gen_bt.push(0x567073); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x567030, 0x567073);
                eax = self.m.r32(ebx.wrapping_add(0x4A4C));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56707E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb580(&mut r) { self.gen_bt.push(0x56707E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x567030, 0x56707E);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x56708C; continue; }
                pc = 0x567082;
                continue;
            }
            0x567082 => {
                self.m.w32(ebx.wrapping_add(0x4608), (1));
                pc = 0x56708C;
                continue;
            }
            0x56708C => {
                fl_a = self.m.r32(ebx.wrapping_add(0x4608)); fl_b = 0;
                if fl_a != fl_b { pc = 0x567593; continue; }
                pc = 0x567099;
                continue;
            }
            0x567099 => {
                eax = self.m.r32(ebx.wrapping_add(0x4634));
                fl_a = eax; fl_b = self.m.r32(ebx.wrapping_add(0x4638));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x567593; continue; }
                pc = 0x5670AB;
                continue;
            }
            0x5670AB => {
                ecx = self.m.r32(ebx.wrapping_add(0x4630));
                fl_a = ecx; fl_b = self.m.r32(ebx.wrapping_add(0x462C));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x567593; continue; }
                pc = 0x5670BD;
                continue;
            }
            0x5670BD => {
                eax = self.m.r32(ebp.wrapping_add(0xC));
                edx = self.m.r32(ebx.wrapping_add(0x4A50));
                ecx = self.m.r32(edx.wrapping_add(0x5E0));
                esi = eax;
                fl_c = (((esi as i32) >> (16 - 1)) as u32) & 1;
                esi = (((esi as i32) >> (0x10 & 31)) as u32);
                fl_a = esi; fl_b = 0;
                fl_a = ecx; fl_b = 0x10;
                ecx = ecx.wrapping_sub(0x10);
                fl_a = esi; fl_b = ecx;
                self.m.w32(esp.wrapping_add(0x10), (esi));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x567593; continue; }
                pc = 0x5670E0;
                continue;
            }
            0x5670E0 => {
                edi = self.m.r32(ebp.wrapping_add(8));
                let addo = 0x10000;
                eax = eax.wrapping_add(0x10000);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5670F1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5667d0(&mut r) { self.gen_bt.push(0x5670F1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x567030, 0x5670F1);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x567361; continue; }
                pc = 0x5670F9;
                continue;
            }
            0x5670F9 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x604)); fl_b = 0x1000;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x567593; continue; }
                pc = 0x567109;
                continue;
            }
            0x567109 => {
                fl_a = self.m.r32(ebx); fl_b = 0x100;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x567593; continue; }
                pc = 0x567115;
                continue;
            }
            0x567115 => {
                edx = self.m.r32(ebx.wrapping_add(0x4A50));
                eax = self.m.r32(edx.wrapping_add(0x24));
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = 0x5A;
                ecx = ebx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x56712E; continue; }
                pc = 0x567129;
                continue;
            }
            0x567129 => {
                fl_c = (((edi as i32) >> (16 - 1)) as u32) & 1;
                edi = (((edi as i32) >> (0x10 & 31)) as u32);
                fl_a = edi; fl_b = 0;
                pc = 0x567131;
                continue;
            }
            0x56712E => {
                esi = self.m.r32(ebp.wrapping_add(0xC));
                pc = 0x567131;
                continue;
            }
            0x567131 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x567136);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_566b10(&mut r) { self.gen_bt.push(0x567136); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x567030, 0x567136);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x567593; continue; }
                pc = 0x56713E;
                continue;
            }
            0x56713E => {
                let addo = 1;
                { let v = (self.m.r32(ebx.wrapping_add(0x4624)).wrapping_add(1)); self.m.w32(ebx.wrapping_add(0x4624), v); }
                fl_a = self.m.r32(ebx.wrapping_add(0x4624)); fl_b = addo;
                fl_a = self.m.r32(ebx.wrapping_add(0x4624)); fl_b = 0x10;
                edi = self.m.r32(esp.wrapping_add(0x10));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x567167; continue; }
                pc = 0x567152;
                continue;
            }
            0x567152 => {
                ecx = self.m.r32(ebp.wrapping_add(8));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = (((ecx as i32) >> (16 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (0x10 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ebx;
                self.m.w32(ebx.wrapping_add(0x4624), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x567167);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5668e0(&mut r) { self.gen_bt.push(0x567167); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x567030, 0x567167);
                pc = 0x567167;
                continue;
            }
            0x567167 => {
                edx = self.m.r32(ebx.wrapping_add(0x604));
                eax = self.m.r32(ebp.wrapping_add(8));
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                self.m.w16(ebx.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x608), ((eax & 0xFFFF)) as u16);
                ecx = self.m.r32(ebx.wrapping_add(0x604));
                self.m.w16(ebx.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0x60A), ((edi & 0xFFFF)) as u16);
                ecx = self.m.r32(ebx);
                let addo = 1;
                { let v = (self.m.r32(ebx.wrapping_add(0x604)).wrapping_add(1)); self.m.w32(ebx.wrapping_add(0x604), v); }
                fl_a = self.m.r32(ebx.wrapping_add(0x604)); fl_b = addo;
                edx = ecx.wrapping_add(ecx.wrapping_mul(2));
                ecx = self.m.r32(ebp.wrapping_add(0x10));
                self.m.w16(ebx.wrapping_add(edx.wrapping_mul(2)).wrapping_add(4), ((eax & 0xFFFF)) as u16);
                eax = self.m.r32(ebx);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                eax = eax.wrapping_add(eax.wrapping_mul(2));
                self.m.w16(ebx.wrapping_add(eax.wrapping_mul(2)), ((edi & 0xFFFF)) as u16);
                eax = self.m.r32(ebx);
                edx = eax.wrapping_add(eax.wrapping_mul(2));
                self.m.w16(ebx.wrapping_add(edx.wrapping_mul(2)).wrapping_add(8), ((ecx & 0xFFFF)) as u16);
                eax = self.m.r32(ebx.wrapping_add(0x460C));
                esi = self.m.r32(ebx.wrapping_add(0x4A4C));
                let addo = 1;
                { let v = (self.m.r32(ebx).wrapping_add(1)); self.m.w32(ebx, v); }
                fl_a = self.m.r32(ebx); fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ebp.wrapping_add(0xC);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_add(8);
                fl_c = ((ecx as u64) >> (32 - 16)) as u32 & 1;
                ecx = ecx.wrapping_shl(0x10 & 31);
                fl_a = ecx; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5671D3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_500100(&mut r) { self.gen_bt.push(0x5671D3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x567030, 0x5671D3);
                fl_a = eax; fl_b = 0xFFFFFFFF;
                if fl_a == fl_b { pc = 0x56724D; continue; }
                pc = 0x5671D8;
                continue;
            }
            0x5671D8 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x56723E; continue; }
                pc = 0x5671DC;
                continue;
            }
            0x5671DC => {
                fl_a = eax; fl_b = 1;
                if fl_a != fl_b { pc = 0x5673F1; continue; }
                pc = 0x5671E5;
                continue;
            }
            0x5671E5 => {
                let addo = eax;
                { let v = (self.m.r32(ebx.wrapping_add(0x461C)).wrapping_add(eax)); self.m.w32(ebx.wrapping_add(0x461C), v); }
                fl_a = self.m.r32(ebx.wrapping_add(0x461C)); fl_b = addo;
                fl_a = self.m.r32(ebx.wrapping_add(0x461C)); fl_b = 4;
                self.m.w32(ebx.wrapping_add(0x4610), (0));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x567203; continue; }
                pc = 0x5671FE;
                continue;
            }
            0x5671FE => {
                eax = self.m.r32(ebp.wrapping_add(0x14));
                pc = 0x567216;
                continue;
            }
            0x567203 => {
                ecx = self.m.r32(ebp.wrapping_add(8));
                edi = self.m.r32(ebp.wrapping_add(0xC));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x567211);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_566b50(&mut r) { self.gen_bt.push(0x567211); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x567030, 0x567211);
                fl_a = eax; fl_b = self.m.r32(ebp.wrapping_add(0x14));
                if (fl_a as i32) > (fl_b as i32) { pc = 0x56722F; continue; }
                pc = 0x567216;
                continue;
            }
            0x567216 => {
                edx = self.m.r32(ebp.wrapping_add(0x10));
                ecx = self.m.r32(ebp.wrapping_add(8));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_add(0xC));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56722A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_567030(&mut r) { self.gen_bt.push(0x56722A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x567030, 0x56722A);
                pc = 0x5673F1;
                continue;
            }
            0x56722F => {
                self.m.w32(ebx.wrapping_add(0x4610), (8));
                pc = 0x5673F1;
                continue;
            }
            0x56723E => {
                self.m.w32(ebx.wrapping_add(0x4610), (0x10));
                pc = 0x5673F1;
                continue;
            }
            0x56724D => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi; fl_b = self.m.r32(ebx.wrapping_add(0x4A44));
                self.m.w32(esp.wrapping_add(0x14), (esi));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5673E7; continue; }
                pc = 0x56725F;
                continue;
            }
            0x56725F => {
                pc = 0x567260;
                continue;
            }
            0x567260 => {
                eax = self.m.r32(ebp.wrapping_add(8));
                edx = esi.wrapping_add(1);
                fl_c = ((edx as u64) >> (32 - 16)) as u32 & 1;
                edx = edx.wrapping_shl(0x10 & 31);
                fl_a = edx; fl_b = 0;
                let addo = self.m.r32(ebp.wrapping_add(0xC));
                edx = edx.wrapping_add(self.m.r32(ebp.wrapping_add(0xC)));
                fl_a = edx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x567275);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5667d0(&mut r) { self.gen_bt.push(0x567275); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x567030, 0x567275);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5672C2; continue; }
                pc = 0x567279;
                continue;
            }
            0x567279 => {
                let addo = 1;
                { let v = (self.m.r32(ebx.wrapping_add(0x461C)).wrapping_add(1)); self.m.w32(ebx.wrapping_add(0x461C), v); }
                fl_a = self.m.r32(ebx.wrapping_add(0x461C)); fl_b = addo;
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = self.m.r32(ebx.wrapping_add(0x461C)); fl_b = 4;
                self.m.w32(esp.wrapping_add(0x14), (esi));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5672BA; continue; }
                pc = 0x567290;
                continue;
            }
            0x567290 => {
                ecx = self.m.r32(ebp.wrapping_add(8));
                edi = esi;
                fl_c = ((edi as u64) >> (32 - 16)) as u32 & 1;
                edi = edi.wrapping_shl(0x10 & 31);
                fl_a = edi; fl_b = 0;
                let addo = self.m.r32(ebp.wrapping_add(0xC));
                edi = edi.wrapping_add(self.m.r32(ebp.wrapping_add(0xC)));
                fl_a = edi; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5672A3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_566b50(&mut r) { self.gen_bt.push(0x5672A3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x567030, 0x5672A3);
                fl_a = eax; fl_b = self.m.r32(ebp.wrapping_add(0x14));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5672B6; continue; }
                pc = 0x5672A8;
                continue;
            }
            0x5672A8 => {
                edx = self.m.r32(ebx.wrapping_add(0x4A44));
                self.m.w32(esp.wrapping_add(0x14), (edx));
                esi = edx;
                pc = 0x5672BA;
                continue;
            }
            0x5672B6 => {
                esi = self.m.r32(esp.wrapping_add(0x14));
                pc = 0x5672BA;
                continue;
            }
            0x5672BA => {
                fl_a = esi; fl_b = self.m.r32(ebx.wrapping_add(0x4A44));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x567260; continue; }
                pc = 0x5672C2;
                continue;
            }
            0x5672C2 => {
                fl_a = esi; fl_b = self.m.r32(ebx.wrapping_add(0x4A44));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5673E7; continue; }
                pc = 0x5672CE;
                continue;
            }
            0x5672CE => {
                eax = self.m.r32(ebp.wrapping_add(0xC));
                edi = self.m.r32(ebp.wrapping_add(8));
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_c = (((edi as i32) >> (16 - 1)) as u32) & 1;
                edi = (((edi as i32) >> (0x10 & 31)) as u32);
                fl_a = edi; fl_b = 0;
                let addo = eax;
                esi = esi.wrapping_add(eax);
                fl_a = esi; fl_b = addo;
                ecx = ebx;
                self.m.w32(esp.wrapping_add(0x10), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5672E7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_566b10(&mut r) { self.gen_bt.push(0x5672E7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x567030, 0x5672E7);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5673E7; continue; }
                pc = 0x5672EF;
                continue;
            }
            0x5672EF => {
                eax = self.m.r32(ebx);
                fl_a = eax; fl_b = 0x100;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x567374; continue; }
                pc = 0x5672F8;
                continue;
            }
            0x5672F8 => {
                ecx = self.m.r32(ebx.wrapping_add(0x4A50));
                self.m.w32(ebx.wrapping_add(0x4610), (0));
                eax = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = 0xFC;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5673F1; continue; }
                pc = 0x56731B;
                continue;
            }
            0x56731B => {
                edx = self.m.r32(ebp.wrapping_add(0xC));
                edx = edx & 0xFFFF0000;
                fl_a = edx; fl_b = 0;
                eax = edx.wrapping_add(edi.wrapping_mul(1));
                fl_a = eax; fl_b = 0x1000;
                self.m.w32(ebx.wrapping_add(0x604), (eax));
                self.m.w16(ebx.wrapping_add(0x608), (4) as u16);
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5673F1; continue; }
                pc = 0x567341;
                continue;
            }
            0x567341 => {
                { let v = 0x715; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ecx.wrapping_add(0x4624), (6));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x567355);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_593180(&mut r) { self.gen_bt.push(0x567355); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x567030, 0x567355);
                ecx = self.m.r32(ebx.wrapping_add(0x4A50));
                self.m.w32(ecx.wrapping_add(0x7EF4), (eax));
                pc = 0x567361;
                continue;
            }
            0x567361 => {
                self.m.w32(ebx.wrapping_add(0x4608), (1));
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
            0x567374 => {
                ecx = (ecx & !0xFFFF) | (((self.m.r16(esp.wrapping_add(0x10)) as u32)) & 0xFFFF);
                edx = eax.wrapping_add(eax.wrapping_mul(2));
                self.m.w16(ebx.wrapping_add(edx.wrapping_mul(2)).wrapping_add(4), ((edi & 0xFFFF)) as u16);
                eax = self.m.r32(ebx);
                edi = self.m.r32(ebp.wrapping_add(0x10));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                eax = eax.wrapping_add(eax.wrapping_mul(2));
                self.m.w16(ebx.wrapping_add(eax.wrapping_mul(2)), ((ecx & 0xFFFF)) as u16);
                eax = self.m.r32(ebx);
                ecx = self.m.r32(ebp.wrapping_add(0xC));
                edx = eax.wrapping_add(eax.wrapping_mul(2));
                eax = self.m.r32(esp.wrapping_add(0x14));
                self.m.w16(ebx.wrapping_add(edx.wrapping_mul(2)).wrapping_add(8), (4) as u16);
                edx = self.m.r32(ebp.wrapping_add(0x14));
                let addo = 1;
                { let v = (self.m.r32(ebx).wrapping_add(1)); self.m.w32(ebx, v); }
                fl_a = self.m.r32(ebx); fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                esi = eax.wrapping_add(ecx.wrapping_mul(1));
                eax = self.m.r32(ebp.wrapping_add(8));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                self.m.w32(ebx.wrapping_add(0x4610), (0));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5673C7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_567030(&mut r) { self.gen_bt.push(0x5673C7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x567030, 0x5673C7);
                ecx = self.m.r32(ebp.wrapping_add(0x14));
                edx = self.m.r32(ebp.wrapping_add(8));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = 0; fl_b = edi;
                edi = 0u32.wrapping_sub(edi);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                self.m.w32(ebx.wrapping_add(0x4610), (0));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5673E4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_567030(&mut r) { self.gen_bt.push(0x5673E4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x567030, 0x5673E4);
                let addo = 0xFFFFFFFF;
                { let v = (self.m.r32(ebx).wrapping_add(0xFFFFFFFF)); self.m.w32(ebx, v); }
                fl_a = self.m.r32(ebx); fl_b = addo;
                pc = 0x5673E7;
                continue;
            }
            0x5673E7 => {
                self.m.w32(ebx.wrapping_add(0x4610), (0));
                pc = 0x5673F1;
                continue;
            }
            0x5673F1 => {
                eax = self.m.r32(ebx.wrapping_add(0x4610));
                let addo = 0xFFFFFFFF;
                { let v = (self.m.r32(ebx).wrapping_add(0xFFFFFFFF)); self.m.w32(ebx, v); }
                fl_a = self.m.r32(ebx); fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x567593; continue; }
                pc = 0x567402;
                continue;
            }
            0x567402 => {
                let addo = 1;
                { let v = (self.m.r32(ebx.wrapping_add(0x4614)).wrapping_add(1)); self.m.w32(ebx.wrapping_add(0x4614), v); }
                fl_a = self.m.r32(ebx.wrapping_add(0x4614)); fl_b = addo;
                fl_a = self.m.r32(ebx.wrapping_add(0x4614)); fl_b = eax;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x567593; continue; }
                pc = 0x567415;
                continue;
            }
            0x567415 => {
                edi = self.m.r32(ebp.wrapping_add(0xC));
                esi = self.m.r32(ebp.wrapping_add(8));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x567423);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_566810(&mut r) { self.gen_bt.push(0x567423); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x567030, 0x567423);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x567593; continue; }
                pc = 0x56742B;
                continue;
            }
            0x56742B => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(ebx.wrapping_add(0x4610), (eax));
                self.m.w32(ebx.wrapping_add(0x4614), (eax));
                eax = self.m.r32(ebx);
                eax = eax.wrapping_add(eax.wrapping_mul(2));
                fl_c = (((esi as i32) >> (16 - 1)) as u32) & 1;
                esi = (((esi as i32) >> (0x10 & 31)) as u32);
                fl_a = esi; fl_b = 0;
                self.m.w16(ebx.wrapping_add(eax.wrapping_mul(2)).wrapping_add(4), ((esi & 0xFFFF)) as u16);
                eax = self.m.r32(ebx);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                edx = eax.wrapping_add(eax.wrapping_mul(2));
                ecx = edi;
                fl_c = (((ecx as i32) >> (16 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (0x10 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                self.m.w16(ebx.wrapping_add(edx.wrapping_mul(2)), ((ecx & 0xFFFF)) as u16);
                eax = self.m.r32(ebx);
                self.m.w32(esp.wrapping_add(0x10), (ecx));
                ecx = self.m.r32(ebp.wrapping_add(0x10));
                edx = ecx.wrapping_add(ecx.wrapping_mul(1));
                eax = eax.wrapping_add(eax.wrapping_mul(2));
                self.m.w16(ebx.wrapping_add(eax.wrapping_mul(2)).wrapping_add(8), ((edx & 0xFFFF)) as u16);
                edx = self.m.r32(ebp.wrapping_add(0x14));
                eax = self.m.r32(ebp.wrapping_add(8));
                let addo = 1;
                { let v = (self.m.r32(ebx).wrapping_add(1)); self.m.w32(ebx, v); }
                fl_a = self.m.r32(ebx); fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                self.m.w32(esp.wrapping_add(0x20), (esi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x567482);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_566fb0(&mut r) { self.gen_bt.push(0x567482); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x567030, 0x567482);
                let addo = 0xFFFFFFFF;
                { let v = (self.m.r32(ebx).wrapping_add(0xFFFFFFFF)); self.m.w32(ebx, v); }
                fl_a = self.m.r32(ebx); fl_b = addo;
                eax = self.m.r32(ebx);
                edx = (self.m.r16(esp.wrapping_add(0x10)) as u32);
                ecx = 0;
                fl_a = 0; fl_b = 0;
                eax = eax.wrapping_add(eax.wrapping_mul(2));
                self.m.w32(ebx.wrapping_add(0x4610), (ecx));
                self.m.w32(ebx.wrapping_add(0x4614), (ecx));
                self.m.w16(ebx.wrapping_add(eax.wrapping_mul(2)).wrapping_add(4), ((esi & 0xFFFF)) as u16);
                eax = self.m.r32(ebx);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                ecx = eax.wrapping_add(eax.wrapping_mul(2));
                self.m.w16(ebx.wrapping_add(ecx.wrapping_mul(2)), ((edx & 0xFFFF)) as u16);
                eax = self.m.r32(ebx);
                edx = eax.wrapping_add(eax.wrapping_mul(2));
                eax = self.m.r32(ebp.wrapping_add(0x14));
                esi = edi;
                ecx = esi.wrapping_add(esi.wrapping_mul(2));
                self.m.w16(ebx.wrapping_add(edx.wrapping_mul(2)).wrapping_add(8), ((ecx & 0xFFFF)) as u16);
                ecx = self.m.r32(ebp.wrapping_add(0xC));
                let addo = 1;
                { let v = (self.m.r32(ebx).wrapping_add(1)); self.m.w32(ebx, v); }
                fl_a = self.m.r32(ebx); fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_add(8));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5674D1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_566ff0(&mut r) { self.gen_bt.push(0x5674D1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x567030, 0x5674D1);
                let addo = 0xFFFFFFFF;
                { let v = (self.m.r32(ebx).wrapping_add(0xFFFFFFFF)); self.m.w32(ebx, v); }
                fl_a = self.m.r32(ebx); fl_b = addo;
                eax = self.m.r32(ebx);
                edx = eax.wrapping_add(eax.wrapping_mul(2));
                eax = (self.m.r16(esp.wrapping_add(0x14)) as u32);
                ecx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(ebx.wrapping_add(0x4610), (ecx));
                self.m.w32(ebx.wrapping_add(0x4614), (ecx));
                self.m.w16(ebx.wrapping_add(edx.wrapping_mul(2)).wrapping_add(4), ((eax & 0xFFFF)) as u16);
                eax = self.m.r32(ebx);
                edx = (self.m.r16(esp.wrapping_add(0x10)) as u32);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                ecx = eax.wrapping_add(eax.wrapping_mul(2));
                self.m.w16(ebx.wrapping_add(ecx.wrapping_mul(2)), ((edx & 0xFFFF)) as u16);
                eax = self.m.r32(ebx);
                ecx = esi;
                fl_a = 0; fl_b = ecx;
                ecx = 0u32.wrapping_sub(ecx);
                edx = eax.wrapping_add(eax.wrapping_mul(2));
                eax = self.m.r32(ebp.wrapping_add(0x14));
                let addo = ecx;
                ecx = ecx.wrapping_add(ecx);
                fl_a = ecx; fl_b = addo;
                self.m.w16(ebx.wrapping_add(edx.wrapping_mul(2)).wrapping_add(8), ((ecx & 0xFFFF)) as u16);
                ecx = self.m.r32(ebp.wrapping_add(0xC));
                let addo = 1;
                { let v = (self.m.r32(ebx).wrapping_add(1)); self.m.w32(ebx, v); }
                fl_a = self.m.r32(ebx); fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_add(8));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = 0; fl_b = edi;
                edi = 0u32.wrapping_sub(edi);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x567528);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_566fb0(&mut r) { self.gen_bt.push(0x567528); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x567030, 0x567528);
                let addo = 0xFFFFFFFF;
                { let v = (self.m.r32(ebx).wrapping_add(0xFFFFFFFF)); self.m.w32(ebx, v); }
                fl_a = self.m.r32(ebx); fl_b = addo;
                eax = self.m.r32(ebx);
                edx = eax.wrapping_add(eax.wrapping_mul(2));
                eax = (self.m.r16(esp.wrapping_add(0x14)) as u32);
                ecx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(ebx.wrapping_add(0x4610), (ecx));
                self.m.w32(ebx.wrapping_add(0x4614), (ecx));
                self.m.w16(ebx.wrapping_add(edx.wrapping_mul(2)).wrapping_add(4), ((eax & 0xFFFF)) as u16);
                eax = self.m.r32(ebx);
                edx = (self.m.r16(esp.wrapping_add(0x10)) as u32);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                ecx = eax.wrapping_add(eax.wrapping_mul(2));
                self.m.w16(ebx.wrapping_add(ecx.wrapping_mul(2)), ((edx & 0xFFFF)) as u16);
                eax = self.m.r32(ebx);
                ecx = esi.wrapping_mul(4);
                fl_a = ecx; fl_b = esi;
                ecx = ecx.wrapping_sub(esi);
                edx = eax.wrapping_add(eax.wrapping_mul(2));
                eax = self.m.r32(ebp.wrapping_add(0x14));
                fl_a = 0; fl_b = ecx;
                ecx = 0u32.wrapping_sub(ecx);
                self.m.w16(ebx.wrapping_add(edx.wrapping_mul(2)).wrapping_add(8), ((ecx & 0xFFFF)) as u16);
                ecx = self.m.r32(ebp.wrapping_add(0xC));
                let addo = 1;
                { let v = (self.m.r32(ebx).wrapping_add(1)); self.m.w32(ebx, v); }
                fl_a = self.m.r32(ebx); fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_add(8));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x567582);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_566ff0(&mut r) { self.gen_bt.push(0x567582); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x567030, 0x567582);
                let addo = 0xFFFFFFFF;
                { let v = (self.m.r32(ebx).wrapping_add(0xFFFFFFFF)); self.m.w32(ebx, v); }
                fl_a = self.m.r32(ebx); fl_b = addo;
                eax = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(ebx.wrapping_add(0x4610), (eax));
                self.m.w32(ebx.wrapping_add(0x4614), (eax));
                pc = 0x567593;
                continue;
            }
            0x567593 => {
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

    /// WA 0x5675a0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5675a0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5675A0, 0);
        let mut pc = 0x5675A0u32;
        loop {
            match pc {
            0x5675A0 => {
                edx = self.m.r32(esp.wrapping_add(0x14));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x14));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x10));
                self.m.w32(esi.wrapping_add(0x4628), (ecx));
                ecx = self.m.r32(esp.wrapping_add(0x24));
                self.m.w32(esi.wrapping_add(0x463C), (edx));
                edx = self.m.r32(esp.wrapping_add(0x1C));
                self.m.w32(esi.wrapping_add(0x4A4C), (eax));
                self.m.w32(esi.wrapping_add(0x4A48), (ecx));
                self.m.w32(esi.wrapping_add(0x4638), (0x80));
                self.m.w32(esi.wrapping_add(0x462C), (0x2000));
                ecx = self.m.r32(edx);
                ebx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x4630), (ecx));
                fl_a = self.m.r32(eax.wrapping_add(0x90)); fl_b = ebx;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a != fl_b { pc = 0x567728; continue; }
                pc = 0x5675FA;
                continue;
            }
            0x5675FA => {
                fl_a = self.m.r32(eax.wrapping_add(0x94)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x567728; continue; }
                pc = 0x567606;
                continue;
            }
            0x567606 => {
                fl_a = self.m.r32(eax.wrapping_add(0xB0)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x567728; continue; }
                pc = 0x567612;
                continue;
            }
            0x567612 => {
                fl_a = self.m.r32(eax.wrapping_add(0xB4)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x567728; continue; }
                pc = 0x56761E;
                continue;
            }
            0x56761E => {
                fl_a = self.m.r32(eax.wrapping_add(0xB8)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x567728; continue; }
                pc = 0x56762A;
                continue;
            }
            0x56762A => {
                eax = self.m.r32(eax.wrapping_add(0x44));
                let addo = 0xFFFFFF9B;
                eax = eax.wrapping_add(0xFFFFFF9B);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0x26;
                if fl_a > fl_b { pc = 0x567728; continue; }
                pc = 0x567639;
                continue;
            }
            0x567639 => {
                edx = (self.m.r8(eax.wrapping_add(0x56773C)) as u32);
                pc = self.m.r32(edx.wrapping_mul(4).wrapping_add(0x567734));
                continue;
            }
            0x567647 => {
                edi = self.m.r32(esp.wrapping_add(0x18));
                eax = ebp.wrapping_add(0x10000);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56765A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5667d0(&mut r) { self.gen_bt.push(0x56765A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5675A0, 0x56765A);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x567728; continue; }
                pc = 0x567662;
                continue;
            }
            0x567662 => {
                edx = esi;
                self.m.w32(esi, (ebx));
                self.m.w32(esi.wrapping_add(0x604), (ebx));
                self.m.w32(esi.wrapping_add(0x4610), (ebx));
                self.m.w32(esi.wrapping_add(0x4614), (ebx));
                self.m.w32(esi.wrapping_add(0x4618), (ebx));
                self.m.w32(esi.wrapping_add(0x461C), (ebx));
                self.m.w32(esi.wrapping_add(0x4620), (ebx));
                self.m.w32(esi.wrapping_add(0x4624), (ebx));
                self.m.w32(esi.wrapping_add(0x4634), (ebx));
                self.m.w32(esi.wrapping_add(0x4A40), (ebx));
                self.m.w32(esi.wrapping_add(0x4608), (ebx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5676A7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_566ad0(&mut r) { self.gen_bt.push(0x5676A7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5675A0, 0x5676A7);
                ecx = ebp;
                fl_c = (((ecx as i32) >> (16 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (0x10 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                edx = edi;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x4A44), (eax));
                self.m.w32(esi.wrapping_add(0x460C), (8));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5676C8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5668e0(&mut r) { self.gen_bt.push(0x5676C8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5675A0, 0x5676C8);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5676D0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_566b80(&mut r) { self.gen_bt.push(0x5676D0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5675A0, 0x5676D0);
                edi = eax;
                eax = self.m.r32(esp.wrapping_add(0x18));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5676DF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_566c20(&mut r) { self.gen_bt.push(0x5676DF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5675A0, 0x5676DF);
                let addo = eax;
                edi = edi.wrapping_add(eax);
                fl_a = edi; fl_b = addo;
                fl_a = self.m.r32(esp.wrapping_add(0x2C)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x567707; continue; }
                pc = 0x5676E7;
                continue;
            }
            0x5676E7 => {
                ecx = self.m.r32(esp.wrapping_add(0x18));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5676F7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_567030(&mut r) { self.gen_bt.push(0x5676F7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5675A0, 0x5676F7);
                edx = self.m.r32(esp.wrapping_add(0x18));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x567707);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_567030(&mut r) { self.gen_bt.push(0x567707); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5675A0, 0x567707);
                pc = 0x567707;
                continue;
            }
            0x567707 => {
                eax = self.m.r32(esi.wrapping_add(0x4630));
                ecx = self.m.r32(esp.wrapping_add(0x20));
                self.m.w32(ecx, (eax));
                fl_a = self.m.r32(esi.wrapping_add(0x4608)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x567728; continue; }
                pc = 0x56771B;
                continue;
            }
            0x56771B => {
                eax = self.m.r32(esi.wrapping_add(0x4634));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x20);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x567728 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x20);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x567770 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_567770(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x567770, 0);
        let mut pc = 0x567770u32;
        loop {
            match pc {
            0x567770 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x10));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi, (ebp));
                eax = self.m.r32(ebp.wrapping_add(0x18));
                { let v = 0x6D6; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x567788);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x567788); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x567770, 0x567788);
                self.m.w32(0x6A6F04, (eax));
                ebx = 0;
                fl_a = 0; fl_b = 0;
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                edx = esi.wrapping_add(0x74);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x1B0), (eax));
                self.m.w32(esi.wrapping_add(0x1B4), (eax));
                self.m.w32(esi.wrapping_add(0x4C), (ebx));
                self.m.w32(esi.wrapping_add(0x50), (ebx));
                self.m.w32(esi.wrapping_add(0x54), (ebx));
                self.m.w32(esi.wrapping_add(0x58), (ebx));
                self.m.w32(esi.wrapping_add(0x5C), (ebx));
                self.m.w32(esi.wrapping_add(0x60), (ebx));
                self.m.w32(esi.wrapping_add(0x68), (ebx));
                self.m.w32(esi.wrapping_add(0x6C), (ebx));
                self.m.w32(esi.wrapping_add(0x3C), (ebx));
                self.m.w32(esi.wrapping_add(0x40), (ebx));
                self.m.w32(esi.wrapping_add(0x44), (ebx));
                self.m.w32(esi.wrapping_add(0x48), (ebx));
                ecx = self.m.r32(ebp.wrapping_add(4));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x24));
                edx = esi.wrapping_add(0x70);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x20; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5677D8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5677D8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x567770, 0x5677D8);
                ecx = self.m.r32(ebp.wrapping_add(4));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x14));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5677E4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5677E4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x567770, 0x5677E4);
                ecx = esp.wrapping_add(0x14);
                self.m.w8(esp.wrapping_add(0x14), (0x20) as u8);
                self.m.w8(esp.wrapping_add(0x15), (0x20) as u8);
                self.m.w8(esp.wrapping_add(0x16), (0x20) as u8);
                self.m.w8(esp.wrapping_add(0x17), ((ebx & 0xFF)) as u8);
                edx = self.m.r32(esp.wrapping_add(0x14));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x567808);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541340(&mut r) { self.gen_bt.push(0x567808); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x567770, 0x567808);
                self.m.w32(esi.wrapping_add(0x1C0), (eax));
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x1B8), (eax));
                self.m.w32(esi.wrapping_add(0x1BC), (ebx));
                self.m.w32(esi.wrapping_add(0x1DC), (ebx));
                self.m.w32(esi.wrapping_add(0x1D4), (ebx));
                self.m.w32(esi.wrapping_add(0x1D8), (ebx));
                self.m.w8(esi.wrapping_add(0x1D0), ((ebx & 0xFF)) as u8);
                self.m.w32(esi.wrapping_add(0x1C8), (ebx));
                edi = 1;
                self.m.w32(esi.wrapping_add(0x1CC), (edi));
                self.m.w32(esi.wrapping_add(0x1E0), (ebx));
                self.m.w16(esi.wrapping_add(0x1E4), ((ebx & 0xFFFF)) as u16);
                ecx = self.m.r32(ebp.wrapping_add(0x24));
                fl_a = (((self.m.r8(ecx.wrapping_add(0xDB08)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x5678DD; continue; }
                pc = 0x56785E;
                continue;
            }
            0x56785E => {
                eax = (self.m.r8(ecx.wrapping_add(0xD0BC)) as u32);
                self.m.w32(esi.wrapping_add(0x38), (eax));
                eax = self.m.r32(ebp.wrapping_add(0x24));
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((self.m.r8(eax.wrapping_add(0x44C)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a <= fl_b { pc = 0x5678A7; continue; }
                pc = 0x567875;
                continue;
            }
            0x567875 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x567877;
                continue;
            }
            0x567877 => {
                edi = (self.m.r8(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x451)) as u32);
                eax = (((self.m.r8(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x453)) as u32) as u8 as i8 as i32) as u32);
                self.m.w32(esi.wrapping_add(eax.wrapping_mul(4)).wrapping_add(8), (edi));
                eax = self.m.r32(ebp.wrapping_add(0x24));
                edi = (self.m.r8(eax.wrapping_add(0x44C)) as u32);
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                let addo = 0xBB8;
                ecx = ecx.wrapping_add(0xBB8);
                fl_a = ecx; fl_b = addo;
                fl_a = edx; fl_b = edi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x567877; continue; }
                pc = 0x5678A2;
                continue;
            }
            0x5678A2 => {
                edi = 1;
                pc = 0x5678A7;
                continue;
            }
            0x5678A7 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(0x38)); fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5678C5; continue; }
                pc = 0x5678AE;
                continue;
            }
            0x5678AE => {
                ecx = esi.wrapping_add(0x20);
                pc = 0x5678B1;
                continue;
            }
            0x5678B1 => {
                self.m.w32(ecx, (eax));
                self.m.w8(esi.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x1E0), (1) as u8);
                let addo = edi;
                eax = eax.wrapping_add(edi);
                fl_a = eax; fl_b = addo;
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(0x38));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5678B1; continue; }
                pc = 0x5678C5;
                continue;
            }
            0x5678C5 => {
                fl_a = self.m.r32(esi.wrapping_add(0x38)); fl_b = edi;
                self.m.w32(esi.wrapping_add(4), (ebx));
                ecx = (ecx & !0xFF) | ((((fl_a as i32) > (fl_b as i32)) as u32) & 0xFF);
                self.m.w8(esi.wrapping_add(0x1C4), ((ecx & 0xFF)) as u8);
                eax = esi;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5678DD => {
                self.m.w32(esi.wrapping_add(4), (eax));
                self.m.w32(esi.wrapping_add(8), (eax));
                self.m.w32(esi.wrapping_add(0xC), (eax));
                self.m.w32(esi.wrapping_add(0x10), (eax));
                self.m.w32(esi.wrapping_add(0x14), (eax));
                self.m.w32(esi.wrapping_add(0x18), (eax));
                self.m.w32(esi.wrapping_add(0x1C), (eax));
                self.m.w32(esi.wrapping_add(0x38), (ebx));
                eax = self.m.r32(ebp.wrapping_add(0x24));
                fl_a = (((self.m.r8(eax.wrapping_add(0x44C)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                self.m.w32(esp.wrapping_add(0x14), (ebx));
                if fl_a <= fl_b { pc = 0x56795E; continue; }
                pc = 0x567904;
                continue;
            }
            0x567904 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x567906;
                continue;
            }
            0x567906 => {
                edx = self.m.r32(ebp.wrapping_add(0x24));
                edx = (self.m.r8(ecx.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x451)) as u32);
                eax = (((self.m.r8(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x453)) as u32) as u8 as i8 as i32) as u32);
                self.m.w32(esi.wrapping_add(eax.wrapping_mul(4)).wrapping_add(8), (edx));
                edi = self.m.r32(ebp.wrapping_add(0x24));
                edx = (edx & !0xFF) | (((self.m.r8(ecx.wrapping_add(edi.wrapping_mul(1)).wrapping_add(0x450)) as u32)) & 0xFF);
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = (((self.m.r8(edi.wrapping_add(0xD9DC)) as u32)) & 0xFF);
                if fl_a != fl_b { pc = 0x56793A; continue; }
                pc = 0x56792F;
                continue;
            }
            0x56792F => {
                self.m.w32(esi.wrapping_add(4), (ebx));
                self.m.w8(esi.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x1E0), (1) as u8);
                pc = 0x56793A;
                continue;
            }
            0x56793A => {
                eax = self.m.r32(ebp.wrapping_add(0x24));
                edx = self.m.r32(esp.wrapping_add(0x14));
                edi = (self.m.r8(eax.wrapping_add(0x44C)) as u32);
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                let addo = 0xBB8;
                ecx = ecx.wrapping_add(0xBB8);
                fl_a = ecx; fl_b = addo;
                fl_a = edx; fl_b = edi;
                self.m.w32(esp.wrapping_add(0x14), (edx));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x567906; continue; }
                pc = 0x567959;
                continue;
            }
            0x567959 => {
                edi = 1;
                pc = 0x56795E;
                continue;
            }
            0x56795E => {
                ecx = self.m.r32(ebp.wrapping_add(0x24));
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((self.m.r8(ecx.wrapping_add(0xD0BC)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a <= fl_b { pc = 0x567993; continue; }
                pc = 0x56796B;
                continue;
            }
            0x56796B => {
                pc = 0x567970;
                continue;
            }
            0x567970 => {
                fl_a = (((self.m.r8(esi.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x1E0)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x567983; continue; }
                pc = 0x567979;
                continue;
            }
            0x567979 => {
                edx = self.m.r32(esi.wrapping_add(0x38));
                self.m.w32(esi.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x20), (eax));
                let addo = edi;
                { let v = (self.m.r32(esi.wrapping_add(0x38)).wrapping_add(edi)); self.m.w32(esi.wrapping_add(0x38), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x38)); fl_b = addo;
                pc = 0x567983;
                continue;
            }
            0x567983 => {
                ecx = self.m.r32(ebp.wrapping_add(0x24));
                edx = (self.m.r8(ecx.wrapping_add(0xD0BC)) as u32);
                let addo = edi;
                eax = eax.wrapping_add(edi);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = edx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x567970; continue; }
                pc = 0x567993;
                continue;
            }
            0x567993 => {
                ebp = self.m.r32(ebp.wrapping_add(0x24));
                fl_a = (((self.m.r8(ebp.wrapping_add(0xDB08)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a != fl_b { pc = 0x5679A7; continue; }
                pc = 0x56799E;
                continue;
            }
            0x56799E => {
                fl_a = self.m.r32(ebp.wrapping_add(0xD778)); fl_b = 0x33;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5679AE; continue; }
                pc = 0x5679A7;
                continue;
            }
            0x5679A7 => {
                fl_a = self.m.r32(esi.wrapping_add(0x38)); fl_b = edi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5679AE; continue; }
                pc = 0x5679AC;
                continue;
            }
            0x5679AC => {
                ebx = edi;
                pc = 0x5679AE;
                continue;
            }
            0x5679AE => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w8(esi.wrapping_add(0x1C4), ((ebx & 0xFF)) as u8);
                eax = esi;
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

    /// WA 0x5679c0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5679c0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5679C0, 0);
        let mut pc = 0x5679C0u32;
        loop {
            match pc {
            0x5679C0 => {
                ecx = self.m.r32(eax.wrapping_add(4));
                edx = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0x20));
                edx = edx.wrapping_mul(0x8E);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(8));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(eax);
                let addo = ebx;
                edx = edx.wrapping_add(ebx);
                fl_a = edx; fl_b = addo;
                fl_a = self.m.r32(esi.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x65F8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5679EB; continue; }
                pc = 0x5679E1;
                continue;
            }
            0x5679E1 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5679EB => {
                fl_a = ebx; fl_b = 0x43;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5679F5; continue; }
                pc = 0x5679F0;
                continue;
            }
            0x5679F0 => {
                fl_a = ebx; fl_b = 0x46;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5679E1; continue; }
                pc = 0x5679F5;
                continue;
            }
            0x5679F5 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(eax.wrapping_add(0x1C8));
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x567A90; continue; }
                pc = 0x567A04;
                continue;
            }
            0x567A04 => {
                fl_a = ebx; fl_b = 0x3B;
                if fl_a != fl_b { pc = 0x567A1A; continue; }
                pc = 0x567A09;
                continue;
            }
            0x567A09 => {
                ecx = esi.wrapping_add(0x4628);
                eax = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x567A16);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5225a0(&mut r) { self.gen_bt.push(0x567A16); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5679C0, 0x567A16);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x567A85; continue; }
                pc = 0x567A1A;
                continue;
            }
            0x567A1A => {
                eax = ebx;
                eax = eax.wrapping_mul(0x1D0);
                let addo = self.m.r32(esi.wrapping_add(0x510));
                eax = eax.wrapping_add(self.m.r32(esi.wrapping_add(0x510)));
                fl_a = eax; fl_b = addo;
                fl_a = self.m.r32(eax.wrapping_add(0x30)); fl_b = 4;
                if fl_a != fl_b { pc = 0x567A5B; continue; }
                pc = 0x567A2E;
                continue;
            }
            0x567A2E => {
                fl_a = self.m.r32(eax.wrapping_add(0x34)); fl_b = 0x13;
                if fl_a != fl_b { pc = 0x567A5B; continue; }
                pc = 0x567A34;
                continue;
            }
            0x567A34 => {
                ecx = self.m.r32(esi.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 0x1D;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x567A5B; continue; }
                pc = 0x567A40;
                continue;
            }
            0x567A40 => {
                ecx = self.m.r32(eax.wrapping_add(0x3C));
                eax = edi;
                eax = eax.wrapping_mul(0x51C);
                edx = 1;
                edx = edx.wrapping_shl((ecx & 0xFF) & 31);
                fl_a = edx; fl_b = 0;
                fl_a = self.m.r32(eax.wrapping_add(esi.wrapping_mul(1)).wrapping_add(0x4628)) & edx; fl_b = 0;
                if fl_a != 0 { pc = 0x567A85; continue; }
                pc = 0x567A5B;
                continue;
            }
            0x567A5B => {
                fl_a = ebx; fl_b = 0x28;
                if fl_a == fl_b { pc = 0x567A90; continue; }
                pc = 0x567A60;
                continue;
            }
            0x567A60 => {
                eax = edi;
                eax = eax.wrapping_mul(0x51C);
                ecx = self.m.r32(eax.wrapping_add(esi.wrapping_mul(1)).wrapping_add(0x4620));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x567A85; continue; }
                pc = 0x567A73;
                continue;
            }
            0x567A73 => {
                ecx = ecx.wrapping_mul(0x9C);
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                fl_a = self.m.r32(ecx.wrapping_add(esi.wrapping_mul(1)).wrapping_add(0x4090)); fl_b = 0x64;
                if fl_a != fl_b { pc = 0x567A90; continue; }
                pc = 0x567A85;
                continue;
            }
            0x567A85 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x567A90 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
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

    /// WA 0x567aa0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_567aa0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x567AA0, 0);
        let mut pc = 0x567AA0u32;
        loop {
            match pc {
            0x567AA0 => {
                eax = self.m.r32(esp.wrapping_add(8));
                fl_a = esp; fl_b = 0x1C;
                esp = esp.wrapping_sub(0x1C);
                fl_a = (((self.m.r8(edi.wrapping_add(0x1C4)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == fl_b { pc = 0x567B68; continue; }
                pc = 0x567AB7;
                continue;
            }
            0x567AB7 => {
                fl_a = eax; fl_b = 0x10;
                if fl_a != fl_b { pc = 0x567B68; continue; }
                pc = 0x567AC0;
                continue;
            }
            0x567AC0 => {
                eax = self.m.r32(esp.wrapping_add(0x2C));
                fl_a = eax; fl_b = 5;
                if fl_a > fl_b { pc = 0x567F74; continue; }
                pc = 0x567ACD;
                continue;
            }
            0x567ACD => {
                esi = eax;
                esi = esi.wrapping_mul(0x1D);
                fl_a = esi; fl_b = 3;
                esi = esi.wrapping_sub(3);
                fl_a = self.m.r32(esp.wrapping_add(0x34)); fl_b = 0;
                if fl_a == fl_b { pc = 0x567AEB; continue; }
                pc = 0x567ADC;
                continue;
            }
            0x567ADC => {
                fl_a = eax; fl_b = self.m.r32(edi.wrapping_add(0x38));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x567AEB; continue; }
                pc = 0x567AE1;
                continue;
            }
            0x567AE1 => {
                ecx = self.m.r32(edi);
                ebx = self.m.r32(ecx.wrapping_add(0x732C));
                pc = 0x567AF3;
                continue;
            }
            0x567AEB => {
                ecx = self.m.r32(edi);
                ebx = self.m.r32(ecx.wrapping_add(0x7328));
                pc = 0x567AF3;
                continue;
            }
            0x567AF3 => {
                edx = self.m.r32(edi.wrapping_add(0x50));
                ecx = self.m.r32(ecx.wrapping_add(0x138));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = edx; fl_b = 0x14;
                edx = edx.wrapping_sub(0x14);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esi.wrapping_add(6);
                eax = esi.wrapping_add(0x20);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x567B0F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f67f0(&mut r) { self.gen_bt.push(0x567B0F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x567AA0, 0x567B0F);
                edx = self.m.r32(edi.wrapping_add(0x50));
                eax = self.m.r32(edi);
                ecx = self.m.r32(eax.wrapping_add(0x138));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = edx; fl_b = 4;
                edx = edx.wrapping_sub(4);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi.wrapping_add(0x20);
                edx = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x567B2A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f67f0(&mut r) { self.gen_bt.push(0x567B2A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x567AA0, 0x567B2A);
                ecx = self.m.r32(edi.wrapping_add(0x50));
                eax = ecx.wrapping_sub(4);
                edx = ecx.wrapping_sub(0x14);
                ecx = self.m.r32(edi);
                ecx = self.m.r32(ecx.wrapping_add(0x138));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x567B43);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f68a0(&mut r) { self.gen_bt.push(0x567B43); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x567AA0, 0x567B43);
                ecx = self.m.r32(edi.wrapping_add(0x50));
                eax = ecx.wrapping_sub(4);
                edx = ecx.wrapping_sub(0x14);
                ecx = self.m.r32(edi);
                ecx = self.m.r32(ecx.wrapping_add(0x138));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x1F;
                esi = esi.wrapping_add(0x1F);
                fl_a = esi; fl_b = addo;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x567B5F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f68a0(&mut r) { self.gen_bt.push(0x567B5F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x567AA0, 0x567B5F);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x1C;
                esp = esp.wrapping_add(0x1C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x567B68 => {
                ecx = self.m.r32(esp.wrapping_add(0x2C));
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x567F74; continue; }
                pc = 0x567B74;
                continue;
            }
            0x567B74 => {
                fl_a = ecx; fl_b = self.m.r32(edi.wrapping_add(0x1B0));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x567F74; continue; }
                pc = 0x567B80;
                continue;
            }
            0x567B80 => {
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x567F74; continue; }
                pc = 0x567B88;
                continue;
            }
            0x567B88 => {
                fl_a = eax; fl_b = self.m.r32(edi.wrapping_add(0x1B4));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x567F74; continue; }
                pc = 0x567B94;
                continue;
            }
            0x567B94 => {
                esi = self.m.r32(edi.wrapping_add(0x6C));
                ebx = ecx;
                ebx = ebx.wrapping_mul(0x1D);
                let addo = self.m.r32(edi.wrapping_add(0x68));
                ebx = ebx.wrapping_add(self.m.r32(edi.wrapping_add(0x68)));
                fl_a = ebx; fl_b = addo;
                edx = eax;
                edx = edx.wrapping_mul(0x1D);
                fl_a = self.m.r32(esp.wrapping_add(0x34)); fl_b = 0;
                ebp = esi.wrapping_add(edx.wrapping_mul(1)).wrapping_add(4);
                self.m.w32(esp.wrapping_add(0x14), (ebx));
                self.m.w32(esp.wrapping_add(0x10), (ebp));
                if fl_a == fl_b { pc = 0x567C14; continue; }
                pc = 0x567BB7;
                continue;
            }
            0x567BB7 => {
                let addo = 6;
                eax = eax.wrapping_add(6);
                fl_a = eax; fl_b = addo;
                ecx = ecx.wrapping_add(eax.wrapping_mul(4));
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                esi = self.m.r32(edi.wrapping_add(ecx.wrapping_mul(4)));
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x567C0A; continue; }
                pc = 0x567BC6;
                continue;
            }
            0x567BC6 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x567BCE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5679c0(&mut r) { self.gen_bt.push(0x567BCE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x567AA0, 0x567BCE);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x567C0A; continue; }
                pc = 0x567BD2;
                continue;
            }
            0x567BD2 => {
                ecx = self.m.r32(edi);
                edx = (self.m.r8(ecx.wrapping_add(0x7E3F)) as u32);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x567BE3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_565960(&mut r) { self.gen_bt.push(0x567BE3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x567AA0, 0x567BE3);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x567BEF; continue; }
                pc = 0x567BE7;
                continue;
            }
            0x567BE7 => {
                esi = self.m.r32(ecx.wrapping_add(0x730C));
                pc = 0x567C1C;
                continue;
            }
            0x567BEF => {
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x567BF6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5659d0(&mut r) { self.gen_bt.push(0x567BF6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x567AA0, 0x567BF6);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x567C02; continue; }
                pc = 0x567BFA;
                continue;
            }
            0x567BFA => {
                esi = self.m.r32(ecx.wrapping_add(0x7310));
                pc = 0x567C1C;
                continue;
            }
            0x567C02 => {
                esi = self.m.r32(ecx.wrapping_add(0x732C));
                pc = 0x567C1C;
                continue;
            }
            0x567C0A => {
                ecx = self.m.r32(edi);
                esi = self.m.r32(ecx.wrapping_add(0x7324));
                pc = 0x567C1C;
                continue;
            }
            0x567C14 => {
                ecx = self.m.r32(edi);
                esi = self.m.r32(ecx.wrapping_add(0x7328));
                pc = 0x567C1C;
                continue;
            }
            0x567C1C => {
                ecx = self.m.r32(ecx.wrapping_add(0x138));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0xFFFFFFFF;
                ebp = ebp.wrapping_add(0xFFFFFFFF);
                fl_a = ebp; fl_b = addo;
                eax = ebx.wrapping_add(0x19);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0xFFFFFFFF;
                ebx = ebx.wrapping_add(0xFFFFFFFF);
                fl_a = ebx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x567C35);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f67f0(&mut r) { self.gen_bt.push(0x567C35); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x567AA0, 0x567C35);
                eax = self.m.r32(esp.wrapping_add(0x10));
                edx = self.m.r32(edi);
                let addo = 0x18;
                eax = eax.wrapping_add(0x18);
                fl_a = eax; fl_b = addo;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(0x138));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x20));
                let addo = 0x19;
                eax = eax.wrapping_add(0x19);
                fl_a = eax; fl_b = addo;
                edx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x567C55);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f67f0(&mut r) { self.gen_bt.push(0x567C55); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x567AA0, 0x567C55);
                ecx = self.m.r32(edi);
                edx = self.m.r32(ecx.wrapping_add(0x138));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x18));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x18;
                ebx = ebx.wrapping_add(0x18);
                fl_a = ebx; fl_b = addo;
                eax = ebx;
                edx = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x567C70);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f68a0(&mut r) { self.gen_bt.push(0x567C70); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x567AA0, 0x567C70);
                eax = self.m.r32(esp.wrapping_add(0x14));
                ecx = self.m.r32(edi);
                edx = self.m.r32(ecx.wrapping_add(0x138));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x18;
                eax = eax.wrapping_add(0x18);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx;
                edx = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x567C8B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f68a0(&mut r) { self.gen_bt.push(0x567C8B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x567AA0, 0x567C8B);
                ebp = self.m.r32(esp.wrapping_add(0x30));
                ecx = self.m.r32(esp.wrapping_add(0x2C));
                eax = ebp.wrapping_add(6);
                edx = ecx.wrapping_add(eax.wrapping_mul(4));
                let addo = eax;
                edx = edx.wrapping_add(eax);
                fl_a = edx; fl_b = addo;
                fl_a = self.m.r32(edi.wrapping_add(edx.wrapping_mul(4))); fl_b = 0;
                eax = edi.wrapping_add(edx.wrapping_mul(4));
                self.m.w32(esp.wrapping_add(0x24), (eax));
                ecx = edi;
                if fl_a != fl_b { pc = 0x567D08; continue; }
                pc = 0x567CAA;
                continue;
            }
            0x567CAA => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x567CAF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5694f0(&mut r) { self.gen_bt.push(0x567CAF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x567AA0, 0x567CAF);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x567F74; continue; }
                pc = 0x567CB7;
                continue;
            }
            0x567CB7 => {
                ebx = ebx | 0xFFFFFFFF;
                fl_a = ebx; fl_b = 0;
                pc = 0x567CC0;
                continue;
            }
            0x567CC0 => {
                esi = esi | 0xFFFFFFFF;
                fl_a = esi; fl_b = 0;
                pc = 0x567CC3;
                continue;
            }
            0x567CC3 => {
                eax = esi;
                eax = eax ^ ebx;
                fl_a = eax; fl_b = 0;
                fl_a = (((eax & 0xFF) & 1) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x567CEF; continue; }
                pc = 0x567CCB;
                continue;
            }
            0x567CCB => {
                eax = self.m.r32(edi.wrapping_add(0x1C0));
                ecx = self.m.r32(edi);
                ecx = self.m.r32(ecx.wrapping_add(0x138));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x14));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x14));
                let addo = esi;
                eax = eax.wrapping_add(esi);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x1C));
                let addo = ebx;
                eax = eax.wrapping_add(ebx);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x567CEF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x567CEF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x567AA0, 0x567CEF);
                pc = 0x567CEF;
                continue;
            }
            0x567CEF => {
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = esi; fl_b = 0x19;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x567CC3; continue; }
                pc = 0x567CF7;
                continue;
            }
            0x567CF7 => {
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                fl_a = ebx; fl_b = 0x19;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x567CC0; continue; }
                pc = 0x567CFF;
                continue;
            }
            0x567CFF => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x1C;
                esp = esp.wrapping_add(0x1C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x567D08 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x567D0D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5694f0(&mut r) { self.gen_bt.push(0x567D0D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x567AA0, 0x567D0D);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x567D56; continue; }
                pc = 0x567D11;
                continue;
            }
            0x567D11 => {
                ebx = 3;
                pc = 0x567D16;
                continue;
            }
            0x567D16 => {
                esi = esi | 0xFFFFFFFF;
                fl_a = esi; fl_b = 0;
                pc = 0x567D20;
                continue;
            }
            0x567D20 => {
                eax = esi;
                eax = eax ^ ebx;
                fl_a = eax; fl_b = 0;
                fl_a = (((eax & 0xFF) & 1) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x567D46; continue; }
                pc = 0x567D28;
                continue;
            }
            0x567D28 => {
                eax = self.m.r32(edi.wrapping_add(0x1C0));
                ecx = self.m.r32(edi);
                ecx = self.m.r32(ecx.wrapping_add(0x138));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x14));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x14));
                let addo = esi;
                eax = eax.wrapping_add(esi);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x567D46);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x567D46); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x567AA0, 0x567D46);
                pc = 0x567D46;
                continue;
            }
            0x567D46 => {
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = esi; fl_b = 0x19;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x567D20; continue; }
                pc = 0x567D4E;
                continue;
            }
            0x567D4E => {
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                fl_a = ebx; fl_b = 0x1D;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x567D16; continue; }
                pc = 0x567D56;
                continue;
            }
            0x567D56 => {
                eax = self.m.r32(edi);
                ecx = self.m.r32(eax.wrapping_add(4));
                eax = self.m.r32(eax.wrapping_add(0x138));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x1C));
                esi = esp.wrapping_add(0x18);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = esp.wrapping_add(0x20);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(edi.wrapping_add(ebp.wrapping_mul(4)).wrapping_add(0x17C));
                esi = self.m.r32(esi.wrapping_mul(4).wrapping_add(0x6A6F04));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x1C));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(edi.wrapping_add(0x64));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x4C));
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                eax = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                let addo = 8;
                eax = eax.wrapping_add(8);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x567D97);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x567D97); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x567AA0, 0x567D97);
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x567D9E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5694f0(&mut r) { self.gen_bt.push(0x567D9E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x567AA0, 0x567D9E);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x567E70; continue; }
                pc = 0x567DA6;
                continue;
            }
            0x567DA6 => {
                eax = self.m.r32(edi);
                ecx = self.m.r32(eax.wrapping_add(4));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x14));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x567DB4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x567DB4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x567AA0, 0x567DB4);
                esi = self.m.r32(edi.wrapping_add(0x64));
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                edx = esi.wrapping_add(ecx.wrapping_mul(1));
                fl_a = esi; fl_b = edx;
                self.m.w32(esp.wrapping_add(0x2C), (eax));
                self.m.w8(esp.wrapping_add(0x30), (0) as u8);
                self.m.w8(esp.wrapping_add(0x31), (0) as u8);
                self.m.w8(esp.wrapping_add(0x32), (0) as u8);
                self.m.w8(esp.wrapping_add(0x33), (0) as u8);
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x567E70; continue; }
                pc = 0x567DDE;
                continue;
            }
            0x567DDE => {
                pc = 0x567DE0;
                continue;
            }
            0x567DE0 => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esp.wrapping_add(0x18)); fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x567E5E; continue; }
                pc = 0x567DE8;
                continue;
            }
            0x567DE8 => {
                eax = ebx;
                eax = eax ^ esi;
                fl_a = eax; fl_b = 0;
                fl_a = (((eax & 0xFF) & 1) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x567E55; continue; }
                pc = 0x567DF0;
                continue;
            }
            0x567DF0 => {
                ecx = self.m.r32(edi);
                edx = self.m.r32(esp.wrapping_add(0x10));
                ecx = self.m.r32(ecx.wrapping_add(0x138));
                eax = self.m.r32(ecx);
                ebp = ebx.wrapping_add(edx.wrapping_mul(1));
                edx = self.m.r32(eax.wrapping_add(0x10));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x567E08);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x567E08); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x567AA0, 0x567E08);
                ecx = self.m.r32(esp.wrapping_add(0x2C));
                edx = (((self.m.r16(ecx) as u32) as u16 as i16 as i32) as u32);
                fl_a = eax; fl_b = edx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x567E2D; continue; }
                pc = 0x567E13;
                continue;
            }
            0x567E13 => {
                edx = (((self.m.r16(ecx.wrapping_add(2)) as u32) as u16 as i16 as i32) as u32);
                fl_a = eax; fl_b = edx;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x567E2D; continue; }
                pc = 0x567E1B;
                continue;
            }
            0x567E1B => {
                fl_a = (((self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x404)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x567E2D; continue; }
                pc = 0x567E25;
                continue;
            }
            0x567E25 => {
                eax = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(4)).wrapping_add(4));
                self.m.w32(esp.wrapping_add(0x20), (eax));
                pc = 0x567E2D;
                continue;
            }
            0x567E2D => {
                ecx = self.m.r32(esp.wrapping_add(0x30));
                ecx = ecx ^ self.m.r32(esp.wrapping_add(0x20));
                fl_a = ecx; fl_b = 0;
                fl_a = ecx & 0xFFFFFF; fl_b = 0;
                if fl_a != 0 { pc = 0x567E55; continue; }
                pc = 0x567E3D;
                continue;
            }
            0x567E3D => {
                edx = self.m.r32(edi);
                ecx = self.m.r32(edx.wrapping_add(0x138));
                edx = self.m.r32(edi.wrapping_add(0x1C0));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x14));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x567E55);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x567E55); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x567AA0, 0x567E55);
                pc = 0x567E55;
                continue;
            }
            0x567E55 => {
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                fl_a = ebx; fl_b = self.m.r32(esp.wrapping_add(0x18));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x567DE8; continue; }
                pc = 0x567E5E;
                continue;
            }
            0x567E5E => {
                ecx = self.m.r32(edi.wrapping_add(0x64));
                let addo = self.m.r32(esp.wrapping_add(0x1C));
                ecx = ecx.wrapping_add(self.m.r32(esp.wrapping_add(0x1C)));
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = esi; fl_b = ecx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x567DE0; continue; }
                pc = 0x567E70;
                continue;
            }
            0x567E70 => {
                edx = self.m.r32(esp.wrapping_add(0x24));
                ebx = self.m.r32(edx);
                eax = self.m.r32(esp.wrapping_add(0x34));
                esi = self.m.r32(edi);
                ecx = eax.wrapping_add(ebx.wrapping_mul(2));
                ebp = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0x144)); fl_b = ebp;
                if fl_a == fl_b { pc = 0x567F74; continue; }
                pc = 0x567E8E;
                continue;
            }
            0x567E8E => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x567E96);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5679c0(&mut r) { self.gen_bt.push(0x567E96); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x567AA0, 0x567E96);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x567E9E; continue; }
                pc = 0x567E9A;
                continue;
            }
            0x567E9A => {
                self.m.w32(esp.wrapping_add(0x34), (ebp));
                pc = 0x567E9E;
                continue;
            }
            0x567E9E => {
                edx = self.m.r32(esp.wrapping_add(0x34));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edx.wrapping_add(ebx.wrapping_mul(2));
                ecx = self.m.r32(esi.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x144));
                edx = self.m.r32(esp.wrapping_add(0x20));
                eax = self.m.r32(esp.wrapping_add(0x24));
                esi = self.m.r32(esi.wrapping_add(0x138));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x18; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x18; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x567ECC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6910(&mut r) { self.gen_bt.push(0x567ECC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x567AA0, 0x567ECC);
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x567ED3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5694f0(&mut r) { self.gen_bt.push(0x567ED3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x567AA0, 0x567ED3);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x567F29; continue; }
                pc = 0x567ED7;
                continue;
            }
            0x567ED7 => {
                ebp = ebp | 0xFFFFFFFF;
                fl_a = ebp; fl_b = 0;
                pc = 0x567EE0;
                continue;
            }
            0x567EE0 => {
                esi = esi | 0xFFFFFFFF;
                fl_a = esi; fl_b = 0;
                pc = 0x567EE3;
                continue;
            }
            0x567EE3 => {
                ecx = esi;
                ecx = ecx ^ ebp;
                fl_a = ecx; fl_b = 0;
                fl_a = (((ecx & 0xFF) & 1) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x567F10; continue; }
                pc = 0x567EEC;
                continue;
            }
            0x567EEC => {
                edx = self.m.r32(edi);
                ecx = self.m.r32(edx.wrapping_add(0x138));
                edx = self.m.r32(edi.wrapping_add(0x1C0));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x14));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x14));
                let addo = esi;
                edx = edx.wrapping_add(esi);
                fl_a = edx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x1C));
                let addo = ebp;
                edx = edx.wrapping_add(ebp);
                fl_a = edx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x567F10);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x567F10); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x567AA0, 0x567F10);
                pc = 0x567F10;
                continue;
            }
            0x567F10 => {
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = esi; fl_b = 0x19;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x567EE3; continue; }
                pc = 0x567F18;
                continue;
            }
            0x567F18 => {
                let addo = 1;
                ebp = ebp.wrapping_add(1);
                fl_a = ebp; fl_b = addo;
                fl_a = ebp; fl_b = 0x19;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x567EE0; continue; }
                pc = 0x567F20;
                continue;
            }
            0x567F20 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x1C;
                esp = esp.wrapping_add(0x1C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x567F29 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x567F31);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5679c0(&mut r) { self.gen_bt.push(0x567F31); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x567AA0, 0x567F31);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x567F74; continue; }
                pc = 0x567F35;
                continue;
            }
            0x567F35 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x567F37;
                continue;
            }
            0x567F37 => {
                ecx = esi;
                ecx = ecx ^ ebp;
                fl_a = ecx; fl_b = 0;
                fl_a = (((ecx & 0xFF) & 1) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x567F64; continue; }
                pc = 0x567F40;
                continue;
            }
            0x567F40 => {
                eax = self.m.r32(edi);
                ecx = self.m.r32(eax.wrapping_add(0x138));
                eax = self.m.r32(eax.wrapping_add(0x7328));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x14));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x14));
                let addo = esi;
                eax = eax.wrapping_add(esi);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x1C));
                let addo = ebp;
                eax = eax.wrapping_add(ebp);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x567F64);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x567F64); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x567AA0, 0x567F64);
                pc = 0x567F64;
                continue;
            }
            0x567F64 => {
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = esi; fl_b = 0x18;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x567F37; continue; }
                pc = 0x567F6C;
                continue;
            }
            0x567F6C => {
                let addo = 1;
                ebp = ebp.wrapping_add(1);
                fl_a = ebp; fl_b = addo;
                fl_a = ebp; fl_b = 0x18;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x567F35; continue; }
                pc = 0x567F74;
                continue;
            }
            0x567F74 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x1C;
                esp = esp.wrapping_add(0x1C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x567f80 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_567f80(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x567F80, 0);
        let mut pc = 0x567F80u32;
        loop {
            match pc {
            0x567F80 => {
                eax = self.m.r32(esi.wrapping_add(0x74));
                fl_a = esp; fl_b = 0x10;
                esp = esp.wrapping_sub(0x10);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esi.wrapping_add(0x50));
                fl_a = ebx; fl_b = eax;
                ebx = ebx.wrapping_sub(eax);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = ebx; fl_b = 3;
                ebx = ebx.wrapping_sub(3);
                fl_a = (((self.m.r8(esi.wrapping_add(0x1C4)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == fl_b { pc = 0x567F9D; continue; }
                pc = 0x567F9A;
                continue;
            }
            0x567F9A => {
                fl_a = ebx; fl_b = 0x15;
                ebx = ebx.wrapping_sub(0x15);
                pc = 0x567F9D;
                continue;
            }
            0x567F9D => {
                ecx = self.m.r32(esi);
                edx = self.m.r32(ecx.wrapping_add(0x7328));
                ecx = self.m.r32(ecx.wrapping_add(0x138));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = ebx;
                eax = eax.wrapping_add(ebx);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x4C));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = eax; fl_b = 3;
                eax = eax.wrapping_sub(3);
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x567FBD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f66e0(&mut r) { self.gen_bt.push(0x567FBD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x567F80, 0x567FBD);
                fl_a = (((self.m.r8(esi.wrapping_add(0x1D0)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x567FEC; continue; }
                pc = 0x567FC6;
                continue;
            }
            0x567FC6 => {
                eax = self.m.r32(esi.wrapping_add(0x1C8));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x567FEC; continue; }
                pc = 0x567FD0;
                continue;
            }
            0x567FD0 => {
                ecx = self.m.r32(esi);
                eax = eax.wrapping_mul(0xBB8);
                edx = self.m.r32(ecx.wrapping_add(0x24));
                eax = (((self.m.r8(eax.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(0x765)) as u32) as u8 as i8 as i32) as u32);
                ecx = self.m.r32(esi.wrapping_add(4));
                fl_a = self.m.r32(esi.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0x20)); fl_b = eax;
                if fl_a == fl_b { pc = 0x56803F; continue; }
                pc = 0x567FEC;
                continue;
            }
            0x567FEC => {
                edx = self.m.r32(esi.wrapping_add(0x4C));
                ebp = 3;
                fl_a = edx; fl_b = ebp;
                edx = edx.wrapping_sub(ebp);
                fl_a = edx; fl_b = ebp;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x56803F; continue; }
                pc = 0x567FFA;
                continue;
            }
            0x567FFA => {
                pc = 0x568000;
                continue;
            }
            0x568000 => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(0x74)); fl_b = edi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x568032; continue; }
                pc = 0x568007;
                continue;
            }
            0x568007 => {
                eax = edi;
                eax = eax ^ ebp;
                fl_a = eax; fl_b = 0;
                fl_a = (((eax & 0xFF) & 1) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x56802A; continue; }
                pc = 0x56800F;
                continue;
            }
            0x56800F => {
                eax = self.m.r32(esi.wrapping_add(0x1C0));
                ecx = self.m.r32(esi);
                ecx = self.m.r32(ecx.wrapping_add(0x138));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x14));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edi.wrapping_add(ebx.wrapping_mul(1));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56802A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56802A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x567F80, 0x56802A);
                pc = 0x56802A;
                continue;
            }
            0x56802A => {
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = edi; fl_b = self.m.r32(esi.wrapping_add(0x74));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x568007; continue; }
                pc = 0x568032;
                continue;
            }
            0x568032 => {
                eax = self.m.r32(esi.wrapping_add(0x4C));
                let addo = 1;
                ebp = ebp.wrapping_add(1);
                fl_a = ebp; fl_b = addo;
                fl_a = eax; fl_b = 3;
                eax = eax.wrapping_sub(3);
                fl_a = ebp; fl_b = eax;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x568000; continue; }
                pc = 0x56803F;
                continue;
            }
            0x56803F => {
                fl_a = (((self.m.r8(esi.wrapping_add(0x1C4)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                eax = self.m.r32(esp.wrapping_add(0x24));
                if fl_a == fl_b { pc = 0x568055; continue; }
                pc = 0x56804C;
                continue;
            }
            0x56804C => {
                fl_a = eax; fl_b = 0x10;
                if fl_a == fl_b { pc = 0x568210; continue; }
                pc = 0x568055;
                continue;
            }
            0x568055 => {
                ecx = self.m.r32(esp.wrapping_add(0x20));
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x568210; continue; }
                pc = 0x568061;
                continue;
            }
            0x568061 => {
                fl_a = ecx; fl_b = self.m.r32(esi.wrapping_add(0x1B0));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x568210; continue; }
                pc = 0x56806D;
                continue;
            }
            0x56806D => {
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x568210; continue; }
                pc = 0x568075;
                continue;
            }
            0x568075 => {
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(0x1B4));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x568210; continue; }
                pc = 0x568081;
                continue;
            }
            0x568081 => {
                let addo = 6;
                eax = eax.wrapping_add(6);
                fl_a = eax; fl_b = addo;
                ecx = ecx.wrapping_add(eax.wrapping_mul(4));
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(ecx.wrapping_mul(4)));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x568210; continue; }
                pc = 0x568094;
                continue;
            }
            0x568094 => {
                edx = self.m.r32(esi.wrapping_add(4));
                ecx = self.m.r32(esi.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x20));
                edx = self.m.r32(esi);
                ecx = ecx.wrapping_mul(0x8E);
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                edi = self.m.r32(edx.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0x64DC));
                ecx = self.m.r32(edx.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0x65F8));
                fl_a = ecx & ecx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x18), (edi));
                edi = self.m.r32(esi.wrapping_add(0x64));
                self.m.w32(esp.wrapping_add(0x24), (edi));
                if fl_a == 0 { pc = 0x568126; continue; }
                pc = 0x5680C2;
                continue;
            }
            0x5680C2 => {
                ebp = 0x6644A0;
                if (fl_a as i32) < 0 { pc = 0x5680CE; continue; }
                pc = 0x5680C9;
                continue;
            }
            0x5680C9 => {
                ebp = 0x66A208;
                pc = 0x5680CE;
                continue;
            }
            0x5680CE => {
                edx = self.m.r32(edx.wrapping_add(0x510));
                eax = eax.wrapping_mul(0x1D0);
                eax = self.m.r32(edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(4));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0;
                fl_a = 0; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = 5;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5680F1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5978a0(&mut r) { self.gen_bt.push(0x5680F1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x567F80, 0x5680F1);
                edx = self.m.r32(esi);
                ecx = self.m.r32(edx.wrapping_add(4));
                edx = self.m.r32(edx.wrapping_add(0x138));
                let addo = 0x18;
                esp = esp.wrapping_add(0x18);
                fl_a = esp; fl_b = addo;
                ebp = esp.wrapping_add(0x10);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x24), (eax));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x1C));
                ebp = esp.wrapping_add(0x18);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x28));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x30));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 9;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x568164;
                continue;
            }
            0x568126 => {
                ecx = self.m.r32(edx.wrapping_add(4));
                eax = eax.wrapping_mul(0x1D0);
                ebp = self.m.r32(ecx);
                self.m.w32(esp.wrapping_add(0x20), (ecx));
                ecx = esp.wrapping_add(0x10);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x18);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(edx.wrapping_add(0x510));
                eax = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(4));
                ecx = self.m.r32(esp.wrapping_add(0x2C));
                edx = self.m.r32(edx.wrapping_add(0x138));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_add(0x1C));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x34));
                edi = 0xF;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x568164;
                continue;
            }
            0x568164 => {
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x568166);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x568166); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x567F80, 0x568166);
                ecx = self.m.r32(esp.wrapping_add(0x18));
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x5681B6; continue; }
                pc = 0x56816E;
                continue;
            }
            0x56816E => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                fl_a = 0; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x66A210; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56817E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5978a0(&mut r) { self.gen_bt.push(0x56817E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x567F80, 0x56817E);
                edx = self.m.r32(esi);
                ecx = self.m.r32(edx.wrapping_add(4));
                edx = self.m.r32(edx.wrapping_add(0x138));
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                ebp = esp.wrapping_add(0x10);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x28), (eax));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x1C));
                ebp = esp.wrapping_add(0x18);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x2C));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esi.wrapping_add(0x4C));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = ebp; fl_b = 5;
                ebp = ebp.wrapping_sub(5);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x20000;
                edi = edi.wrapping_add(0x20000);
                fl_a = edi; fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5681B6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5681B6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x567F80, 0x5681B6);
                pc = 0x5681B6;
                continue;
            }
            0x5681B6 => {
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5681BD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5694f0(&mut r) { self.gen_bt.push(0x5681BD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x567F80, 0x5681BD);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x568210; continue; }
                pc = 0x5681C1;
                continue;
            }
            0x5681C1 => {
                ecx = self.m.r32(esi.wrapping_add(0x4C));
                ebp = 3;
                fl_a = ecx; fl_b = ebp;
                ecx = ecx.wrapping_sub(ebp);
                fl_a = ecx; fl_b = ebp;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x568210; continue; }
                pc = 0x5681CF;
                continue;
            }
            0x5681CF => {
                pc = 0x5681D0;
                continue;
            }
            0x5681D0 => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(0x74)); fl_b = edi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x568203; continue; }
                pc = 0x5681D7;
                continue;
            }
            0x5681D7 => {
                edx = edi;
                edx = edx ^ ebp;
                fl_a = edx; fl_b = 0;
                fl_a = (((edx & 0xFF) & 1) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5681FB; continue; }
                pc = 0x5681E0;
                continue;
            }
            0x5681E0 => {
                eax = self.m.r32(esi);
                ecx = self.m.r32(eax.wrapping_add(0x138));
                eax = self.m.r32(esi.wrapping_add(0x1C0));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x14));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edi.wrapping_add(ebx.wrapping_mul(1));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5681FB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5681FB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x567F80, 0x5681FB);
                pc = 0x5681FB;
                continue;
            }
            0x5681FB => {
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = edi; fl_b = self.m.r32(esi.wrapping_add(0x74));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5681D7; continue; }
                pc = 0x568203;
                continue;
            }
            0x568203 => {
                eax = self.m.r32(esi.wrapping_add(0x4C));
                let addo = 1;
                ebp = ebp.wrapping_add(1);
                fl_a = ebp; fl_b = addo;
                fl_a = eax; fl_b = 3;
                eax = eax.wrapping_sub(3);
                fl_a = ebp; fl_b = eax;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5681D0; continue; }
                pc = 0x568210;
                continue;
            }
            0x568210 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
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
