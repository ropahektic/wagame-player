//! Part of wagen.rs (generated: do not edit).

use crate::wa::call::Regs;
use crate::wa::{Gap, Wa};

impl Wa {
    /// WA 0x5344b0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5344b0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5344B0, 0);
        let mut pc = 0x5344B0u32;
        loop {
            match pc {
            0x5344B0 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ecx.wrapping_add(0x464)); fl_b = edx;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ecx.wrapping_add(0x488));
                eax = self.m.r32(esi.wrapping_add(0x7394));
                edx = (edx & !0xFF) | ((((fl_a as i32) >= (fl_b as i32)) as u32) & 0xFF);
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                edx = edx & 0x10000;
                fl_a = edx; fl_b = 0;
                fl_a = eax; fl_b = edx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5344DC; continue; }
                pc = 0x5344D5;
                continue;
            }
            0x5344D5 => {
                let addo = 0xF5C;
                eax = eax.wrapping_add(0xF5C);
                fl_a = eax; fl_b = addo;
                pc = 0x5344E3;
                continue;
            }
            0x5344DC => {
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5344E3; continue; }
                pc = 0x5344DE;
                continue;
            }
            0x5344DE => {
                fl_a = eax; fl_b = 0xF5C;
                eax = eax.wrapping_sub(0xF5C);
                pc = 0x5344E3;
                continue;
            }
            0x5344E3 => {
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x5344EB; continue; }
                pc = 0x5344E7;
                continue;
            }
            0x5344E7 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5344F7;
                continue;
            }
            0x5344EB => {
                fl_a = eax; fl_b = 0x10000;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5344F7; continue; }
                pc = 0x5344F2;
                continue;
            }
            0x5344F2 => {
                eax = 0x10000;
                pc = 0x5344F7;
                continue;
            }
            0x5344F7 => {
                self.m.w32(esi.wrapping_add(0x7394), (eax));
                fl_a = self.m.r32(ecx.wrapping_add(0x464)); fl_b = 0;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x53451F; continue; }
                pc = 0x534507;
                continue;
            }
            0x534507 => {
                fl_a = eax; fl_b = 0x10000;
                if fl_a != fl_b { pc = 0x534518; continue; }
                pc = 0x53450E;
                continue;
            }
            0x53450E => {
                self.m.w32(ecx.wrapping_add(0x464), (0));
                pc = 0x534518;
                continue;
            }
            0x534518 => {
                fl_a = self.m.r32(ecx.wrapping_add(0x464)); fl_b = 0;
                pc = 0x53451F;
                continue;
            }
            0x53451F => {
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x53452B; continue; }
                pc = 0x534521;
                continue;
            }
            0x534521 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x53452B; continue; }
                pc = 0x534525;
                continue;
            }
            0x534525 => {
                self.m.w32(ecx.wrapping_add(0x464), (eax));
                pc = 0x53452B;
                continue;
            }
            0x53452B => {
                eax = self.m.r32(ecx.wrapping_add(0x464));
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x534540 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_534540(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x534540, 0);
        let mut pc = 0x534540u32;
        loop {
            match pc {
            0x534540 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60B6A8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x18));
                eax = self.m.r32(ebx.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x20));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x4C));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53456E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x53456E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x534540, 0x53456E);
                ecx = self.m.r32(ebx.wrapping_add(0x488));
                ecx = self.m.r32(ecx.wrapping_add(0x20));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x2C));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53457E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x53457E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x534540, 0x53457E);
                ecx = self.m.r32(ebx.wrapping_add(0x488));
                self.m.w32(ecx.wrapping_add(0x468), (eax));
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x534591);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_528480(&mut r) { self.gen_bt.push(0x534591); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x534540, 0x534591);
                eax = self.m.r32(ebx.wrapping_add(0x48C));
                ebp = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = ebp;
                if fl_a == fl_b { pc = 0x5345B9; continue; }
                pc = 0x53459D;
                continue;
            }
            0x53459D => {
                edx = self.m.r32(eax);
                ecx = self.m.r32(edx.wrapping_add(0x24));
                edx = (edx & !0xFF) | (((self.m.r8(eax.wrapping_add(0x28)) as u32)) & 0xFF);
                self.m.w8(ecx.wrapping_add(0xD944), ((edx & 0xFF)) as u8);
                ecx = self.m.r32(eax);
                edx = self.m.r32(ecx.wrapping_add(0x24));
                eax = (eax & !0xFF) | (((self.m.r8(eax.wrapping_add(0x29)) as u32)) & 0xFF);
                self.m.w8(edx.wrapping_add(0xD946), ((eax & 0xFF)) as u8);
                pc = 0x5345B9;
                continue;
            }
            0x5345B9 => {
                ecx = self.m.r32(ebx.wrapping_add(0x48));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5345C3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5325a0(&mut r) { self.gen_bt.push(0x5345C3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x534540, 0x5345C3);
                eax = self.m.r32(ebx.wrapping_add(0x488));
                fl_a = self.m.r32(eax.wrapping_add(8)); fl_b = ebp;
                if fl_a == fl_b { pc = 0x5345DA; continue; }
                pc = 0x5345CE;
                continue;
            }
            0x5345CE => {
                eax = self.m.r32(eax.wrapping_add(8));
                edx = self.m.r32(eax);
                ecx = eax;
                eax = self.m.r32(edx.wrapping_add(0x2C));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5345DA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5345DA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x534540, 0x5345DA);
                pc = 0x5345DA;
                continue;
            }
            0x5345DA => {
                ecx = self.m.r32(ebx.wrapping_add(0x488));
                self.m.w32(ecx.wrapping_add(0x8140), (ebp));
                edx = self.m.r32(ebx.wrapping_add(0x488));
                self.m.w32(edx.wrapping_add(0x7390), (ebp));
                eax = self.m.r32(ebx.wrapping_add(0x488));
                self.m.w32(eax.wrapping_add(0x7394), (ebp));
                ecx = self.m.r32(ebx.wrapping_add(0x488));
                self.m.w32(ecx.wrapping_add(0x7398), (ebp));
                ecx = self.m.r32(ebx.wrapping_add(0x488));
                eax = self.m.r32(ecx.wrapping_add(0x77C0));
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                self.m.w32(ecx.wrapping_add(0x7380), (eax));
                eax = self.m.r32(ebx.wrapping_add(0x488));
                edx = self.m.r32(eax.wrapping_add(0x7380));
                self.m.w32(eax.wrapping_add(0x7388), (edx));
                ecx = self.m.r32(ebx.wrapping_add(0x488));
                eax = self.m.r32(ecx.wrapping_add(0x77C4));
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                self.m.w32(ecx.wrapping_add(0x7384), (eax));
                eax = self.m.r32(ebx.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x7384));
                self.m.w32(eax.wrapping_add(0x738C), (ecx));
                eax = self.m.r32(ebx.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x7E98));
                fl_a = ecx; fl_b = ebp;
                self.m.w32(esp.wrapping_add(0x24), (ecx));
                if fl_a == fl_b { pc = 0x5346C5; continue; }
                pc = 0x534676;
                continue;
            }
            0x534676 => {
                ecx = self.m.r32(eax.wrapping_add(0x8CBC));
                edx = self.m.r32(eax.wrapping_add(0x8CC0));
                eax = self.m.r32(ebx.wrapping_add(0x4C));
                self.m.w32(eax.wrapping_add(0xB54), (ecx));
                self.m.w32(eax.wrapping_add(0xB58), (edx));
                let addo = 0xB54;
                eax = eax.wrapping_add(0xB54);
                fl_a = eax; fl_b = addo;
                eax = self.m.r32(ebx.wrapping_add(0x4C));
                let addo = 0xB74;
                eax = eax.wrapping_add(0xB74);
                fl_a = eax; fl_b = addo;
                self.m.w32(eax, (ecx));
                self.m.w32(eax.wrapping_add(4), (edx));
                eax = self.m.r32(ebx.wrapping_add(0x488));
                ecx = self.m.r32(ebx.wrapping_add(0x4C));
                edx = self.m.r32(eax.wrapping_add(0x8CCC));
                let addo = 0x8CCC;
                eax = eax.wrapping_add(0x8CCC);
                fl_a = eax; fl_b = addo;
                eax = self.m.r32(eax.wrapping_add(4));
                let addo = 0xB64;
                ecx = ecx.wrapping_add(0xB64);
                fl_a = ecx; fl_b = addo;
                self.m.w32(ecx, (edx));
                self.m.w32(ecx.wrapping_add(4), (eax));
                pc = 0x5346C5;
                continue;
            }
            0x5346C5 => {
                edi = self.m.r32(ebx.wrapping_add(0x488));
                esi = self.m.r32(ebx.wrapping_add(0x4C));
                let addo = 0x8168;
                edi = edi.wrapping_add(0x8168);
                fl_a = edi; fl_b = addo;
                ecx = 0x2E5;
                { let n = ecx.wrapping_mul(4); if edi != esi && edi.wrapping_sub(esi) < n { while ecx != 0 { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); ecx -= 1; } } else { self.m.copy(edi, esi, n); esi = esi.wrapping_add(n); edi = edi.wrapping_add(n); ecx = 0; } }
                ecx = self.m.r32(ebx.wrapping_add(0x18));
                fl_a = ecx; fl_b = ebp;
                edi = 1;
                if fl_a == fl_b { pc = 0x53470B; continue; }
                pc = 0x5346E7;
                continue;
            }
            0x5346E7 => {
                edx = self.m.r32(ebx.wrapping_add(0x488));
                eax = self.m.r32(edx.wrapping_add(0x7328));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x7FFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x7FFFFFFF;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x534705);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f66e0(&mut r) { self.gen_bt.push(0x534705); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x534540, 0x534705);
                self.m.w32(ebx.wrapping_add(0x404), (edi));
                pc = 0x53470B;
                continue;
            }
            0x53470B => {
                ecx = self.m.r32(ebx.wrapping_add(0x488));
                ecx = self.m.r32(ecx.wrapping_add(0x530));
                fl_a = ecx; fl_b = ebp;
                if fl_a == fl_b { pc = 0x534722; continue; }
                pc = 0x53471B;
                continue;
            }
            0x53471B => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x534722);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x534722); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x534540, 0x534722);
                pc = 0x534722;
                continue;
            }
            0x534722 => {
                { let v = 0x6C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x534729);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x534729); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x534540, 0x534729);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x4C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x534737);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x534737); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x534540, 0x534737);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x10), (esi));
                fl_a = esi; fl_b = ebp;
                self.m.w32(esp.wrapping_add(0x1C), (ebp));
                if fl_a == fl_b { pc = 0x534755; continue; }
                pc = 0x534746;
                continue;
            }
            0x534746 => {
                ecx = self.m.r32(ebx.wrapping_add(0x488));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x534753);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_563d40(&mut r) { self.gen_bt.push(0x534753); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x534540, 0x534753);
                pc = 0x534757;
                continue;
            }
            0x534755 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x534757;
                continue;
            }
            0x534757 => {
                self.m.w32(esp.wrapping_add(0x1C), (0xFFFFFFFF));
                edx = self.m.r32(ebx.wrapping_add(0x488));
                ecx = ebx;
                self.m.w32(edx.wrapping_add(0x530), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x534772);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_528510(&mut r) { self.gen_bt.push(0x534772); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x534540, 0x534772);
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x534779);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_528690(&mut r) { self.gen_bt.push(0x534779); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x534540, 0x534779);
                eax = self.m.r32(ebx.wrapping_add(0x488));
                ecx = self.m.r32(esp.wrapping_add(0x24));
                self.m.w32(eax.wrapping_add(0x7E98), (ecx));
                eax = self.m.r32(ebx.wrapping_add(0x48C));
                fl_a = eax; fl_b = ebp;
                if fl_a == fl_b { pc = 0x5347BB; continue; }
                pc = 0x534793;
                continue;
            }
            0x534793 => {
                esi = self.m.r32(eax);
                self.m.w32(eax.wrapping_add(4), (ebp));
                self.m.w32(eax.wrapping_add(8), (ebp));
                self.m.w32(eax.wrapping_add(0xC), (ebp));
                self.m.w32(eax.wrapping_add(0x18), (ebp));
                edx = self.m.r32(esi.wrapping_add(0x24));
                ecx = (self.m.r8(edx.wrapping_add(0xD944)) as u32);
                self.m.w8(eax.wrapping_add(0x28), ((ecx & 0xFF)) as u8);
                edx = self.m.r32(esi.wrapping_add(0x24));
                ecx = (self.m.r8(edx.wrapping_add(0xD946)) as u32);
                self.m.w8(eax.wrapping_add(0x29), ((ecx & 0xFF)) as u8);
                pc = 0x5347BB;
                continue;
            }
            0x5347BB => {
                ecx = self.m.r32(ebx.wrapping_add(0x488));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5347C6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_540190(&mut r) { self.gen_bt.push(0x5347C6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x534540, 0x5347C6);
                edx = self.m.r32(ebx.wrapping_add(0x488));
                self.m.w32(ebx.wrapping_add(0x3F0), (edi));
                eax = self.m.r32(edx.wrapping_add(0x51C));
                fl_a = eax; fl_b = ebp;
                if fl_a == fl_b { pc = 0x5347E9; continue; }
                pc = 0x5347DC;
                continue;
            }
            0x5347DC => {
                self.m.w32(eax, (ebp));
                eax = self.m.r32(ebx.wrapping_add(0x488));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5347E9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_507ba0(&mut r) { self.gen_bt.push(0x5347E9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x534540, 0x5347E9);
                pc = 0x5347E9;
                continue;
            }
            0x5347E9 => {
                eax = self.m.r32(ebx.wrapping_add(0x488));
                eax = self.m.r32(eax.wrapping_add(0x548));
                fl_a = eax; fl_b = ebp;
                if fl_a == fl_b { pc = 0x5347FF; continue; }
                pc = 0x5347F9;
                continue;
            }
            0x5347F9 => {
                self.m.w32(eax.wrapping_add(0x1CC), (edi));
                pc = 0x5347FF;
                continue;
            }
            0x5347FF => {
                ecx = self.m.r32(ebx.wrapping_add(0x488));
                self.m.w32(ebx.wrapping_add(0x474), (ebp));
                self.m.w32(ebx.wrapping_add(0x484), (edi));
                self.m.w32(ebx.wrapping_add(0x480), (ebp));
                self.m.w32(ecx.wrapping_add(0x4624), (ebp));
                edx = self.m.r32(ebx.wrapping_add(0x488));
                self.m.w32(edx.wrapping_add(0x72E8), (ebp));
                eax = self.m.r32(ebx.wrapping_add(0x488));
                self.m.w32(eax.wrapping_add(0x98A0), (ebp));
                ecx = self.m.r32(ebx.wrapping_add(0x488));
                self.m.w32(ecx.wrapping_add(0x98A4), (ebp));
                edx = self.m.r32(ebx.wrapping_add(0x488));
                self.m.w32(edx.wrapping_add(0x98A8), (ebp));
                eax = self.m.r32(ebx.wrapping_add(0x488));
                self.m.w32(eax.wrapping_add(0x98AC), (ebp));
                ecx = self.m.r32(ebx.wrapping_add(0x488));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ecx.wrapping_add(0x98B0), (ebp));
                ecx = self.m.r32(esp.wrapping_add(0x10));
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

    /// WA 0x534880 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_534880(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x534880, 0);
        let mut pc = 0x534880u32;
        loop {
            match pc {
            0x534880 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                eax = self.m.r32(esi.wrapping_add(0x474));
                fl_a = eax; fl_b = 2;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == fl_b { pc = 0x5348FE; continue; }
                pc = 0x534890;
                continue;
            }
            0x534890 => {
                fl_a = eax; fl_b = 1;
                if fl_a == fl_b { pc = 0x5348FE; continue; }
                pc = 0x534895;
                continue;
            }
            0x534895 => {
                fl_a = eax; fl_b = 6;
                if fl_a == fl_b { pc = 0x5348FE; continue; }
                pc = 0x53489A;
                continue;
            }
            0x53489A => {
                fl_a = eax; fl_b = 7;
                if fl_a == fl_b { pc = 0x5348FE; continue; }
                pc = 0x53489F;
                continue;
            }
            0x53489F => {
                fl_a = eax; fl_b = 9;
                if fl_a == fl_b { pc = 0x5348FE; continue; }
                pc = 0x5348A4;
                continue;
            }
            0x5348A4 => {
                fl_a = self.m.r32(esi.wrapping_add(0x464)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5348FE; continue; }
                pc = 0x5348AD;
                continue;
            }
            0x5348AD => {
                eax = self.m.r32(esi.wrapping_add(0x488));
                fl_a = self.m.r32(eax.wrapping_add(0x1C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5348C2; continue; }
                pc = 0x5348B9;
                continue;
            }
            0x5348B9 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5348BE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52dc70(&mut r) { self.gen_bt.push(0x5348BE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x534880, 0x5348BE);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5348C2 => {
                fl_a = self.m.r32(esi.wrapping_add(0x434)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5348FE; continue; }
                pc = 0x5348CB;
                continue;
            }
            0x5348CB => {
                ecx = self.m.r32(0x7A0884);
                fl_a = self.m.r32(ecx.wrapping_add(0x5C)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5348FE; continue; }
                pc = 0x5348D7;
                continue;
            }
            0x5348D7 => {
                fl_a = (((self.m.r8(esi.wrapping_add(0x491)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x5348F3; continue; }
                pc = 0x5348E0;
                continue;
            }
            0x5348E0 => {
                fl_a = self.m.r32(esi.wrapping_add(0x410)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5348F3; continue; }
                pc = 0x5348E9;
                continue;
            }
            0x5348E9 => {
                edx = self.m.r32(eax);
                eax = self.m.r32(edx.wrapping_add(4));
                fl_a = self.m.r32(eax); fl_b = 0;
                if fl_a == fl_b { pc = 0x5348FE; continue; }
                pc = 0x5348F3;
                continue;
            }
            0x5348F3 => {
                edi = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5348FA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52f770(&mut r) { self.gen_bt.push(0x5348FA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x534880, 0x5348FA);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5348FE => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = (eax & !0xFF) | ((0) & 0xFF);
                fl_a = 0; fl_b = 0;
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

    /// WA 0x534910 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_534910(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x534910, 0);
        let mut pc = 0x534910u32;
        loop {
            match pc {
            0x534910 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0xC));
                fl_a = self.m.r32(ebp.wrapping_add(0x464)); fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a != fl_b { pc = 0x534B38; continue; }
                pc = 0x534925;
                continue;
            }
            0x534925 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x460)); fl_b = 0;
                eax = self.m.r32(ebp.wrapping_add(0x488));
                if fl_a == fl_b { pc = 0x534A7D; continue; }
                pc = 0x534938;
                continue;
            }
            0x534938 => {
                ecx = self.m.r32(eax.wrapping_add(0x20));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x3C));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x534942);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x534942); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x534910, 0x534942);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x534A71; continue; }
                pc = 0x53494A;
                continue;
            }
            0x53494A => {
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(ecx.wrapping_add(0x20));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x30));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53495A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x53495A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x534910, 0x53495A);
                eax = self.m.r32(ebp.wrapping_add(0x488));
                fl_a = self.m.r32(eax.wrapping_add(0x98AC)); fl_b = 0;
                if fl_a != fl_b { pc = 0x53498C; continue; }
                pc = 0x534969;
                continue;
            }
            0x534969 => {
                ecx = self.m.r32(eax.wrapping_add(0x5CC));
                self.m.w32(eax.wrapping_add(0x989C), (ecx));
                eax = self.m.r32(ebp.wrapping_add(0x14));
                edx = self.m.r32(eax.wrapping_add(0xC));
                self.m.w32(eax.wrapping_add(0x1C), (edx));
                ecx = self.m.r32(eax.wrapping_add(0x14));
                self.m.w32(eax.wrapping_add(0x20), (ecx));
                edx = self.m.r32(eax.wrapping_add(0x18));
                self.m.w32(eax.wrapping_add(0x24), (edx));
                pc = 0x5349A1;
                continue;
            }
            0x53498C => {
                eax = self.m.r32(ebp.wrapping_add(0x14));
                ecx = self.m.r32(eax.wrapping_add(0x1C));
                self.m.w32(eax.wrapping_add(0xC), (ecx));
                edx = self.m.r32(eax.wrapping_add(0x20));
                self.m.w32(eax.wrapping_add(0x14), (edx));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                self.m.w32(eax.wrapping_add(0x18), (ecx));
                pc = 0x5349A1;
                continue;
            }
            0x5349A1 => {
                edx = self.m.r32(ebp.wrapping_add(0xC));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5349AB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5325a0(&mut r) { self.gen_bt.push(0x5349AB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x534910, 0x5349AB);
                eax = self.m.r32(ebp.wrapping_add(0x488));
                fl_a = self.m.r32(eax.wrapping_add(8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5349C3; continue; }
                pc = 0x5349B7;
                continue;
            }
            0x5349B7 => {
                eax = self.m.r32(eax.wrapping_add(8));
                edx = self.m.r32(eax);
                ecx = eax;
                eax = self.m.r32(edx.wrapping_add(0x2C));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5349C3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5349C3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x534910, 0x5349C3);
                pc = 0x5349C3;
                continue;
            }
            0x5349C3 => {
                eax = self.m.r32(ebp.wrapping_add(0x488));
                fl_a = self.m.r32(eax.wrapping_add(0x7E98)); fl_b = 0;
                if fl_a == fl_b { pc = 0x534A18; continue; }
                pc = 0x5349D2;
                continue;
            }
            0x5349D2 => {
                ecx = self.m.r32(eax.wrapping_add(0x8CBC));
                edx = self.m.r32(eax.wrapping_add(0x8CC0));
                self.m.w32(eax.wrapping_add(0x9850), (ecx));
                self.m.w32(eax.wrapping_add(0x9854), (edx));
                eax = self.m.r32(ebp.wrapping_add(0x488));
                let addo = 0x9870;
                eax = eax.wrapping_add(0x9870);
                fl_a = eax; fl_b = addo;
                self.m.w32(eax, (ecx));
                self.m.w32(eax.wrapping_add(4), (edx));
                eax = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x8CD0));
                edx = self.m.r32(eax.wrapping_add(0x8CCC));
                self.m.w32(eax.wrapping_add(0x9860), (edx));
                self.m.w32(eax.wrapping_add(0x9864), (ecx));
                pc = 0x534A18;
                continue;
            }
            0x534A18 => {
                eax = self.m.r32(ebp.wrapping_add(0x488));
                esi = eax.wrapping_add(0x8CFC);
                edi = eax.wrapping_add(0x8168);
                ecx = 0x2E5;
                { let n = ecx.wrapping_mul(4); if edi != esi && edi.wrapping_sub(esi) < n { while ecx != 0 { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); ecx -= 1; } } else { self.m.copy(edi, esi, n); esi = esi.wrapping_add(n); edi = edi.wrapping_add(n); ecx = 0; } }
                eax = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(eax.wrapping_add(0x8140), (0));
                eax = self.m.r32(ebp.wrapping_add(0x488));
                fl_a = self.m.r32(eax.wrapping_add(0x98AC)); fl_b = 0;
                ecx = 1;
                if fl_a != fl_b { pc = 0x534A65; continue; }
                pc = 0x534A55;
                continue;
            }
            0x534A55 => {
                self.m.w32(eax.wrapping_add(0x7394), (0x10000));
                self.m.w32(ebp.wrapping_add(0x464), (ecx));
                pc = 0x534A65;
                continue;
            }
            0x534A65 => {
                edx = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(edx.wrapping_add(0x98AC), (ecx));
                pc = 0x534A71;
                continue;
            }
            0x534A71 => {
                self.m.w32(ebp.wrapping_add(0x460), (0));
                pc = 0x534A93;
                continue;
            }
            0x534A7D => {
                fl_a = self.m.r32(eax.wrapping_add(0x7EF8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x534A93; continue; }
                pc = 0x534A86;
                continue;
            }
            0x534A86 => {
                fl_a = self.m.r32(eax.wrapping_add(8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x534A93; continue; }
                pc = 0x534A8C;
                continue;
            }
            0x534A8C => {
                eax = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x534A93);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_534b40(&mut r) { self.gen_bt.push(0x534A93); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x534910, 0x534A93);
                pc = 0x534A93;
                continue;
            }
            0x534A93 => {
                edi = self.m.r32(ebp.wrapping_add(0x488));
                fl_a = self.m.r32(edi.wrapping_add(0x1C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x534AB4; continue; }
                pc = 0x534A9F;
                continue;
            }
            0x534A9F => {
                edi = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x534AA6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52dcc0(&mut r) { self.gen_bt.push(0x534AA6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x534910, 0x534AA6);
                esi = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x534AAD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5361d0(&mut r) { self.gen_bt.push(0x534AAD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x534910, 0x534AAD);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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
            0x534AB4 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x434)); fl_b = 0;
                if fl_a != fl_b { pc = 0x534B31; continue; }
                pc = 0x534ABD;
                continue;
            }
            0x534ABD => {
                eax = self.m.r32(0x7A0884);
                fl_a = self.m.r32(eax.wrapping_add(0x5C)); fl_b = 0;
                if fl_a != fl_b { pc = 0x534B31; continue; }
                pc = 0x534AC8;
                continue;
            }
            0x534AC8 => {
                fl_a = (((self.m.r8(ebp.wrapping_add(0x491)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x534B15; continue; }
                pc = 0x534AD1;
                continue;
            }
            0x534AD1 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x410)); fl_b = 0;
                if fl_a == fl_b { pc = 0x534B15; continue; }
                pc = 0x534ADA;
                continue;
            }
            0x534ADA => {
                ecx = self.m.r32(edi);
                edx = self.m.r32(ecx.wrapping_add(4));
                fl_a = self.m.r32(edx); fl_b = 0;
                if fl_a != fl_b { pc = 0x534B15; continue; }
                pc = 0x534AE4;
                continue;
            }
            0x534AE4 => {
                esi = self.m.r32(ebp.wrapping_add(0x3F8));
                fl_a = esi & esi; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x534B31; continue; }
                pc = 0x534AEE;
                continue;
            }
            0x534AEE => {
                edx = edi.wrapping_add(0x7650);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x534AF9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_525fd0(&mut r) { self.gen_bt.push(0x534AF9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x534910, 0x534AF9);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x534B31; continue; }
                pc = 0x534AFD;
                continue;
            }
            0x534AFD => {
                ecx = self.m.r32(edi.wrapping_add(0x10));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0xC));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x534B07);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x534B07); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x534910, 0x534B07);
                esi = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x534B0E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5361d0(&mut r) { self.gen_bt.push(0x534B0E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x534910, 0x534B0E);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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
            0x534B15 => {
                eax = self.m.r32(edi.wrapping_add(0x24));
                fl_a = self.m.r32(eax.wrapping_add(0xEF3C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x534B2A; continue; }
                pc = 0x534B21;
                continue;
            }
            0x534B21 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x424)); fl_b = 0;
                if fl_a != fl_b { pc = 0x534B31; continue; }
                pc = 0x534B2A;
                continue;
            }
            0x534B2A => {
                eax = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x534B31);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52f800(&mut r) { self.gen_bt.push(0x534B31); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x534910, 0x534B31);
                pc = 0x534B31;
                continue;
            }
            0x534B31 => {
                esi = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x534B38);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5361d0(&mut r) { self.gen_bt.push(0x534B38); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x534910, 0x534B38);
                pc = 0x534B38;
                continue;
            }
            0x534B38 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

    /// WA 0x534b40 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_534b40(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x534B40, 0);
        let mut pc = 0x534B40u32;
        loop {
            match pc {
            0x534B40 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                eax = self.m.r32(edi.wrapping_add(0x420));
                esi = 0x10000;
                fl_a = esi; fl_b = self.m.r32(edi.wrapping_add(0x480));
                esi = esi.wrapping_sub(self.m.r32(edi.wrapping_add(0x480)));
                self.m.w32(edi.wrapping_add(0x418), (eax));
                fl_a = esi; fl_b = eax;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x534B61; continue; }
                pc = 0x534B5F;
                continue;
            }
            0x534B5F => {
                esi = eax;
                pc = 0x534B61;
                continue;
            }
            0x534B61 => {
                eax = self.m.r32(0x7A0884);
                fl_a = self.m.r32(eax.wrapping_add(0x5C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x534B6E; continue; }
                pc = 0x534B6C;
                continue;
            }
            0x534B6C => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x534B6E;
                continue;
            }
            0x534B6E => {
                ecx = self.m.r32(edi.wrapping_add(0x488));
                ecx = self.m.r32(ecx.wrapping_add(8));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x1C));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x534B7F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x534B7F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x534B40, 0x534B7F);
                eax = self.m.r32(edi.wrapping_add(0x488));
                fl_a = self.m.r32(eax.wrapping_add(0x14)); fl_b = 0;
                if fl_a == fl_b { pc = 0x534BB4; continue; }
                pc = 0x534B8B;
                continue;
            }
            0x534B8B => {
                edx = self.m.r32(eax.wrapping_add(0x24));
                edx = (self.m.r8(edx.wrapping_add(0xDAA5)) as u32);
                ecx = self.m.r32(eax.wrapping_add(0x14));
                edx = edx.wrapping_mul(esi);
                edi = self.m.r32(ecx);
                eax = 0x51EB851F;
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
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
                edx = self.m.r32(edi.wrapping_add(8));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x534BB4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x534BB4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x534B40, 0x534BB4);
                pc = 0x534BB4;
                continue;
            }
            0x534BB4 => {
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

    /// WA 0x534bc0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_534bc0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x534BC0, 0);
        let mut pc = 0x534BC0u32;
        loop {
            match pc {
            0x534BC0 => {
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(8));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x10));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == fl_b { pc = 0x534BD4; continue; }
                pc = 0x534BD2;
                continue;
            }
            0x534BD2 => {
                self.m.w32(ebx, (edi));
                pc = 0x534BD4;
                continue;
            }
            0x534BD4 => {
                ecx = self.m.r32(ebx);
                fl_a = ecx; fl_b = edi;
                self.m.w8(esp.wrapping_add(0x14), ((fl_a == fl_b) as u32) as u8);
                esi = edi;
                fl_a = esi; fl_b = ecx;
                esi = esi.wrapping_sub(ecx);
                eax = esi;
                { let p = (eax as i32 as i64) * (self.m.r32(esp.wrapping_add(0x18)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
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
                fl_a = eax; fl_b = ebp;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x534BF9; continue; }
                pc = 0x534BF7;
                continue;
            }
            0x534BF7 => {
                ebp = eax;
                pc = 0x534BF9;
                continue;
            }
            0x534BF9 => {
                eax = esi;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = eax; fl_b = ebp;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x534C18; continue; }
                pc = 0x534C04;
                continue;
            }
            0x534C04 => {
                fl_a = edi; fl_b = ecx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x534C0A; continue; }
                pc = 0x534C08;
                continue;
            }
            0x534C08 => {
                fl_a = 0; fl_b = ebp;
                ebp = 0u32.wrapping_sub(ebp);
                pc = 0x534C0A;
                continue;
            }
            0x534C0A => {
                eax = (eax & !0xFF) | (((self.m.r8(esp.wrapping_add(0x14)) as u32)) & 0xFF);
                let addo = ebp;
                ecx = ecx.wrapping_add(ebp);
                fl_a = ecx; fl_b = addo;
                self.m.w32(ebx, (ecx));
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
            0x534C18 => {
                eax = (eax & !0xFF) | (((self.m.r8(esp.wrapping_add(0x14)) as u32)) & 0xFF);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ebx, (edi));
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

    /// WA 0x534c30 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_534c30(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x534C30, 0);
        let mut pc = 0x534C30u32;
        loop {
            match pc {
            0x534C30 => {
                ecx = self.m.r32(esi.wrapping_add(8));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0xC));
                fl_a = esp; fl_b = 0x394;
                esp = esp.wrapping_sub(0x394);
                edx = esp;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x394; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x7D3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x534C4E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x534C4E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x534C30, 0x534C4E);
                fl_a = (((self.m.r8(esi.wrapping_add(0x490)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x534C7D; continue; }
                pc = 0x534C57;
                continue;
            }
            0x534C57 => {
                fl_a = self.m.r32(esi.wrapping_add(0x460)); fl_b = 0;
                if fl_a != fl_b { pc = 0x534C86; continue; }
                pc = 0x534C60;
                continue;
            }
            0x534C60 => {
                ecx = self.m.r32(esi.wrapping_add(0x488));
                fl_a = self.m.r32(ecx.wrapping_add(0x98AC)); fl_b = 0;
                if fl_a != fl_b { pc = 0x534C86; continue; }
                pc = 0x534C6F;
                continue;
            }
            0x534C6F => {
                fl_a = self.m.r32(esp.wrapping_add(4)); fl_b = 0;
                if fl_a != fl_b { pc = 0x534C86; continue; }
                pc = 0x534C76;
                continue;
            }
            0x534C76 => {
                fl_a = self.m.r32(esp.wrapping_add(8)); fl_b = 0;
                if fl_a != fl_b { pc = 0x534C86; continue; }
                pc = 0x534C7D;
                continue;
            }
            0x534C7D => {
                fl_a = self.m.r32(esi.wrapping_add(0x474)); fl_b = 0;
                if fl_a == fl_b { pc = 0x534C8F; continue; }
                pc = 0x534C86;
                continue;
            }
            0x534C86 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                let addo = 0x394;
                esp = esp.wrapping_add(0x394);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x534C8F => {
                eax = 1;
                let addo = 0x394;
                esp = esp.wrapping_add(0x394);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x534ca0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_534ca0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x534CA0, 0);
        let mut pc = 0x534CA0u32;
        loop {
            match pc {
            0x534CA0 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x14));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x534CAF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_534c30(&mut r) { self.gen_bt.push(0x534CAF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x534CA0, 0x534CAF);
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x534CC3; continue; }
                pc = 0x534CB5;
                continue;
            }
            0x534CB5 => {
                fl_a = self.m.r32(esi.wrapping_add(0x434)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x534CC3; continue; }
                pc = 0x534CBD;
                continue;
            }
            0x534CBD => {
                self.m.w32(esi.wrapping_add(0x434), (ebx));
                pc = 0x534CC3;
                continue;
            }
            0x534CC3 => {
                eax = self.m.r32(esi.wrapping_add(0x434));
                fl_a = eax; fl_b = ebx;
                eax = eax.wrapping_sub(ebx);
                if fl_a == fl_b { pc = 0x534D04; continue; }
                pc = 0x534CCD;
                continue;
            }
            0x534CCD => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                if fl_a == fl_b { pc = 0x534CF1; continue; }
                pc = 0x534CD2;
                continue;
            }
            0x534CD2 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x534D17; continue; }
                pc = 0x534CD7;
                continue;
            }
            0x534CD7 => {
                edi = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x534CDE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_535fc0(&mut r) { self.gen_bt.push(0x534CDE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x534CA0, 0x534CDE);
                eax = 0x10000;
                self.m.w32(esi.wrapping_add(0x428), (eax));
                self.m.w32(esi.wrapping_add(0x430), (eax));
                pc = 0x534D17;
                continue;
            }
            0x534CF1 => {
                edi = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x534CF8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_535b10(&mut r) { self.gen_bt.push(0x534CF8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x534CA0, 0x534CF8);
                self.m.w32(esi.wrapping_add(0x428), (0x10000));
                pc = 0x534D11;
                continue;
            }
            0x534D04 => {
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x534D0B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5351b0(&mut r) { self.gen_bt.push(0x534D0B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x534CA0, 0x534D0B);
                self.m.w32(esi.wrapping_add(0x428), (ebx));
                pc = 0x534D11;
                continue;
            }
            0x534D11 => {
                self.m.w32(esi.wrapping_add(0x430), (ebx));
                pc = 0x534D17;
                continue;
            }
            0x534D17 => {
                fl_a = self.m.r32(esi.wrapping_add(0x434)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x534D5D; continue; }
                pc = 0x534D1F;
                continue;
            }
            0x534D1F => {
                fl_a = self.m.r32(esi.wrapping_add(0x438)); fl_b = ebx;
                edi = esi.wrapping_add(0x438);
                if (fl_a as i32) < (fl_b as i32) { pc = 0x534D3D; continue; }
                pc = 0x534D2D;
                continue;
            }
            0x534D2D => {
                eax = self.m.r32(esi.wrapping_add(0x488));
                let addo = 0x7650;
                eax = eax.wrapping_add(0x7650);
                fl_a = eax; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x534D3D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_526000(&mut r) { self.gen_bt.push(0x534D3D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x534CA0, 0x534D3D);
                pc = 0x534D3D;
                continue;
            }
            0x534D3D => {
                fl_a = self.m.r32(esi.wrapping_add(0x43C)); fl_b = ebx;
                edi = esi.wrapping_add(0x43C);
                if (fl_a as i32) < (fl_b as i32) { pc = 0x534D9F; continue; }
                pc = 0x534D4B;
                continue;
            }
            0x534D4B => {
                eax = self.m.r32(esi.wrapping_add(0x488));
                let addo = 0x7718;
                eax = eax.wrapping_add(0x7718);
                fl_a = eax; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x534D5B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_526000(&mut r) { self.gen_bt.push(0x534D5B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x534CA0, 0x534D5B);
                pc = 0x534D9F;
                continue;
            }
            0x534D5D => {
                fl_a = self.m.r32(esi.wrapping_add(0x438)); fl_b = ebx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x534D7E; continue; }
                pc = 0x534D65;
                continue;
            }
            0x534D65 => {
                ecx = self.m.r32(esi.wrapping_add(0x488));
                { let v = 6; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x7650;
                ecx = ecx.wrapping_add(0x7650);
                fl_a = ecx; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x534D78);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_525f50(&mut r) { self.gen_bt.push(0x534D78); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x534CA0, 0x534D78);
                self.m.w32(esi.wrapping_add(0x438), (eax));
                pc = 0x534D7E;
                continue;
            }
            0x534D7E => {
                fl_a = self.m.r32(esi.wrapping_add(0x43C)); fl_b = ebx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x534D9F; continue; }
                pc = 0x534D86;
                continue;
            }
            0x534D86 => {
                ecx = self.m.r32(esi.wrapping_add(0x488));
                { let v = 6; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x7718;
                ecx = ecx.wrapping_add(0x7718);
                fl_a = ecx; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x534D99);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_525f50(&mut r) { self.gen_bt.push(0x534D99); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x534CA0, 0x534D99);
                self.m.w32(esi.wrapping_add(0x43C), (eax));
                pc = 0x534D9F;
                continue;
            }
            0x534D9F => {
                eax = self.m.r32(esi.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                edx = self.m.r32(ecx.wrapping_add(0xF398));
                eax = self.m.r32(esp.wrapping_add(0x14));
                edi = self.m.r32(esi.wrapping_add(0x428));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi.wrapping_add(0x424);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x534DC7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_534bc0(&mut r) { self.gen_bt.push(0x534DC7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x534CA0, 0x534DC7);
                edx = self.m.r32(esi.wrapping_add(0x488));
                eax = self.m.r32(edx.wrapping_add(0x24));
                ecx = self.m.r32(eax.wrapping_add(0xF398));
                edx = self.m.r32(esp.wrapping_add(0x18));
                edi = self.m.r32(esi.wrapping_add(0x430));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi.wrapping_add(0x42C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x534DEF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_534bc0(&mut r) { self.gen_bt.push(0x534DEF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x534CA0, 0x534DEF);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

    /// WA 0x534e00 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_534e00(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x534E00, 0);
        let mut pc = 0x534E00u32;
        loop {
            match pc {
            0x534E00 => {
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                eax = self.m.r32(edi.wrapping_add(0x484));
                fl_a = eax; fl_b = 3;
                if fl_a == fl_b { pc = 0x534E1C; continue; }
                pc = 0x534E13;
                continue;
            }
            0x534E13 => {
                fl_a = eax; fl_b = 2;
                if fl_a != fl_b { pc = 0x534F0C; continue; }
                pc = 0x534E1C;
                continue;
            }
            0x534E1C => {
                eax = self.m.r32(edi.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x1C));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x534F0C; continue; }
                pc = 0x534E2D;
                continue;
            }
            0x534E2D => {
                esi = self.m.r32(edi.wrapping_add(0x260));
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x534E46; continue; }
                pc = 0x534E37;
                continue;
            }
            0x534E37 => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x28));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x534E3E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x534E3E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x534E00, 0x534E3E);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x534F0C; continue; }
                pc = 0x534E46;
                continue;
            }
            0x534E46 => {
                ecx = self.m.r32(edi.wrapping_add(0x488));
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
                eax = (eax & !0xFF) | (((eax & 0xFF) & 1) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                ecx = self.m.r32(ecx.wrapping_add(0x18));
                { let v = 0x6D0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                eax = eax & 0xFFFFFFFA;
                fl_a = eax; fl_b = 0;
                let addo = 6;
                eax = eax.wrapping_add(6);
                fl_a = eax; fl_b = addo;
                ebx = eax;
                eax = 0x51EB851F;
                { let p = (eax as i32 as i64) * (esi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                fl_c = (((edx as i32) >> (4 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (4 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                esi = edx;
                fl_c = (esi >> (31 - 1)) & 1;
                esi = (esi >> (0x1F & 31));
                fl_a = esi; fl_b = 0;
                let addo = edx;
                esi = esi.wrapping_add(edx);
                fl_a = esi; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x534E90);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x534E90); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x534E00, 0x534E90);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0;
                fl_a = 0; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x534E9C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5978a0(&mut r) { self.gen_bt.push(0x534E9C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x534E00, 0x534E9C);
                ecx = self.m.r32(edi.wrapping_add(0x488));
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x10);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x18);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(ecx.wrapping_add(0x7324));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(ecx.wrapping_add(0x7328));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ecx.wrapping_add(0x544));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x534ED0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb070(&mut r) { self.gen_bt.push(0x534ED0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x534E00, 0x534ED0);
                edx = self.m.r32(esp.wrapping_add(0xC));
                edi = self.m.r32(edi.wrapping_add(0x488));
                ecx = self.m.r32(edi.wrapping_add(4));
                esi = self.m.r32(ecx);
                { let v = 0x100000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x18));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edi.wrapping_add(0x77B0));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                edx = 0x40;
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                eax = self.m.r32(esi.wrapping_add(0x50));
                fl_c = ((edx as u64) >> (32 - 16)) as u32 & 1;
                edx = edx.wrapping_shl(0x10 & 31);
                fl_a = edx; fl_b = 0;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x534F0C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x534F0C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x534E00, 0x534F0C);
                pc = 0x534F0C;
                continue;
            }
            0x534F0C => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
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

    /// WA 0x534f20 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_534f20(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x534F20, 0);
        let mut pc = 0x534F20u32;
        loop {
            match pc {
            0x534F20 => {
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                fl_a = self.m.r32(esi.wrapping_add(0x484)); fl_b = 1;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a != fl_b { pc = 0x534FF5; continue; }
                pc = 0x534F35;
                continue;
            }
            0x534F35 => {
                ebx = self.m.r32(esi.wrapping_add(0x488));
                fl_a = self.m.r32(ebx.wrapping_add(0x1C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x534FF5; continue; }
                pc = 0x534F45;
                continue;
            }
            0x534F45 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x534F4A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52db60(&mut r) { self.gen_bt.push(0x534F4A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x534F20, 0x534F4A);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x534FF5; continue; }
                pc = 0x534F52;
                continue;
            }
            0x534F52 => {
                eax = ebx;
                ecx = self.m.r32(eax.wrapping_add(0x77D4));
                eax = 0x51EB851F;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = self.m.r32(ebx.wrapping_add(0x18));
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
                ecx = (ecx & !0xFF) | (((ecx & 0xFF) & 1) & 0xFF);
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = 0; fl_b = (((ecx & 0xFF)) & 0xFF);
                ecx = (ecx & !0xFF) | ((0u32.wrapping_sub((ecx & 0xFF))) & 0xFF);
                { let v = 0x6B6; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                ecx = ecx & 0xFFFFFFFA;
                fl_a = ecx; fl_b = 0;
                let addo = 6;
                ecx = ecx.wrapping_add(6);
                fl_a = ecx; fl_b = addo;
                edi = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x534F88);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x534F88); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x534F20, 0x534F88);
                ecx = self.m.r32(esi.wrapping_add(0x488));
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x10);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x18);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(ecx.wrapping_add(0x7324));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(ecx.wrapping_add(0x7328));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ecx.wrapping_add(0x544));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x534FB9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb070(&mut r) { self.gen_bt.push(0x534FB9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x534F20, 0x534FB9);
                edx = self.m.r32(esp.wrapping_add(0xC));
                esi = self.m.r32(esi.wrapping_add(0x488));
                ecx = self.m.r32(esi.wrapping_add(4));
                edi = self.m.r32(ecx);
                { let v = 0x100000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x18));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x77B0));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                edx = 0x40;
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                eax = self.m.r32(edi.wrapping_add(0x50));
                fl_c = ((edx as u64) >> (32 - 16)) as u32 & 1;
                edx = edx.wrapping_shl(0x10 & 31);
                fl_a = edx; fl_b = 0;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x534FF5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x534FF5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x534F20, 0x534FF5);
                pc = 0x534FF5;
                continue;
            }
            0x534FF5 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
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

    /// WA 0x535000 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_535000(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x535000, 0);
        let mut pc = 0x535000u32;
        loop {
            match pc {
            0x535000 => {
                fl_a = esp; fl_b = 0xC;
                esp = esp.wrapping_sub(0xC);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                eax = self.m.r32(esi.wrapping_add(0x488));
                eax = self.m.r32(eax.wrapping_add(0x77AC));
                ecx = self.m.r32(esi.wrapping_add(0x440));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                eax = ecx;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = 0x10000;
                fl_a = edx; fl_b = self.m.r32(esi.wrapping_add(0x424));
                edx = edx.wrapping_sub(self.m.r32(esi.wrapping_add(0x424)));
                let addo = 8;
                ecx = ecx.wrapping_add(8);
                fl_a = ecx; fl_b = addo;
                ecx = ecx.wrapping_mul(edx);
                ebx = eax;
                fl_c = (((ebx as i32) >> (1 - 1)) as u32) & 1;
                ebx = (((ebx as i32) >> (1 & 31)) as u32);
                fl_a = ebx; fl_b = 0;
                fl_c = (((edi as i32) >> (1 - 1)) as u32) & 1;
                edi = (((edi as i32) >> (1 & 31)) as u32);
                fl_a = edi; fl_b = 0;
                fl_a = ebx; fl_b = edi;
                ebx = ebx.wrapping_sub(edi);
                let addo = 8;
                ebx = ebx.wrapping_add(8);
                fl_a = ebx; fl_b = addo;
                fl_c = ((ebx as u64) >> (32 - 16)) as u32 & 1;
                ebx = ebx.wrapping_shl(0x10 & 31);
                fl_a = ebx; fl_b = 0;
                fl_a = ebx; fl_b = ecx;
                ebx = ebx.wrapping_sub(ecx);
                ecx = self.m.r32(esi.wrapping_add(0x42C));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x535106; continue; }
                pc = 0x535054;
                continue;
            }
            0x535054 => {
                eax = self.m.r32(esi.wrapping_add(0x448));
                ebp = self.m.r32(esi.wrapping_add(0x44C));
                self.m.w32(esp.wrapping_add(0x14), (eax));
                eax = self.m.r32(esi.wrapping_add(0x444));
                edi = self.m.r32(esi.wrapping_add(0x38));
                fl_a = eax; fl_b = ebp;
                eax = eax.wrapping_sub(ebp);
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = ebp.wrapping_add(8);
                edx = edx.wrapping_mul(ecx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(0x400000);
                self.m.w32(esp.wrapping_add(0x10), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53508D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_540b00(&mut r) { self.gen_bt.push(0x53508D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x535000, 0x53508D);
                edi = self.m.r32(esp.wrapping_add(0x14));
                ecx = self.m.r32(esi.wrapping_add(0x488));
                ecx = self.m.r32(ecx.wrapping_add(4));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x50));
                { let v = 0x100000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x28));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5350B3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5350B3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x535000, 0x5350B3);
                fl_a = self.m.r32(esi.wrapping_add(0x434)); fl_b = 2;
                if fl_a != fl_b { pc = 0x535106; continue; }
                pc = 0x5350BC;
                continue;
            }
            0x5350BC => {
                eax = self.m.r32(esi.wrapping_add(0x488));
                edi = self.m.r32(eax.wrapping_add(4));
                ecx = self.m.r32(esi.wrapping_add(0x38));
                eax = ebp;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = self.m.r32(ecx.wrapping_add(0x14));
                ecx = self.m.r32(ecx.wrapping_add(0x10));
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                eax = self.m.r32(esp.wrapping_add(0x14));
                let addo = 0xA;
                edx = edx.wrapping_add(0xA);
                fl_a = edx; fl_b = addo;
                fl_c = ((edx as u64) >> (32 - 16)) as u32 & 1;
                edx = edx.wrapping_shl(0x10 & 31);
                fl_a = edx; fl_b = 0;
                let addo = self.m.r32(esp.wrapping_add(0x10));
                edx = edx.wrapping_add(self.m.r32(esp.wrapping_add(0x10)));
                fl_a = edx; fl_b = addo;
                { let v = 0xA000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x20; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                eax = self.m.r32(edi);
                edx = self.m.r32(eax.wrapping_add(0x4C));
                let addo = 0xA;
                ecx = ecx.wrapping_add(0xA);
                fl_a = ecx; fl_b = addo;
                fl_c = ((ecx as u64) >> (32 - 16)) as u32 & 1;
                ecx = ecx.wrapping_shl(0x10 & 31);
                fl_a = ecx; fl_b = 0;
                let addo = ebx;
                ecx = ecx.wrapping_add(ebx);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x535106);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x535106); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x535000, 0x535106);
                pc = 0x535106;
                continue;
            }
            0x535106 => {
                fl_a = self.m.r32(esi.wrapping_add(0x424)); fl_b = 0;
                if fl_a == fl_b { pc = 0x53519E; continue; }
                pc = 0x535113;
                continue;
            }
            0x535113 => {
                eax = self.m.r32(esi.wrapping_add(0x444));
                edi = self.m.r32(esi.wrapping_add(0x30));
                ebp = self.m.r32(esi.wrapping_add(0x440));
                self.m.w32(esp.wrapping_add(0x14), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53512B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_540b00(&mut r) { self.gen_bt.push(0x53512B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x535000, 0x53512B);
                edi = self.m.r32(esp.wrapping_add(0x14));
                ecx = self.m.r32(esi.wrapping_add(0x488));
                ecx = self.m.r32(ecx.wrapping_add(4));
                edx = self.m.r32(ecx);
                { let v = 0x100000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(0x50));
                { let v = 0xFFC00000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x535151);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x535151); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x535000, 0x535151);
                fl_a = self.m.r32(esi.wrapping_add(0x434)); fl_b = 1;
                if fl_a != fl_b { pc = 0x53519E; continue; }
                pc = 0x53515A;
                continue;
            }
            0x53515A => {
                eax = self.m.r32(esp.wrapping_add(0x14));
                edi = self.m.r32(esi.wrapping_add(0x30));
                ecx = self.m.r32(esi.wrapping_add(0x488));
                ecx = self.m.r32(ecx.wrapping_add(4));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = self.m.r32(edi.wrapping_add(0x14));
                esi = self.m.r32(ecx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                fl_a = edx; fl_b = 0x36;
                edx = edx.wrapping_sub(0x36);
                fl_c = ((edx as u64) >> (32 - 16)) as u32 & 1;
                edx = edx.wrapping_shl(0x10 & 31);
                fl_a = edx; fl_b = 0;
                { let v = 0xA000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x20; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = self.m.r32(edi.wrapping_add(0x10));
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                eax = self.m.r32(esi.wrapping_add(0x4C));
                let addo = 0xA;
                edx = edx.wrapping_add(0xA);
                fl_a = edx; fl_b = addo;
                fl_c = ((edx as u64) >> (32 - 16)) as u32 & 1;
                edx = edx.wrapping_shl(0x10 & 31);
                fl_a = edx; fl_b = 0;
                let addo = ebx;
                edx = edx.wrapping_add(ebx);
                fl_a = edx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53519E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x53519E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x535000, 0x53519E);
                pc = 0x53519E;
                continue;
            }
            0x53519E => {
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
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5351b0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5351b0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5351B0, 0);
        let mut pc = 0x5351B0u32;
        loop {
            match pc {
            0x5351B0 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                eax = self.m.r32(esi.wrapping_add(0x488));
                ecx = self.m.r32(eax);
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 0x23; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5351C4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5351C4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5351B0, 0x5351C4);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5351F0; continue; }
                pc = 0x5351C8;
                continue;
            }
            0x5351C8 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5351CD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_534c30(&mut r) { self.gen_bt.push(0x5351CD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5351B0, 0x5351CD);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5351EA; continue; }
                pc = 0x5351D1;
                continue;
            }
            0x5351D1 => {
                ecx = self.m.r32(esi.wrapping_add(0x418));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x78; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5351E8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_526270(&mut r) { self.gen_bt.push(0x5351E8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5351B0, 0x5351E8);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5351EA => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5351F0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_535200(&mut r) { self.gen_bt.push(0x5351F0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5351B0, 0x5351F0);
                pc = 0x5351F0;
                continue;
            }
            0x5351F0 => {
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

    /// WA 0x535200 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_535200(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x535200, 0);
        let mut pc = 0x535200u32;
        loop {
            match pc {
            0x535200 => {
                fl_a = esp; fl_b = 0x408;
                esp = esp.wrapping_sub(0x408);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x410));
                eax = self.m.r32(ebx.wrapping_add(0x488));
                ecx = self.m.r32(ebx.wrapping_add(8));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0xC));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(eax.wrapping_add(4));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(ebx.wrapping_add(0x2C));
                eax = esp.wrapping_add(0x80);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x394; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x7D3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x535239);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x535239); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x535200, 0x535239);
                ecx = self.m.r32(ebx.wrapping_add(0x488));
                edx = self.m.r32(ecx.wrapping_add(0x7328));
                ecx = self.m.r32(edi.wrapping_add(0x18));
                eax = self.m.r32(edi.wrapping_add(0x14));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                self.m.w32(esp.wrapping_add(0x28), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53525C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f66e0(&mut r) { self.gen_bt.push(0x53525C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x535200, 0x53525C);
                edx = self.m.r32(ebx.wrapping_add(0x488));
                eax = self.m.r32(edx.wrapping_add(0x7324));
                edx = self.m.r32(esi);
                edx = self.m.r32(edx.wrapping_add(0x28));
                self.m.w32(esp.wrapping_add(0x24), (eax));
                eax = esp.wrapping_add(0x20);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x34);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x643F2B; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                ebp = 2;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53528B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x53528B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x535200, 0x53528B);
                eax = self.m.r32(ebx.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = (((self.m.r8(ecx.wrapping_add(0xD949)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x535656; continue; }
                pc = 0x5352A1;
                continue;
            }
            0x5352A1 => {
                eax = self.m.r32(eax.wrapping_add(0x18));
                ebp = (self.m.r8(ecx.wrapping_add(0xD94F)) as u32);
                { let v = 0x6BB; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5352B6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x5352B6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x535200, 0x5352B6);
                ecx = 1;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5352C4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5978a0(&mut r) { self.gen_bt.push(0x5352C4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x535200, 0x5352C4);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                ecx = esp.wrapping_add(0x20);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = eax;
                eax = self.m.r32(esi);
                eax = self.m.r32(eax.wrapping_add(0x28));
                edx = esp.wrapping_add(0x34);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5352DF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5352DF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x535200, 0x5352DF);
                eax = self.m.r32(esp.wrapping_add(0x18));
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x30));
                eax = eax.wrapping_sub(self.m.r32(esp.wrapping_add(0x30)));
                ecx = esp.wrapping_add(0x20);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x34);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi);
                eax = self.m.r32(eax.wrapping_add(0x1C));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x535306);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x535306); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x535200, 0x535306);
                ebp = self.m.r32(esp.wrapping_add(0x20));
                ecx = self.m.r32(esp.wrapping_add(0x24));
                eax = self.m.r32(esp.wrapping_add(0x18));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 3;
                ebp = ebp.wrapping_add(3);
                fl_a = ebp; fl_b = addo;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53531F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f67f0(&mut r) { self.gen_bt.push(0x53531F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x535200, 0x53531F);
                edx = self.m.r32(esp.wrapping_add(0x24));
                eax = self.m.r32(esp.wrapping_add(0x18));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 1;
                ebp = ebp.wrapping_add(1);
                fl_a = ebp; fl_b = addo;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x535334);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f67f0(&mut r) { self.gen_bt.push(0x535334); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x535200, 0x535334);
                edx = self.m.r32(ebx.wrapping_add(0x488));
                eax = self.m.r32(edx.wrapping_add(0x24));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                let addo = 1;
                ebp = ebp.wrapping_add(1);
                fl_a = ebp; fl_b = addo;
                fl_a = (((self.m.r8(eax.wrapping_add(0x44C)) as u32)) & 0xFF); fl_b = (((ecx & 0xFF)) & 0xFF);
                self.m.w32(esp.wrapping_add(0x14), (ecx));
                self.m.w32(esp.wrapping_add(0x28), (ecx));
                if fl_a <= fl_b { pc = 0x53540C; continue; }
                pc = 0x535356;
                continue;
            }
            0x535356 => {
                ebx = edx;
                ebx = self.m.r32(ebx.wrapping_add(0x24));
                ebx = (self.m.r8(ebx.wrapping_add(0x44C)) as u32);
                self.m.w32(esp.wrapping_add(0x38), (ebx));
                ebx = 0x51C;
                let addo = 0x455;
                eax = eax.wrapping_add(0x455);
                fl_a = eax; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x34), (ebx));
                self.m.w32(esp.wrapping_add(0x2C), (eax));
                pc = 0x535378;
                continue;
            }
            0x535378 => {
                fl_a = (((self.m.r8(eax.wrapping_sub(3)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x5353E4; continue; }
                pc = 0x53537E;
                continue;
            }
            0x53537E => {
                eax = self.m.r32(esp.wrapping_add(0x28));
                self.m.w32(esp.wrapping_add(eax.wrapping_mul(8)).wrapping_add(0x50), (ecx));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ebx.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x4618)); fl_b = ecx;
                if fl_a != fl_b { pc = 0x5353C0; continue; }
                pc = 0x535391;
                continue;
            }
            0x535391 => {
                eax = self.m.r32(ebx.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x4624));
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                if (fl_a as i32) <= 0 { pc = 0x5353C0; continue; }
                pc = 0x5353A0;
                continue;
            }
            0x5353A0 => {
                eax = ebx.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x4188);
                ebx = self.m.r32(esp.wrapping_add(0x1C));
                pc = 0x5353B0;
                continue;
            }
            0x5353B0 => {
                let addo = self.m.r32(eax);
                ecx = ecx.wrapping_add(self.m.r32(eax));
                fl_a = ecx; fl_b = addo;
                let addo = 0x9C;
                eax = eax.wrapping_add(0x9C);
                fl_a = eax; fl_b = addo;
                fl_a = ebx; fl_b = 1;
                ebx = ebx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x5353B0; continue; }
                pc = 0x5353BC;
                continue;
            }
            0x5353BC => {
                ebx = self.m.r32(esp.wrapping_add(0x34));
                pc = 0x5353C0;
                continue;
            }
            0x5353C0 => {
                eax = self.m.r32(esp.wrapping_add(0x2C));
                eax = (self.m.r8(eax) as u32);
                eax = eax.wrapping_mul(0x2710);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                ecx = eax;
                eax = self.m.r32(esp.wrapping_add(0x28));
                self.m.w32(esp.wrapping_add(eax.wrapping_mul(8)).wrapping_add(0x54), (ecx));
                ecx = self.m.r32(esp.wrapping_add(0x14));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x28), (eax));
                pc = 0x5353E4;
                continue;
            }
            0x5353E4 => {
                eax = self.m.r32(esp.wrapping_add(0x2C));
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 0x51C;
                ebx = ebx.wrapping_add(0x51C);
                fl_a = ebx; fl_b = addo;
                let addo = 0xBB8;
                eax = eax.wrapping_add(0xBB8);
                fl_a = eax; fl_b = addo;
                fl_a = ecx; fl_b = self.m.r32(esp.wrapping_add(0x38));
                self.m.w32(esp.wrapping_add(0x14), (ecx));
                self.m.w32(esp.wrapping_add(0x34), (ebx));
                self.m.w32(esp.wrapping_add(0x2C), (eax));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x535378; continue; }
                pc = 0x53540C;
                continue;
            }
            0x53540C => {
                edx = self.m.r32(esp.wrapping_add(0x28));
                eax = edx.wrapping_sub(1);
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x535495; continue; }
                pc = 0x535417;
                continue;
            }
            0x535417 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                ebx = 1;
                self.m.w32(esp.wrapping_add(0x14), (ecx));
                self.m.w32(esp.wrapping_add(0x2C), (ebx));
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                pc = 0x535430;
                continue;
            }
            0x535430 => {
                fl_a = ebx; fl_b = edx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x535480; continue; }
                pc = 0x535434;
                continue;
            }
            0x535434 => {
                fl_a = edx; fl_b = ebx;
                edx = edx.wrapping_sub(ebx);
                eax = esp.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x58);
                self.m.w32(esp.wrapping_add(0x34), (edx));
                pc = 0x535440;
                continue;
            }
            0x535440 => {
                edx = self.m.r32(esp.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x54));
                fl_a = edx; fl_b = self.m.r32(eax.wrapping_add(4));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x53546E; continue; }
                pc = 0x535449;
                continue;
            }
            0x535449 => {
                ebx = self.m.r32(esp.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x54));
                edx = esp.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x50);
                ecx = self.m.r32(edx);
                self.m.w32(esp.wrapping_add(0x3C), (ebx));
                ebx = self.m.r32(eax);
                self.m.w32(edx, (ebx));
                ebx = self.m.r32(eax.wrapping_add(4));
                self.m.w32(edx.wrapping_add(4), (ebx));
                self.m.w32(eax, (ecx));
                ecx = self.m.r32(esp.wrapping_add(0x3C));
                self.m.w32(eax.wrapping_add(4), (ecx));
                ecx = self.m.r32(esp.wrapping_add(0x14));
                pc = 0x53546E;
                continue;
            }
            0x53546E => {
                let addo = 8;
                eax = eax.wrapping_add(8);
                fl_a = eax; fl_b = addo;
                fl_a = self.m.r32(esp.wrapping_add(0x34)); fl_b = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x34)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(0x34), v); }
                if fl_a != fl_b { pc = 0x535440; continue; }
                pc = 0x535478;
                continue;
            }
            0x535478 => {
                edx = self.m.r32(esp.wrapping_add(0x28));
                ebx = self.m.r32(esp.wrapping_add(0x2C));
                pc = 0x535480;
                continue;
            }
            0x535480 => {
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                let addo = 8;
                ecx = ecx.wrapping_add(8);
                fl_a = ecx; fl_b = addo;
                fl_a = self.m.r32(esp.wrapping_add(0x1C)); fl_b = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x1C)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(0x1C), v); }
                self.m.w32(esp.wrapping_add(0x2C), (ebx));
                self.m.w32(esp.wrapping_add(0x14), (ecx));
                if fl_a != fl_b { pc = 0x535430; continue; }
                pc = 0x535495;
                continue;
            }
            0x535495 => {
                fl_a = edx & edx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (0));
                if (fl_a as i32) <= 0 { pc = 0x5355CB; continue; }
                pc = 0x5354A5;
                continue;
            }
            0x5354A5 => {
                pc = 0x5354B0;
                continue;
            }
            0x5354B0 => {
                edx = self.m.r32(esp.wrapping_add(0x14));
                ebx = self.m.r32(esp.wrapping_add(edx.wrapping_mul(8)).wrapping_add(0x50));
                eax = self.m.r32(esp.wrapping_add(0x41C));
                ebx = ebx.wrapping_mul(0xBB8);
                ecx = self.m.r32(eax.wrapping_add(0x488));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                ecx = (self.m.r8(edx.wrapping_add(ebx.wrapping_mul(1)).wrapping_add(0x451)) as u32);
                eax = edx.wrapping_add(ebx.wrapping_mul(1));
                edx = self.m.r32(esi);
                edx = self.m.r32(edx.wrapping_add(0x28));
                self.m.w32(esp.wrapping_add(0x38), (ecx));
                ecx = esp.wrapping_add(0x20);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x34);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x456;
                eax = eax.wrapping_add(0x456);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                self.m.w32(esp.wrapping_add(0x44), (eax));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5354FC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5354FC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x535200, 0x5354FC);
                eax = self.m.r32(esp.wrapping_add(0x38));
                let addo = 9;
                eax = eax.wrapping_add(9);
                fl_a = eax; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                eax = self.m.r32(esp.wrapping_add(0x18));
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x30));
                eax = eax.wrapping_sub(self.m.r32(esp.wrapping_add(0x30)));
                ecx = esp.wrapping_add(0x20);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x38));
                edx = esp.wrapping_add(0x34);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = self.m.r32(esp.wrapping_add(0x24));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = eax; fl_b = 0x10;
                eax = eax.wrapping_sub(0x10);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi);
                eax = self.m.r32(eax.wrapping_add(0x1C));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x535537);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x535537); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x535200, 0x535537);
                ecx = self.m.r32(esp.wrapping_add(0x41C));
                edx = self.m.r32(ecx.wrapping_add(0x488));
                eax = self.m.r32(edx.wrapping_add(0x24));
                ecx = (self.m.r8(eax.wrapping_add(ebx.wrapping_mul(1)).wrapping_add(0x455)) as u32);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x44);
                { let v = 0x64CBDC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53555F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d125a(&mut r) { self.gen_bt.push(0x53555F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x535200, 0x53555F);
                eax = self.m.r32(esi);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                ecx = esp.wrapping_add(0x20);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x34);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(eax.wrapping_add(0x28));
                ecx = esp.wrapping_add(0x48);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53557C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x53557C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x535200, 0x53557C);
                ebx = self.m.r32(esi);
                eax = esp.wrapping_add(0x20);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x34));
                ecx = esp.wrapping_add(0x34);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x20));
                edx = esp.wrapping_add(0x48);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = ecx; fl_b = 0x14;
                ecx = ecx.wrapping_sub(0x14);
                edx = self.m.r32(esp.wrapping_add(0x2C));
                eax = self.m.r32(ebx.wrapping_add(0x1C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5355AE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5355AE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x535200, 0x5355AE);
                eax = self.m.r32(esp.wrapping_add(0x14));
                ecx = self.m.r32(esp.wrapping_add(0x20));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x28));
                ebp = ecx.wrapping_add(ebp.wrapping_mul(1)).wrapping_add(1);
                self.m.w32(esp.wrapping_add(0x14), (eax));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5354B0; continue; }
                pc = 0x5355CB;
                continue;
            }
            0x5355CB => {
                esi = self.m.r32(esp.wrapping_add(0x18));
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = esi;
                if (fl_a as i32) <= 0 { pc = 0x53560C; continue; }
                pc = 0x5355D7;
                continue;
            }
            0x5355D7 => {
                fl_a = ebp; fl_b = self.m.r32(edi.wrapping_add(0x20));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x53560C; continue; }
                pc = 0x5355DC;
                continue;
            }
            0x5355DC => {
                fl_a = ebp; fl_b = self.m.r32(edi.wrapping_add(0x28));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x53560C; continue; }
                pc = 0x5355E1;
                continue;
            }
            0x5355E1 => {
                ecx = self.m.r32(edi.wrapping_add(0x24));
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x53560C; continue; }
                pc = 0x5355E8;
                continue;
            }
            0x5355E8 => {
                eax = self.m.r32(edi.wrapping_add(0x1C));
                fl_a = esi; fl_b = eax;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x53560C; continue; }
                pc = 0x5355EF;
                continue;
            }
            0x5355EF => {
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x5355F5; continue; }
                pc = 0x5355F3;
                continue;
            }
            0x5355F3 => {
                ebx = eax;
                pc = 0x5355F5;
                continue;
            }
            0x5355F5 => {
                fl_a = esi; fl_b = ecx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5355FB; continue; }
                pc = 0x5355F9;
                continue;
            }
            0x5355F9 => {
                edx = ecx;
                pc = 0x5355FB;
                continue;
            }
            0x5355FB => {
                ecx = self.m.r32(esp.wrapping_add(0x24));
                eax = self.m.r32(edi);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(eax.wrapping_add(4));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53560C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x53560C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x535200, 0x53560C);
                pc = 0x53560C;
                continue;
            }
            0x53560C => {
                let addo = 1;
                ebp = ebp.wrapping_add(1);
                fl_a = ebp; fl_b = addo;
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = esi;
                if (fl_a as i32) <= 0 { pc = 0x53564C; continue; }
                pc = 0x535617;
                continue;
            }
            0x535617 => {
                fl_a = ebp; fl_b = self.m.r32(edi.wrapping_add(0x20));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x53564C; continue; }
                pc = 0x53561C;
                continue;
            }
            0x53561C => {
                fl_a = ebp; fl_b = self.m.r32(edi.wrapping_add(0x28));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x53564C; continue; }
                pc = 0x535621;
                continue;
            }
            0x535621 => {
                ecx = self.m.r32(edi.wrapping_add(0x24));
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x53564C; continue; }
                pc = 0x535628;
                continue;
            }
            0x535628 => {
                eax = self.m.r32(edi.wrapping_add(0x1C));
                fl_a = esi; fl_b = eax;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x53564C; continue; }
                pc = 0x53562F;
                continue;
            }
            0x53562F => {
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x535635; continue; }
                pc = 0x535633;
                continue;
            }
            0x535633 => {
                ebx = eax;
                pc = 0x535635;
                continue;
            }
            0x535635 => {
                fl_a = esi; fl_b = ecx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x53563B; continue; }
                pc = 0x535639;
                continue;
            }
            0x535639 => {
                edx = ecx;
                pc = 0x53563B;
                continue;
            }
            0x53563B => {
                ecx = self.m.r32(esp.wrapping_add(0x24));
                eax = self.m.r32(edi);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(eax.wrapping_add(4));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53564C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x53564C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x535200, 0x53564C);
                pc = 0x53564C;
                continue;
            }
            0x53564C => {
                ebx = self.m.r32(esp.wrapping_add(0x41C));
                let addo = 1;
                ebp = ebp.wrapping_add(1);
                fl_a = ebp; fl_b = addo;
                pc = 0x535656;
                continue;
            }
            0x535656 => {
                eax = self.m.r32(ebx.wrapping_add(0x30));
                ecx = self.m.r32(eax);
                edx = self.m.r32(ecx.wrapping_add(0x14));
                ecx = self.m.r32(ecx.wrapping_add(0x18));
                esi = 0;
                fl_a = 0; fl_b = 0;
                let addo = 2;
                ebp = ebp.wrapping_add(2);
                fl_a = ebp; fl_b = addo;
                fl_a = self.m.r32(eax.wrapping_add(0x10)); fl_b = esi;
                self.m.w32(eax.wrapping_add(0x18), (esi));
                self.m.w32(eax.wrapping_add(0x1C), (esi));
                self.m.w32(eax.wrapping_add(0x20), (esi));
                self.m.w32(eax.wrapping_add(0x24), (edx));
                self.m.w32(eax.wrapping_add(0x28), (ecx));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x53567D; continue; }
                pc = 0x53567A;
                continue;
            }
            0x53567A => {
                self.m.w32(eax.wrapping_add(0x10), (esi));
                pc = 0x53567D;
                continue;
            }
            0x53567D => {
                fl_a = self.m.r32(eax.wrapping_add(0x14)); fl_b = esi;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x535685; continue; }
                pc = 0x535682;
                continue;
            }
            0x535682 => {
                self.m.w32(eax.wrapping_add(0x14), (esi));
                pc = 0x535685;
                continue;
            }
            0x535685 => {
                fl_a = self.m.r32(eax.wrapping_add(0x10)); fl_b = edx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x53568D; continue; }
                pc = 0x53568A;
                continue;
            }
            0x53568A => {
                self.m.w32(eax.wrapping_add(0x10), (edx));
                pc = 0x53568D;
                continue;
            }
            0x53568D => {
                fl_a = self.m.r32(eax.wrapping_add(0x14)); fl_b = ecx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x535695; continue; }
                pc = 0x535692;
                continue;
            }
            0x535692 => {
                self.m.w32(eax.wrapping_add(0x14), (ecx));
                pc = 0x535695;
                continue;
            }
            0x535695 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(eax.wrapping_add(0x2C), (esi));
                self.m.w32(eax.wrapping_add(0x3B0), (esi));
                eax = self.m.r32(ebx.wrapping_add(0x488));
                eax = self.m.r32(eax.wrapping_add(0x18));
                { let v = 0x6BC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5356B4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x5356B4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x535200, 0x5356B4);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                eax = self.m.r32(esp.wrapping_add(0x1C));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ebx.wrapping_add(0x30));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x44), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5356D3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5408f0(&mut r) { self.gen_bt.push(0x5356D3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x535200, 0x5356D3);
                eax = self.m.r32(ebx.wrapping_add(0x488));
                fl_a = self.m.r32(eax.wrapping_add(0x1C)); fl_b = 0;
                ecx = self.m.r32(esp.wrapping_add(0x20));
                ebp = ecx.wrapping_add(ebp.wrapping_mul(1)).wrapping_add(1);
                if fl_a != fl_b { pc = 0x535798; continue; }
                pc = 0x5356EB;
                continue;
            }
            0x5356EB => {
                fl_a = self.m.r32(esp.wrapping_add(0x84)); fl_b = 0;
                if fl_a != fl_b { pc = 0x535798; continue; }
                pc = 0x5356F9;
                continue;
            }
            0x5356F9 => {
                fl_a = (((self.m.r8(ebx.wrapping_add(0x490)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x535798; continue; }
                pc = 0x535706;
                continue;
            }
            0x535706 => {
                fl_a = self.m.r32(esp.wrapping_add(0x8C)); fl_b = 0;
                if fl_a != fl_b { pc = 0x53575A; continue; }
                pc = 0x535710;
                continue;
            }
            0x535710 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x478)); fl_b = 0;
                if fl_a != fl_b { pc = 0x53575A; continue; }
                pc = 0x535719;
                continue;
            }
            0x535719 => {
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = (((self.m.r8(ecx.wrapping_add(0xD941)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x53575A; continue; }
                pc = 0x535725;
                continue;
            }
            0x535725 => {
                fl_a = (((self.m.r8(ecx.wrapping_add(0xD948)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x53575A; continue; }
                pc = 0x53572E;
                continue;
            }
            0x53572E => {
                eax = self.m.r32(eax.wrapping_add(0x18));
                { let v = 0x6BE; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53573C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53573C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x535200, 0x53573C);
                esi = self.m.r32(ebx.wrapping_add(0x30));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x40));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x535752);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5408f0(&mut r) { self.gen_bt.push(0x535752); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x535200, 0x535752);
                edx = self.m.r32(esp.wrapping_add(0x20));
                ebp = edx.wrapping_add(ebp.wrapping_mul(1)).wrapping_add(1);
                pc = 0x53575A;
                continue;
            }
            0x53575A => {
                eax = self.m.r32(ebx.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = (((self.m.r8(ecx.wrapping_add(0xD947)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x535798; continue; }
                pc = 0x53576C;
                continue;
            }
            0x53576C => {
                eax = self.m.r32(eax.wrapping_add(0x18));
                { let v = 0x6BF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53577A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53577A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x535200, 0x53577A);
                esi = self.m.r32(ebx.wrapping_add(0x30));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x40));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x535790);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5408f0(&mut r) { self.gen_bt.push(0x535790); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x535200, 0x535790);
                edx = self.m.r32(esp.wrapping_add(0x20));
                ebp = edx.wrapping_add(ebp.wrapping_mul(1)).wrapping_add(1);
                pc = 0x535798;
                continue;
            }
            0x535798 => {
                eax = self.m.r32(ebx.wrapping_add(0x488));
                eax = self.m.r32(eax.wrapping_add(0x18));
                { let v = 0x6C0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5357AC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x5357AC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x535200, 0x5357AC);
                esi = self.m.r32(ebx.wrapping_add(0x30));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x40));
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5357C2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5408f0(&mut r) { self.gen_bt.push(0x5357C2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x535200, 0x5357C2);
                edx = self.m.r32(ebx.wrapping_add(0x488));
                eax = self.m.r32(edx.wrapping_add(0x18));
                ecx = self.m.r32(esp.wrapping_add(0x20));
                { let v = 0x6BD; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = ecx.wrapping_add(ebp.wrapping_mul(1)).wrapping_add(1);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5357DE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x5357DE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x535200, 0x5357DE);
                ecx = self.m.r32(ebx.wrapping_add(0x488));
                edx = self.m.r32(ecx.wrapping_add(0x7324));
                esi = self.m.r32(ebx.wrapping_add(0x30));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx.wrapping_add(0x420);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 6;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x535805);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5408f0(&mut r) { self.gen_bt.push(0x535805); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x535200, 0x535805);
                edx = self.m.r32(esp.wrapping_add(0x20));
                eax = edx.wrapping_add(ebp.wrapping_mul(1)).wrapping_add(3);
                self.m.w32(esp.wrapping_add(0x14), (eax));
                eax = self.m.r32(esp.wrapping_add(0x18));
                let addo = 0xFFFFFFFF;
                eax = eax.wrapping_add(0xFFFFFFFF);
                fl_a = eax; fl_b = addo;
                ecx = 1;
                fl_a = eax; fl_b = ecx;
                self.m.w32(esp.wrapping_add(0x28), (eax));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x53585D; continue; }
                pc = 0x535825;
                continue;
            }
            0x535825 => {
                fl_a = self.m.r32(edi.wrapping_add(0x20)); fl_b = 0;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x53585D; continue; }
                pc = 0x53582B;
                continue;
            }
            0x53582B => {
                fl_a = self.m.r32(edi.wrapping_add(0x28)); fl_b = 0;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x53585D; continue; }
                pc = 0x535831;
                continue;
            }
            0x535831 => {
                esi = self.m.r32(edi.wrapping_add(0x24));
                fl_a = esi; fl_b = ecx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x53585D; continue; }
                pc = 0x535838;
                continue;
            }
            0x535838 => {
                edx = self.m.r32(edi.wrapping_add(0x1C));
                fl_a = eax; fl_b = edx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x53585D; continue; }
                pc = 0x53583F;
                continue;
            }
            0x53583F => {
                fl_a = edx; fl_b = ecx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x535845; continue; }
                pc = 0x535843;
                continue;
            }
            0x535843 => {
                ecx = edx;
                pc = 0x535845;
                continue;
            }
            0x535845 => {
                fl_a = eax; fl_b = esi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x53584B; continue; }
                pc = 0x535849;
                continue;
            }
            0x535849 => {
                eax = esi;
                pc = 0x53584B;
                continue;
            }
            0x53584B => {
                esi = self.m.r32(esp.wrapping_add(0x24));
                edx = self.m.r32(edi);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(4));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53585D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x53585D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x535200, 0x53585D);
                pc = 0x53585D;
                continue;
            }
            0x53585D => {
                esi = self.m.r32(esp.wrapping_add(0x18));
                ebp = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = esi;
                if (fl_a as i32) <= 0 { pc = 0x5358AA; continue; }
                pc = 0x535869;
                continue;
            }
            0x535869 => {
                eax = 1;
                fl_a = self.m.r32(edi.wrapping_add(0x20)); fl_b = eax;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5358AA; continue; }
                pc = 0x535873;
                continue;
            }
            0x535873 => {
                fl_a = self.m.r32(edi.wrapping_add(0x28)); fl_b = eax;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5358AA; continue; }
                pc = 0x535878;
                continue;
            }
            0x535878 => {
                ecx = self.m.r32(edi.wrapping_add(0x24));
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x5358AA; continue; }
                pc = 0x53587F;
                continue;
            }
            0x53587F => {
                eax = self.m.r32(edi.wrapping_add(0x1C));
                fl_a = edx; fl_b = eax;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5358A8; continue; }
                pc = 0x535886;
                continue;
            }
            0x535886 => {
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x53588C; continue; }
                pc = 0x53588A;
                continue;
            }
            0x53588A => {
                ebp = eax;
                pc = 0x53588C;
                continue;
            }
            0x53588C => {
                esi = edx;
                fl_a = esi; fl_b = ecx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x535894; continue; }
                pc = 0x535892;
                continue;
            }
            0x535892 => {
                edx = ecx;
                pc = 0x535894;
                continue;
            }
            0x535894 => {
                ecx = self.m.r32(esp.wrapping_add(0x24));
                eax = self.m.r32(edi);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(eax.wrapping_add(4));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5358A6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5358A6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x535200, 0x5358A6);
                pc = 0x5358AA;
                continue;
            }
            0x5358A8 => {
                esi = edx;
                pc = 0x5358AA;
                continue;
            }
            0x5358AA => {
                ebp = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = esi;
                if (fl_a as i32) <= 0 { pc = 0x5358EF; continue; }
                pc = 0x5358B2;
                continue;
            }
            0x5358B2 => {
                esi = self.m.r32(esp.wrapping_add(0x14));
                fl_a = esi; fl_b = self.m.r32(edi.wrapping_add(0x20));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5358EF; continue; }
                pc = 0x5358BB;
                continue;
            }
            0x5358BB => {
                fl_a = esi; fl_b = self.m.r32(edi.wrapping_add(0x28));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5358EF; continue; }
                pc = 0x5358C0;
                continue;
            }
            0x5358C0 => {
                ecx = self.m.r32(edi.wrapping_add(0x24));
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x5358EF; continue; }
                pc = 0x5358C7;
                continue;
            }
            0x5358C7 => {
                eax = self.m.r32(edi.wrapping_add(0x1C));
                fl_a = self.m.r32(esp.wrapping_add(0x18)); fl_b = eax;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5358EF; continue; }
                pc = 0x5358D0;
                continue;
            }
            0x5358D0 => {
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x5358D6; continue; }
                pc = 0x5358D4;
                continue;
            }
            0x5358D4 => {
                ebp = eax;
                pc = 0x5358D6;
                continue;
            }
            0x5358D6 => {
                fl_a = self.m.r32(esp.wrapping_add(0x18)); fl_b = ecx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5358DE; continue; }
                pc = 0x5358DC;
                continue;
            }
            0x5358DC => {
                edx = ecx;
                pc = 0x5358DE;
                continue;
            }
            0x5358DE => {
                ecx = self.m.r32(esp.wrapping_add(0x24));
                eax = self.m.r32(edi);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(eax.wrapping_add(4));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5358EF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5358EF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x535200, 0x5358EF);
                pc = 0x5358EF;
                continue;
            }
            0x5358EF => {
                esi = self.m.r32(esp.wrapping_add(0x14));
                eax = self.m.r32(esp.wrapping_add(0x28));
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                ebp = 1;
                fl_a = eax; fl_b = ebp;
                self.m.w32(esp.wrapping_add(0x1C), (esi));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x53593C; continue; }
                pc = 0x535907;
                continue;
            }
            0x535907 => {
                fl_a = esi; fl_b = self.m.r32(edi.wrapping_add(0x20));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x53593C; continue; }
                pc = 0x53590C;
                continue;
            }
            0x53590C => {
                fl_a = esi; fl_b = self.m.r32(edi.wrapping_add(0x28));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x53593C; continue; }
                pc = 0x535911;
                continue;
            }
            0x535911 => {
                edx = self.m.r32(edi.wrapping_add(0x24));
                fl_a = edx; fl_b = ebp;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x53593C; continue; }
                pc = 0x535918;
                continue;
            }
            0x535918 => {
                ecx = self.m.r32(edi.wrapping_add(0x1C));
                fl_a = eax; fl_b = ecx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x53593C; continue; }
                pc = 0x53591F;
                continue;
            }
            0x53591F => {
                fl_a = ecx; fl_b = ebp;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x535925; continue; }
                pc = 0x535923;
                continue;
            }
            0x535923 => {
                ebp = ecx;
                pc = 0x535925;
                continue;
            }
            0x535925 => {
                fl_a = eax; fl_b = edx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x53592B; continue; }
                pc = 0x535929;
                continue;
            }
            0x535929 => {
                eax = edx;
                pc = 0x53592B;
                continue;
            }
            0x53592B => {
                ecx = self.m.r32(esp.wrapping_add(0x24));
                edx = self.m.r32(edi);
                edx = self.m.r32(edx.wrapping_add(4));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53593C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x53593C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x535200, 0x53593C);
                pc = 0x53593C;
                continue;
            }
            0x53593C => {
                edx = self.m.r32(esp.wrapping_add(0x14));
                ebp = 1;
                fl_a = edx; fl_b = ebp;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x535983; continue; }
                pc = 0x535949;
                continue;
            }
            0x535949 => {
                fl_a = self.m.r32(edi.wrapping_add(0x1C)); fl_b = 0;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x535983; continue; }
                pc = 0x53594F;
                continue;
            }
            0x53594F => {
                fl_a = self.m.r32(edi.wrapping_add(0x24)); fl_b = 0;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x535983; continue; }
                pc = 0x535955;
                continue;
            }
            0x535955 => {
                ecx = self.m.r32(edi.wrapping_add(0x28));
                fl_a = ecx; fl_b = ebp;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x535983; continue; }
                pc = 0x53595C;
                continue;
            }
            0x53595C => {
                eax = self.m.r32(edi.wrapping_add(0x20));
                fl_a = edx; fl_b = eax;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x535983; continue; }
                pc = 0x535963;
                continue;
            }
            0x535963 => {
                fl_a = eax; fl_b = ebp;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x535969; continue; }
                pc = 0x535967;
                continue;
            }
            0x535967 => {
                ebp = eax;
                pc = 0x535969;
                continue;
            }
            0x535969 => {
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = ecx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x535971; continue; }
                pc = 0x53596F;
                continue;
            }
            0x53596F => {
                edx = ecx;
                pc = 0x535971;
                continue;
            }
            0x535971 => {
                ecx = self.m.r32(esp.wrapping_add(0x24));
                eax = self.m.r32(edi);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(eax.wrapping_add(8));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x535983);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x535983); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x535200, 0x535983);
                pc = 0x535983;
                continue;
            }
            0x535983 => {
                eax = esi;
                ebp = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x5359C6; continue; }
                pc = 0x53598B;
                continue;
            }
            0x53598B => {
                ecx = 1;
                fl_a = self.m.r32(edi.wrapping_add(0x1C)); fl_b = ecx;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5359C6; continue; }
                pc = 0x535995;
                continue;
            }
            0x535995 => {
                fl_a = self.m.r32(edi.wrapping_add(0x24)); fl_b = ecx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5359C6; continue; }
                pc = 0x53599A;
                continue;
            }
            0x53599A => {
                edx = self.m.r32(edi.wrapping_add(0x28));
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x5359C6; continue; }
                pc = 0x5359A1;
                continue;
            }
            0x5359A1 => {
                ecx = self.m.r32(edi.wrapping_add(0x20));
                fl_a = eax; fl_b = ecx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5359C6; continue; }
                pc = 0x5359A8;
                continue;
            }
            0x5359A8 => {
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x5359AE; continue; }
                pc = 0x5359AC;
                continue;
            }
            0x5359AC => {
                ebp = ecx;
                pc = 0x5359AE;
                continue;
            }
            0x5359AE => {
                fl_a = eax; fl_b = edx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5359B4; continue; }
                pc = 0x5359B2;
                continue;
            }
            0x5359B2 => {
                eax = edx;
                pc = 0x5359B4;
                continue;
            }
            0x5359B4 => {
                ecx = self.m.r32(esp.wrapping_add(0x24));
                edx = self.m.r32(edi);
                edx = self.m.r32(edx.wrapping_add(8));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5359C6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5359C6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x535200, 0x5359C6);
                pc = 0x5359C6;
                continue;
            }
            0x5359C6 => {
                edx = self.m.r32(esp.wrapping_add(0x18));
                eax = esi;
                ebp = 0;
                fl_a = 0; fl_b = 0;
                let addo = 0xFFFFFFFE;
                edx = edx.wrapping_add(0xFFFFFFFE);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x535A0E; continue; }
                pc = 0x5359D5;
                continue;
            }
            0x5359D5 => {
                fl_a = edx; fl_b = self.m.r32(edi.wrapping_add(0x1C));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x535A0E; continue; }
                pc = 0x5359DA;
                continue;
            }
            0x5359DA => {
                fl_a = edx; fl_b = self.m.r32(edi.wrapping_add(0x24));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x535A0E; continue; }
                pc = 0x5359DF;
                continue;
            }
            0x5359DF => {
                esi = self.m.r32(edi.wrapping_add(0x28));
                fl_a = esi & esi; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x535A0A; continue; }
                pc = 0x5359E6;
                continue;
            }
            0x5359E6 => {
                ecx = self.m.r32(edi.wrapping_add(0x20));
                fl_a = eax; fl_b = ecx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x535A0A; continue; }
                pc = 0x5359ED;
                continue;
            }
            0x5359ED => {
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x5359F3; continue; }
                pc = 0x5359F1;
                continue;
            }
            0x5359F1 => {
                ebp = ecx;
                pc = 0x5359F3;
                continue;
            }
            0x5359F3 => {
                fl_a = eax; fl_b = esi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5359F9; continue; }
                pc = 0x5359F7;
                continue;
            }
            0x5359F7 => {
                eax = esi;
                pc = 0x5359F9;
                continue;
            }
            0x5359F9 => {
                ecx = self.m.r32(esp.wrapping_add(0x24));
                esi = self.m.r32(edi);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esi.wrapping_add(8));
                ecx = edi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x535A0A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x535A0A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x535200, 0x535A0A);
                pc = 0x535A0A;
                continue;
            }
            0x535A0A => {
                esi = self.m.r32(esp.wrapping_add(0x1C));
                pc = 0x535A0E;
                continue;
            }
            0x535A0E => {
                edx = self.m.r32(esp.wrapping_add(0x14));
                ebp = 1;
                fl_a = edx; fl_b = ebp;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x535A5C; continue; }
                pc = 0x535A1B;
                continue;
            }
            0x535A1B => {
                eax = self.m.r32(esp.wrapping_add(0x28));
                fl_a = eax; fl_b = self.m.r32(edi.wrapping_add(0x1C));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x535A5C; continue; }
                pc = 0x535A24;
                continue;
            }
            0x535A24 => {
                ecx = eax;
                fl_a = ecx; fl_b = self.m.r32(edi.wrapping_add(0x24));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x535A5C; continue; }
                pc = 0x535A2B;
                continue;
            }
            0x535A2B => {
                ecx = self.m.r32(edi.wrapping_add(0x28));
                fl_a = ecx; fl_b = ebp;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x535A5C; continue; }
                pc = 0x535A32;
                continue;
            }
            0x535A32 => {
                eax = self.m.r32(edi.wrapping_add(0x20));
                fl_a = edx; fl_b = eax;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x535A5C; continue; }
                pc = 0x535A39;
                continue;
            }
            0x535A39 => {
                fl_a = eax; fl_b = ebp;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x535A3F; continue; }
                pc = 0x535A3D;
                continue;
            }
            0x535A3D => {
                ebp = eax;
                pc = 0x535A3F;
                continue;
            }
            0x535A3F => {
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = ecx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x535A47; continue; }
                pc = 0x535A45;
                continue;
            }
            0x535A45 => {
                edx = ecx;
                pc = 0x535A47;
                continue;
            }
            0x535A47 => {
                ecx = self.m.r32(esp.wrapping_add(0x24));
                eax = self.m.r32(edi);
                eax = self.m.r32(eax.wrapping_add(8));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x30));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x535A5C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x535A5C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x535200, 0x535A5C);
                pc = 0x535A5C;
                continue;
            }
            0x535A5C => {
                edx = self.m.r32(esp.wrapping_add(0x14));
                ecx = self.m.r32(esp.wrapping_add(0x18));
                let addo = 2;
                edx = edx.wrapping_add(2);
                fl_a = edx; fl_b = addo;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebx.wrapping_add(0x440), (ecx));
                self.m.w32(ebx.wrapping_add(0x444), (edx));
                eax = self.m.r32(edi);
                edx = self.m.r32(eax.wrapping_add(0x14));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x535A82);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x535A82); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x535200, 0x535A82);
                eax = self.m.r32(edi);
                edx = self.m.r32(eax.wrapping_add(0x14));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x535A90);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x535A90); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x535200, 0x535A90);
                eax = self.m.r32(edi);
                ebp = self.m.r32(esp.wrapping_add(0x28));
                edx = self.m.r32(eax.wrapping_add(0x14));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x535AA2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x535AA2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x535200, 0x535AA2);
                eax = self.m.r32(edi);
                edx = self.m.r32(eax.wrapping_add(0x14));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x535AAF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x535AAF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x535200, 0x535AAF);
                eax = self.m.r32(ebx.wrapping_add(0x30));
                ecx = self.m.r32(ebx.wrapping_add(0x444));
                edx = self.m.r32(ebx.wrapping_add(0x440));
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(eax.wrapping_add(0x10)); fl_b = esi;
                self.m.w32(eax.wrapping_add(0x1C), (esi));
                self.m.w32(eax.wrapping_add(0x20), (esi));
                self.m.w32(eax.wrapping_add(0x24), (edx));
                self.m.w32(eax.wrapping_add(0x28), (ecx));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x535AD4; continue; }
                pc = 0x535AD1;
                continue;
            }
            0x535AD1 => {
                self.m.w32(eax.wrapping_add(0x10), (esi));
                pc = 0x535AD4;
                continue;
            }
            0x535AD4 => {
                fl_a = self.m.r32(eax.wrapping_add(0x14)); fl_b = esi;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x535ADC; continue; }
                pc = 0x535AD9;
                continue;
            }
            0x535AD9 => {
                self.m.w32(eax.wrapping_add(0x14), (esi));
                pc = 0x535ADC;
                continue;
            }
            0x535ADC => {
                fl_a = self.m.r32(eax.wrapping_add(0x10)); fl_b = edx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x535AE4; continue; }
                pc = 0x535AE1;
                continue;
            }
            0x535AE1 => {
                self.m.w32(eax.wrapping_add(0x10), (edx));
                pc = 0x535AE4;
                continue;
            }
            0x535AE4 => {
                fl_a = self.m.r32(eax.wrapping_add(0x14)); fl_b = ecx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x535AEC; continue; }
                pc = 0x535AE9;
                continue;
            }
            0x535AE9 => {
                self.m.w32(eax.wrapping_add(0x14), (ecx));
                pc = 0x535AEC;
                continue;
            }
            0x535AEC => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ebx.wrapping_add(0x434), (1));
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x408;
                esp = esp.wrapping_add(0x408);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x535b10 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_535b10(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x535B10, 0);
        let mut pc = 0x535B10u32;
        loop {
            match pc {
            0x535B10 => {
                fl_a = esp; fl_b = 0x10;
                esp = esp.wrapping_sub(0x10);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(edi.wrapping_add(0x488));
                edx = (((self.m.r16(esi.wrapping_add(0x76B2)) as u32) as u16 as i16 as i32) as u32);
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x535CE1; continue; }
                pc = 0x535B2D;
                continue;
            }
            0x535B2D => {
                ebx = self.m.r32(edi.wrapping_add(0x438));
                ecx = esi.wrapping_add(0x7692);
                pc = 0x535B40;
                continue;
            }
            0x535B40 => {
                ebp = (((self.m.r16(ecx) as u32) as u16 as i16 as i32) as u32);
                fl_a = ebp; fl_b = ebx;
                if fl_a == fl_b { pc = 0x535B58; continue; }
                pc = 0x535B47;
                continue;
            }
            0x535B47 => {
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = 2;
                ecx = ecx.wrapping_add(2);
                fl_a = ecx; fl_b = addo;
                fl_a = eax; fl_b = edx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x535B40; continue; }
                pc = 0x535B51;
                continue;
            }
            0x535B51 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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
            0x535B58 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x535CE1; continue; }
                pc = 0x535B60;
                continue;
            }
            0x535B60 => {
                edx = (((self.m.r16(esi.wrapping_add(0x777A)) as u32) as u16 as i16 as i32) as u32);
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x535CE1; continue; }
                pc = 0x535B6F;
                continue;
            }
            0x535B6F => {
                ebx = self.m.r32(edi.wrapping_add(0x43C));
                ecx = esi.wrapping_add(0x775A);
                pc = 0x535B80;
                continue;
            }
            0x535B80 => {
                ebp = (((self.m.r16(ecx) as u32) as u16 as i16 as i32) as u32);
                fl_a = ebp; fl_b = ebx;
                if fl_a == fl_b { pc = 0x535B98; continue; }
                pc = 0x535B87;
                continue;
            }
            0x535B87 => {
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = 2;
                ecx = ecx.wrapping_add(2);
                fl_a = ecx; fl_b = addo;
                fl_a = eax; fl_b = edx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x535B80; continue; }
                pc = 0x535B91;
                continue;
            }
            0x535B91 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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
            0x535B98 => {
                ebp = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = ebp;
                if fl_a != fl_b { pc = 0x535CE1; continue; }
                pc = 0x535BA2;
                continue;
            }
            0x535BA2 => {
                esi = self.m.r32(esi);
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0xC));
                { let v = 0x23; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x535BAF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x535BAF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x535B10, 0x535BAF);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x535CB4; continue; }
                pc = 0x535BB7;
                continue;
            }
            0x535BB7 => {
                eax = self.m.r32(edi.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x10));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(4));
                eax = esp.wrapping_add(0x14);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x10);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x18);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x535BD6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x535BD6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x535B10, 0x535BD6);
                eax = self.m.r32(edi.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x10));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x535BE6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x535BE6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x535B10, 0x535BE6);
                eax = self.m.r32(edi.wrapping_add(0x30));
                esi = self.m.r32(eax.wrapping_add(0x14));
                edx = self.m.r32(eax.wrapping_add(0x10));
                let addo = self.m.r32(esp.wrapping_add(0xC));
                esi = esi.wrapping_add(self.m.r32(esp.wrapping_add(0xC)));
                fl_a = esi; fl_b = addo;
                let addo = self.m.r32(esp.wrapping_add(0x10));
                edx = edx.wrapping_add(self.m.r32(esp.wrapping_add(0x10)));
                fl_a = edx; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x535BFC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5407d0(&mut r) { self.gen_bt.push(0x535BFC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x535B10, 0x535BFC);
                ebx = 1;
                fl_a = (((self.m.r8(esp.wrapping_add(0x14)) as u32) & (ebx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x535C14; continue; }
                pc = 0x535C07;
                continue;
            }
            0x535C07 => {
                ecx = self.m.r32(edi.wrapping_add(0x30));
                self.m.w32(ecx.wrapping_add(0x2C), (ebp));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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
            0x535C14 => {
                eax = self.m.r32(edi.wrapping_add(0x30));
                edx = esp.wrapping_add(0x18);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x535C22);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_540810(&mut r) { self.gen_bt.push(0x535C22); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x535B10, 0x535C22);
                esi = eax;
                fl_a = esi; fl_b = ebp;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x535C62; continue; }
                pc = 0x535C28;
                continue;
            }
            0x535C28 => {
                ecx = self.m.r32(edi.wrapping_add(0x420));
                fl_a = ecx; fl_b = self.m.r32(edi.wrapping_add(0x418));
                if fl_a == fl_b { pc = 0x535CE1; continue; }
                pc = 0x535C3A;
                continue;
            }
            0x535C3A => {
                eax = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x535C41);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_534b40(&mut r) { self.gen_bt.push(0x535C41); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x535B10, 0x535C41);
                edx = self.m.r32(edi.wrapping_add(0x418));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x20077; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x535C5B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_526270(&mut r) { self.gen_bt.push(0x535C5B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x535B10, 0x535C5B);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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
            0x535C62 => {
                eax = self.m.r32(edi.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x10));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(8));
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x535C74);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x535C74); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x535B10, 0x535C74);
                fl_a = esi; fl_b = ebp;
                if fl_a != fl_b { pc = 0x535C99; continue; }
                pc = 0x535C78;
                continue;
            }
            0x535C78 => {
                ecx = self.m.r32(edi.wrapping_add(0x418));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x20078; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x535C92);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_526270(&mut r) { self.gen_bt.push(0x535C92); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x535B10, 0x535C92);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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
            0x535C99 => {
                fl_a = self.m.r32(esp.wrapping_add(0x18)); fl_b = 3;
                if fl_a != fl_b { pc = 0x535CC1; continue; }
                pc = 0x535CA0;
                continue;
            }
            0x535CA0 => {
                edx = self.m.r32(0x7A0884);
                self.m.w32(edx.wrapping_add(0x68), (ebx));
                eax = self.m.r32(edi.wrapping_add(0x488));
                fl_a = self.m.r32(eax.wrapping_add(0x1C)); fl_b = ebp;
                if fl_a == fl_b { pc = 0x535CE1; continue; }
                pc = 0x535CB4;
                continue;
            }
            0x535CB4 => {
                self.m.w32(edi.wrapping_add(0x434), (ebp));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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
            0x535CC1 => {
                ecx = self.m.r32(edi.wrapping_add(0x418));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x20077; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x535CDB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_526270(&mut r) { self.gen_bt.push(0x535CDB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x535B10, 0x535CDB);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x535CE1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_535cf0(&mut r) { self.gen_bt.push(0x535CE1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x535B10, 0x535CE1);
                pc = 0x535CE1;
                continue;
            }
            0x535CE1 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

    /// WA 0x535cf0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_535cf0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x535CF0, 0);
        let mut pc = 0x535CF0u32;
        loop {
            match pc {
            0x535CF0 => {
                fl_a = esp; fl_b = 0x10;
                esp = esp.wrapping_sub(0x10);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x18));
                eax = self.m.r32(ebx.wrapping_add(0x488));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(eax.wrapping_add(4));
                eax = self.m.r32(eax.wrapping_add(0x7328));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(ebx.wrapping_add(0x34));
                ecx = self.m.r32(edi.wrapping_add(0x18));
                ebp = self.m.r32(edi.wrapping_add(0x14));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp;
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x535D22);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f66e0(&mut r) { self.gen_bt.push(0x535D22); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x535CF0, 0x535D22);
                eax = self.m.r32(ebx.wrapping_add(0x488));
                edx = self.m.r32(eax.wrapping_add(0x7318));
                eax = self.m.r32(eax.wrapping_add(0x18));
                { let v = 0x6C1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x1C), (edx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x535D40);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x535D40); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x535CF0, 0x535D40);
                edx = self.m.r32(esi);
                edx = self.m.r32(edx.wrapping_add(0x28));
                ecx = esp.wrapping_add(0x10);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x1C);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x535D56);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x535D56); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x535CF0, 0x535D56);
                eax = self.m.r32(ebx.wrapping_add(0x488));
                eax = self.m.r32(eax.wrapping_add(0x18));
                { let v = 0x6C1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x535D6A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x535D6A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x535CF0, 0x535D6A);
                edx = esp.wrapping_add(0x10);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x1C);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp;
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x24));
                eax = eax.wrapping_sub(self.m.r32(esp.wrapping_add(0x24)));
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi);
                eax = self.m.r32(eax.wrapping_add(0x1C));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x535D8F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x535D8F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x535CF0, 0x535D8F);
                esi = self.m.r32(esp.wrapping_add(0x10));
                ecx = self.m.r32(esp.wrapping_add(0x14));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 3;
                esi = esi.wrapping_add(3);
                fl_a = esi; fl_b = addo;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp;
                edx = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x535DA6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f67f0(&mut r) { self.gen_bt.push(0x535DA6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x535CF0, 0x535DA6);
                edx = self.m.r32(esp.wrapping_add(0x14));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp;
                edx = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x535DB9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f67f0(&mut r) { self.gen_bt.push(0x535DB9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x535CF0, 0x535DB9);
                ecx = self.m.r32(ebx.wrapping_add(0x38));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x14));
                edx = self.m.r32(edx.wrapping_add(0x18));
                self.m.w32(esp.wrapping_add(0x24), (edx));
                self.m.w32(ecx.wrapping_add(0x18), (0));
                self.m.w32(ecx.wrapping_add(0x24), (eax));
                self.m.w32(ecx.wrapping_add(0x28), (edx));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                self.m.w32(ecx.wrapping_add(0x10), (eax));
                eax = self.m.r32(esp.wrapping_add(0x24));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                self.m.w32(ecx.wrapping_add(0x14), (eax));
                eax = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(ecx.wrapping_add(0x1C), (0));
                self.m.w32(ecx.wrapping_add(0x20), (0));
                self.m.w32(ecx.wrapping_add(0x2C), (eax));
                self.m.w32(ecx.wrapping_add(0x3B0), (eax));
                eax = self.m.r32(ebx.wrapping_add(0x488));
                eax = self.m.r32(eax.wrapping_add(0x18));
                { let v = 0x6C2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 3;
                esi = esi.wrapping_add(3);
                fl_a = esi; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x2C), (esi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x535E1D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x535E1D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x535CF0, 0x535E1D);
                ecx = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ebx.wrapping_add(0x38));
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x30), (eax));
                let addo = 0xFFFFFFE0;
                eax = eax.wrapping_add(0xFFFFFFE0);
                fl_a = eax; fl_b = addo;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x535E3F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5408f0(&mut r) { self.gen_bt.push(0x535E3F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x535CF0, 0x535E3F);
                ecx = self.m.r32(ebx.wrapping_add(0x488));
                eax = self.m.r32(ecx.wrapping_add(0x18));
                { let v = 0x6C3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x535E53);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x535E53); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x535CF0, 0x535E53);
                edx = self.m.r32(esp.wrapping_add(0x24));
                esi = self.m.r32(ebx.wrapping_add(0x38));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                eax = self.m.r32(esp.wrapping_add(0x28));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x20;
                eax = eax.wrapping_add(0x20);
                fl_a = eax; fl_b = addo;
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x535E72);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5408f0(&mut r) { self.gen_bt.push(0x535E72); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x535CF0, 0x535E72);
                esi = self.m.r32(ebx.wrapping_add(0x38));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x535E7A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_540780(&mut r) { self.gen_bt.push(0x535E7A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x535CF0, 0x535E7A);
                eax = self.m.r32(esp.wrapping_add(0x10));
                ecx = self.m.r32(esp.wrapping_add(0x24));
                esi = self.m.r32(esp.wrapping_add(0x14));
                edx = ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(3);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x2C), (edx));
                eax = ebp.wrapping_sub(1);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = 1;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x535E9F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f67f0(&mut r) { self.gen_bt.push(0x535E9F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x535CF0, 0x535E9F);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp;
                edx = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x535EAC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f67f0(&mut r) { self.gen_bt.push(0x535EAC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x535CF0, 0x535EAC);
                eax = self.m.r32(esp.wrapping_add(0x24));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp;
                edx = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x535EBC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f67f0(&mut r) { self.gen_bt.push(0x535EBC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x535CF0, 0x535EBC);
                eax = self.m.r32(esp.wrapping_add(0x24));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(1);
                edx = 1;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x535ED3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f67f0(&mut r) { self.gen_bt.push(0x535ED3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x535CF0, 0x535ED3);
                eax = self.m.r32(esp.wrapping_add(0x24));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = 1;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x535EE5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f68a0(&mut r) { self.gen_bt.push(0x535EE5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x535CF0, 0x535EE5);
                eax = self.m.r32(esp.wrapping_add(0x24));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                edx = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x535EF7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f68a0(&mut r) { self.gen_bt.push(0x535EF7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x535CF0, 0x535EF7);
                eax = self.m.r32(esp.wrapping_add(0x24));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp.wrapping_sub(2);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                edx = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x535F0B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f68a0(&mut r) { self.gen_bt.push(0x535F0B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x535CF0, 0x535F0B);
                eax = self.m.r32(esp.wrapping_add(0x24));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ebp.wrapping_sub(1);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = 1;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x535F1F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f68a0(&mut r) { self.gen_bt.push(0x535F1F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x535CF0, 0x535F1F);
                edx = self.m.r32(edi);
                eax = self.m.r32(edx.wrapping_add(0x14));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x535F2E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x535F2E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x535CF0, 0x535F2E);
                eax = self.m.r32(esp.wrapping_add(0x24));
                edx = self.m.r32(edi);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(0x14));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x535F43);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x535F43); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x535CF0, 0x535F43);
                edx = self.m.r32(edi);
                eax = self.m.r32(edx.wrapping_add(0x14));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x535F51);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x535F51); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x535CF0, 0x535F51);
                eax = self.m.r32(esp.wrapping_add(0x24));
                edx = self.m.r32(edi);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(0x14));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x535F65);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x535F65); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x535CF0, 0x535F65);
                eax = self.m.r32(ebx.wrapping_add(0x38));
                ecx = self.m.r32(esp.wrapping_add(0x24));
                self.m.w32(ebx.wrapping_add(0x448), (ebp));
                let addo = 2;
                ecx = ecx.wrapping_add(2);
                fl_a = ecx; fl_b = addo;
                self.m.w32(ebx.wrapping_add(0x44C), (ecx));
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(eax.wrapping_add(0x10)); fl_b = edx;
                self.m.w32(eax.wrapping_add(0x1C), (edx));
                self.m.w32(eax.wrapping_add(0x20), (edx));
                self.m.w32(eax.wrapping_add(0x24), (ebp));
                self.m.w32(eax.wrapping_add(0x28), (ecx));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x535F91; continue; }
                pc = 0x535F8E;
                continue;
            }
            0x535F8E => {
                self.m.w32(eax.wrapping_add(0x10), (edx));
                pc = 0x535F91;
                continue;
            }
            0x535F91 => {
                fl_a = self.m.r32(eax.wrapping_add(0x14)); fl_b = edx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x535F99; continue; }
                pc = 0x535F96;
                continue;
            }
            0x535F96 => {
                self.m.w32(eax.wrapping_add(0x14), (edx));
                pc = 0x535F99;
                continue;
            }
            0x535F99 => {
                fl_a = self.m.r32(eax.wrapping_add(0x10)); fl_b = ebp;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x535FA1; continue; }
                pc = 0x535F9E;
                continue;
            }
            0x535F9E => {
                self.m.w32(eax.wrapping_add(0x10), (ebp));
                pc = 0x535FA1;
                continue;
            }
            0x535FA1 => {
                fl_a = self.m.r32(eax.wrapping_add(0x14)); fl_b = ecx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x535FA9; continue; }
                pc = 0x535FA6;
                continue;
            }
            0x535FA6 => {
                self.m.w32(eax.wrapping_add(0x14), (ecx));
                pc = 0x535FA9;
                continue;
            }
            0x535FA9 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ebx.wrapping_add(0x434), (2));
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

    /// WA 0x535fc0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_535fc0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x535FC0, 0);
        let mut pc = 0x535FC0u32;
        loop {
            match pc {
            0x535FC0 => {
                fl_a = esp; fl_b = 0x10;
                esp = esp.wrapping_sub(0x10);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(edi.wrapping_add(0x488));
                edx = (((self.m.r16(esi.wrapping_add(0x76B2)) as u32) as u16 as i16 as i32) as u32);
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x5361BD; continue; }
                pc = 0x535FDD;
                continue;
            }
            0x535FDD => {
                ebx = self.m.r32(edi.wrapping_add(0x438));
                ecx = esi.wrapping_add(0x7692);
                pc = 0x535FF0;
                continue;
            }
            0x535FF0 => {
                ebp = (((self.m.r16(ecx) as u32) as u16 as i16 as i32) as u32);
                fl_a = ebp; fl_b = ebx;
                if fl_a == fl_b { pc = 0x536008; continue; }
                pc = 0x535FF7;
                continue;
            }
            0x535FF7 => {
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = 2;
                ecx = ecx.wrapping_add(2);
                fl_a = ecx; fl_b = addo;
                fl_a = eax; fl_b = edx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x535FF0; continue; }
                pc = 0x536001;
                continue;
            }
            0x536001 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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
            0x536008 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5361BD; continue; }
                pc = 0x536010;
                continue;
            }
            0x536010 => {
                edx = (((self.m.r16(esi.wrapping_add(0x777A)) as u32) as u16 as i16 as i32) as u32);
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x5361BD; continue; }
                pc = 0x53601F;
                continue;
            }
            0x53601F => {
                ebx = self.m.r32(edi.wrapping_add(0x43C));
                ecx = esi.wrapping_add(0x775A);
                pc = 0x536030;
                continue;
            }
            0x536030 => {
                ebp = (((self.m.r16(ecx) as u32) as u16 as i16 as i32) as u32);
                fl_a = ebp; fl_b = ebx;
                if fl_a == fl_b { pc = 0x536048; continue; }
                pc = 0x536037;
                continue;
            }
            0x536037 => {
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = 2;
                ecx = ecx.wrapping_add(2);
                fl_a = ecx; fl_b = addo;
                fl_a = eax; fl_b = edx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x536030; continue; }
                pc = 0x536041;
                continue;
            }
            0x536041 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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
            0x536048 => {
                ebp = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = ebp;
                if fl_a != fl_b { pc = 0x5361BD; continue; }
                pc = 0x536052;
                continue;
            }
            0x536052 => {
                esi = self.m.r32(esi);
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0xC));
                { let v = 0x23; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53605F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x53605F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x535FC0, 0x53605F);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x536074; continue; }
                pc = 0x536063;
                continue;
            }
            0x536063 => {
                self.m.w32(edi.wrapping_add(0x434), (1));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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
            0x536074 => {
                eax = self.m.r32(edi.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x10));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(4));
                eax = esp.wrapping_add(0x18);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x14);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x1C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x536093);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x536093); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x535FC0, 0x536093);
                eax = self.m.r32(edi.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x10));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(8));
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5360A5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5360A5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x535FC0, 0x5360A5);
                ecx = self.m.r32(edi.wrapping_add(0x488));
                ecx = self.m.r32(ecx.wrapping_add(0x10));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5360B5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5360B5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x535FC0, 0x5360B5);
                eax = self.m.r32(edi.wrapping_add(0x38));
                esi = self.m.r32(eax.wrapping_add(0x14));
                edx = self.m.r32(eax.wrapping_add(0x10));
                let addo = self.m.r32(esp.wrapping_add(0x10));
                esi = esi.wrapping_add(self.m.r32(esp.wrapping_add(0x10)));
                fl_a = esi; fl_b = addo;
                let addo = self.m.r32(esp.wrapping_add(0x14));
                edx = edx.wrapping_add(self.m.r32(esp.wrapping_add(0x14)));
                fl_a = edx; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5360CB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5407d0(&mut r) { self.gen_bt.push(0x5360CB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x535FC0, 0x5360CB);
                ebx = 1;
                fl_a = (((self.m.r8(esp.wrapping_add(0x18)) as u32) & (ebx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5361BD; continue; }
                pc = 0x5360DA;
                continue;
            }
            0x5360DA => {
                edx = self.m.r32(edi.wrapping_add(0x38));
                ecx = esp.wrapping_add(0xC);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5360E8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_540810(&mut r) { self.gen_bt.push(0x5360E8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x535FC0, 0x5360E8);
                fl_a = eax & eax; fl_b = 0;
                edx = edi;
                if fl_a != 0 { pc = 0x53610D; continue; }
                pc = 0x5360EE;
                continue;
            }
            0x5360EE => {
                eax = self.m.r32(edi.wrapping_add(0x418));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x20078; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x536106);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_526270(&mut r) { self.gen_bt.push(0x536106); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x535FC0, 0x536106);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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
            0x53610D => {
                ecx = self.m.r32(edi.wrapping_add(0x418));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x20077; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x536125);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_526270(&mut r) { self.gen_bt.push(0x536125); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x535FC0, 0x536125);
                fl_a = self.m.r32(esp.wrapping_add(0xC)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x536138; continue; }
                pc = 0x53612B;
                continue;
            }
            0x53612B => {
                self.m.w32(edi.wrapping_add(0x434), (ebx));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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
            0x536138 => {
                eax = self.m.r32(edi.wrapping_add(0x30));
                edx = esp.wrapping_add(0xC);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x536146);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_540810(&mut r) { self.gen_bt.push(0x536146); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x535FC0, 0x536146);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5361BD; continue; }
                pc = 0x53614A;
                continue;
            }
            0x53614A => {
                eax = self.m.r32(esp.wrapping_add(0xC));
                fl_a = eax; fl_b = ebp;
                eax = eax.wrapping_sub(ebp);
                if fl_a == fl_b { pc = 0x5361B1; continue; }
                pc = 0x536152;
                continue;
            }
            0x536152 => {
                fl_a = eax; fl_b = ebx;
                eax = eax.wrapping_sub(ebx);
                if fl_a == fl_b { pc = 0x536192; continue; }
                pc = 0x536156;
                continue;
            }
            0x536156 => {
                fl_a = eax; fl_b = ebx;
                eax = eax.wrapping_sub(ebx);
                if fl_a != fl_b { pc = 0x5361BD; continue; }
                pc = 0x53615A;
                continue;
            }
            0x53615A => {
                ecx = self.m.r32(edi.wrapping_add(0x488));
                self.m.w32(edi.wrapping_add(0x474), (ebx));
                fl_a = self.m.r32(ecx.wrapping_add(0x1C)); fl_b = ebp;
                eax = edi;
                if fl_a != fl_b { pc = 0x536180; continue; }
                pc = 0x53616D;
                continue;
            }
            0x53616D => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x536173);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_536550(&mut r) { self.gen_bt.push(0x536173); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x535FC0, 0x536173);
                self.m.w32(edi.wrapping_add(0x434), (ebp));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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
            0x536180 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x536185);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_536270(&mut r) { self.gen_bt.push(0x536185); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x535FC0, 0x536185);
                self.m.w32(edi.wrapping_add(0x434), (ebp));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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
            0x536192 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53619A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_536550(&mut r) { self.gen_bt.push(0x53619A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x535FC0, 0x53619A);
                self.m.w32(edi.wrapping_add(0x474), (2));
                self.m.w32(edi.wrapping_add(0x434), (ebp));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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
            0x5361B1 => {
                self.m.w32(edi.wrapping_add(0x478), (ebx));
                self.m.w32(edi.wrapping_add(0x434), (ebp));
                pc = 0x5361BD;
                continue;
            }
            0x5361BD => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

    /// WA 0x5361d0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5361d0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5361D0, 0);
        let mut pc = 0x5361D0u32;
        loop {
            match pc {
            0x5361D0 => {
                fl_a = esp; fl_b = 0x39C;
                esp = esp.wrapping_sub(0x39C);
                fl_a = self.m.r32(esi.wrapping_add(0x474)); fl_b = 0;
                if fl_a != fl_b { pc = 0x53625E; continue; }
                pc = 0x5361DF;
                continue;
            }
            0x5361DF => {
                ecx = self.m.r32(esi.wrapping_add(8));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0xC));
                edx = esp.wrapping_add(4);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x394; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x7D3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5361F8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5361F8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5361D0, 0x5361F8);
                fl_a = self.m.r32(esp.wrapping_add(8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x53625E; continue; }
                pc = 0x5361FF;
                continue;
            }
            0x5361FF => {
                eax = self.m.r32(esi.wrapping_add(0x488));
                self.m.w32(esi.wrapping_add(0x474), (3));
                fl_a = self.m.r32(eax.wrapping_add(0x1C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x536223; continue; }
                pc = 0x536215;
                continue;
            }
            0x536215 => {
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53621C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5363a0(&mut r) { self.gen_bt.push(0x53621C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5361D0, 0x53621C);
                let addo = 0x39C;
                esp = esp.wrapping_add(0x39C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x536223 => {
                self.m.w32(esi.wrapping_add(0x484), (4));
                self.m.w32(esi.wrapping_add(0x47C), (0));
                self.m.w32(esi.wrapping_add(0x480), (0));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 0x4D;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x53625E; continue; }
                pc = 0x53624D;
                continue;
            }
            0x53624D => {
                ecx = self.m.r32(esi.wrapping_add(8));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(8));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x75; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53625E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x53625E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5361D0, 0x53625E);
                pc = 0x53625E;
                continue;
            }
            0x53625E => {
                let addo = 0x39C;
                esp = esp.wrapping_add(0x39C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x536270 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_536270(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x536270, 0);
        let mut pc = 0x536270u32;
        loop {
            match pc {
            0x536270 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                eax = self.m.r32(esi.wrapping_add(0x488));
                eax = self.m.r32(eax.wrapping_add(0x1C));
                ecx = self.m.r32(eax.wrapping_add(8));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx; fl_b = edi;
                self.m.w32(esp.wrapping_add(0x10), (eax));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5362A5; continue; }
                pc = 0x53628D;
                continue;
            }
            0x53628D => {
                eax = esi.wrapping_add(0x1F8);
                edx = 0x3E8;
                pc = 0x536298;
                continue;
            }
            0x536298 => {
                self.m.w32(eax.wrapping_sub(0x34), (edx));
                self.m.w32(eax, (edx));
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                fl_a = ecx; fl_b = 1;
                ecx = ecx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x536298; continue; }
                pc = 0x5362A5;
                continue;
            }
            0x5362A5 => {
                eax = self.m.r32(esi.wrapping_add(0x3C));
                self.m.w32(esi.wrapping_add(0x484), (3));
                self.m.w32(eax.wrapping_add(0x18), (edi));
                self.m.w32(eax.wrapping_add(0x14), (edi));
                self.m.w32(eax.wrapping_add(0x10), (edi));
                self.m.w32(eax.wrapping_add(0xC), (edi));
                self.m.w32(eax.wrapping_add(8), (edi));
                ecx = self.m.r32(esi.wrapping_add(0x488));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                eax = self.m.r32(esi.wrapping_add(0x3C));
                ebx = (((self.m.r8(edx.wrapping_add(0xD9DC)) as u32) as u8 as i8 as i32) as u32);
                ebp = 1;
                ecx = ebp.wrapping_add(0xB);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5362E1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f9330(&mut r) { self.gen_bt.push(0x5362E1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x536270, 0x5362E1);
                fl_a = eax; fl_b = edi;
                if fl_a == fl_b { pc = 0x5362F1; continue; }
                pc = 0x5362E5;
                continue;
            }
            0x5362E5 => {
                self.m.w32(eax, (0xD));
                self.m.w32(eax.wrapping_add(4), (ebx));
                self.m.w32(eax.wrapping_add(8), (ebp));
                pc = 0x5362F1;
                continue;
            }
            0x5362F1 => {
                eax = self.m.r32(esi.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x1C));
                edx = self.m.r32(ecx);
                eax = self.m.r32(esi.wrapping_add(0x3C));
                edx = self.m.r32(edx.wrapping_add(8));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x536305);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x536305); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x536270, 0x536305);
                esi = self.m.r32(esp.wrapping_add(0x10));
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x536310);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53e380(&mut r) { self.gen_bt.push(0x536310); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x536270, 0x536310);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(esi.wrapping_add(0x1C), (0x64));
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

    /// WA 0x536320 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_536320(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x536320, 0);
        let mut pc = 0x536320u32;
        loop {
            match pc {
            0x536320 => {
                eax = self.m.r32(edi.wrapping_add(0x488));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(eax.wrapping_add(0x1C));
                eax = self.m.r32(edi.wrapping_add(0x260));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x53633D; continue; }
                pc = 0x536334;
                continue;
            }
            0x536334 => {
                let addo = 0xFFFFFFFF;
                eax = eax.wrapping_add(0xFFFFFFFF);
                fl_a = eax; fl_b = addo;
                self.m.w32(edi.wrapping_add(0x260), (eax));
                pc = 0x53633D;
                continue;
            }
            0x53633D => {
                edx = self.m.r32(esi);
                eax = self.m.r32(edx.wrapping_add(0x14));
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x536346);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x536346); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x536320, 0x536346);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x536353; continue; }
                pc = 0x53634A;
                continue;
            }
            0x53634A => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53634F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53e720(&mut r) { self.gen_bt.push(0x53634F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x536320, 0x53634F);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x53635C; continue; }
                pc = 0x536353;
                continue;
            }
            0x536353 => {
                fl_a = self.m.r32(edi.wrapping_add(0x260)); fl_b = 0;
                if fl_a != fl_b { pc = 0x53639D; continue; }
                pc = 0x53635C;
                continue;
            }
            0x53635C => {
                ecx = self.m.r32(edi.wrapping_add(0x488));
                self.m.w32(edi.wrapping_add(0x484), (4));
                self.m.w32(edi.wrapping_add(0x47C), (0));
                self.m.w32(edi.wrapping_add(0x480), (0));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 0x4D;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x53639D; continue; }
                pc = 0x53638C;
                continue;
            }
            0x53638C => {
                ecx = self.m.r32(edi.wrapping_add(8));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(8));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x75; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53639D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x53639D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x536320, 0x53639D);
                pc = 0x53639D;
                continue;
            }
            0x53639D => {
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

    /// WA 0x5363a0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5363a0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5363A0, 0);
        let mut pc = 0x5363A0u32;
        loop {
            match pc {
            0x5363A0 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                eax = self.m.r32(esi.wrapping_add(0x488));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(eax.wrapping_add(0x1C));
                ecx = self.m.r32(edi.wrapping_add(8));
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx; fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5363CF; continue; }
                pc = 0x5363B7;
                continue;
            }
            0x5363B7 => {
                eax = esi.wrapping_add(0x1F8);
                edx = 0x3E8;
                pc = 0x5363C2;
                continue;
            }
            0x5363C2 => {
                self.m.w32(eax.wrapping_sub(0x34), (edx));
                self.m.w32(eax, (edx));
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                fl_a = ecx; fl_b = 1;
                ecx = ecx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x5363C2; continue; }
                pc = 0x5363CF;
                continue;
            }
            0x5363CF => {
                eax = self.m.r32(esi.wrapping_add(0x3C));
                self.m.w32(esi.wrapping_add(0x484), (2));
                self.m.w32(eax.wrapping_add(0x18), (ebx));
                self.m.w32(eax.wrapping_add(0x14), (ebx));
                self.m.w32(eax.wrapping_add(0x10), (ebx));
                self.m.w32(eax.wrapping_add(0xC), (ebx));
                self.m.w32(eax.wrapping_add(8), (ebx));
                eax = self.m.r32(esi.wrapping_add(0x3C));
                ecx = 4;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5363F8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f9330(&mut r) { self.gen_bt.push(0x5363F8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5363A0, 0x5363F8);
                fl_a = eax; fl_b = ebx;
                if fl_a == fl_b { pc = 0x536402; continue; }
                pc = 0x5363FC;
                continue;
            }
            0x5363FC => {
                self.m.w32(eax, (6));
                pc = 0x536402;
                continue;
            }
            0x536402 => {
                ecx = self.m.r32(esi.wrapping_add(0x488));
                ecx = self.m.r32(ecx.wrapping_add(0x1C));
                edx = self.m.r32(ecx);
                eax = self.m.r32(esi.wrapping_add(0x3C));
                edx = self.m.r32(edx.wrapping_add(8));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x536416);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x536416); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5363A0, 0x536416);
                eax = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53641D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53e380(&mut r) { self.gen_bt.push(0x53641D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5363A0, 0x53641D);
                self.m.w32(edi.wrapping_add(0x1C), (0x64));
                eax = self.m.r32(esi.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                edi = (((self.m.r8(ecx.wrapping_add(0xD9DC)) as u32) as u8 as i8 as i32) as u32);
                eax = self.m.r32(esi.wrapping_add(0x50));
                ecx = 8;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x536441);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f9330(&mut r) { self.gen_bt.push(0x536441); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5363A0, 0x536441);
                fl_a = eax; fl_b = ebx;
                if fl_a == fl_b { pc = 0x53644E; continue; }
                pc = 0x536445;
                continue;
            }
            0x536445 => {
                self.m.w32(eax, (6));
                self.m.w32(eax.wrapping_add(4), (edi));
                pc = 0x53644E;
                continue;
            }
            0x53644E => {
                esi = self.m.r32(esi.wrapping_add(0x488));
                edx = self.m.r32(esi.wrapping_add(0x24));
                eax = (((self.m.r8(edx.wrapping_add(0xD9DC)) as u32) as u8 as i8 as i32) as u32);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w8(eax.wrapping_add(esi.wrapping_mul(1)).wrapping_add(0x7DE3), (1) as u8);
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

    /// WA 0x536470 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_536470(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x536470, 0);
        let mut pc = 0x536470u32;
        loop {
            match pc {
            0x536470 => {
                eax = self.m.r32(edi.wrapping_add(0x488));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(eax.wrapping_add(0x1C));
                eax = self.m.r32(edi.wrapping_add(0x260));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x53648D; continue; }
                pc = 0x536484;
                continue;
            }
            0x536484 => {
                let addo = 0xFFFFFFFF;
                eax = eax.wrapping_add(0xFFFFFFFF);
                fl_a = eax; fl_b = addo;
                self.m.w32(edi.wrapping_add(0x260), (eax));
                pc = 0x53648D;
                continue;
            }
            0x53648D => {
                edx = self.m.r32(esi);
                eax = self.m.r32(edx.wrapping_add(0x14));
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x536496);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x536496); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x536470, 0x536496);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5364A3; continue; }
                pc = 0x53649A;
                continue;
            }
            0x53649A => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53649F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53e720(&mut r) { self.gen_bt.push(0x53649F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x536470, 0x53649F);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5364B0; continue; }
                pc = 0x5364A3;
                continue;
            }
            0x5364A3 => {
                fl_a = self.m.r32(edi.wrapping_add(0x260)); fl_b = 0;
                if fl_a != fl_b { pc = 0x536543; continue; }
                pc = 0x5364B0;
                continue;
            }
            0x5364B0 => {
                fl_a = self.m.r32(edi.wrapping_add(0x260)); fl_b = 0;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == fl_b { pc = 0x536501; continue; }
                pc = 0x5364BA;
                continue;
            }
            0x5364BA => {
                ecx = self.m.r32(edi.wrapping_add(0x488));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                ebp = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((self.m.r8(edx) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a <= fl_b { pc = 0x536501; continue; }
                pc = 0x5364CA;
                continue;
            }
            0x5364CA => {
                pc = 0x5364D0;
                continue;
            }
            0x5364D0 => {
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x18));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5364DA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5364DA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x536470, 0x5364DA);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5364EE; continue; }
                pc = 0x5364DE;
                continue;
            }
            0x5364DE => {
                eax = self.m.r32(edi.wrapping_add(0x488));
                fl_a = (((self.m.r8(eax.wrapping_add(ebp.wrapping_mul(1)).wrapping_add(0x7DE3)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x536542; continue; }
                pc = 0x5364EE;
                continue;
            }
            0x5364EE => {
                ecx = self.m.r32(edi.wrapping_add(0x488));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                eax = (self.m.r8(edx) as u32);
                let addo = 1;
                ebp = ebp.wrapping_add(1);
                fl_a = ebp; fl_b = addo;
                fl_a = ebp; fl_b = eax;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5364D0; continue; }
                pc = 0x536501;
                continue;
            }
            0x536501 => {
                ecx = self.m.r32(edi.wrapping_add(0x488));
                self.m.w32(edi.wrapping_add(0x484), (4));
                self.m.w32(edi.wrapping_add(0x47C), (0));
                self.m.w32(edi.wrapping_add(0x480), (0));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 0x4D;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x536542; continue; }
                pc = 0x536531;
                continue;
            }
            0x536531 => {
                ecx = self.m.r32(edi.wrapping_add(8));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(8));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x75; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x536542);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x536542); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x536470, 0x536542);
                pc = 0x536542;
                continue;
            }
            0x536542 => {
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x536543;
                continue;
            }
            0x536543 => {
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

    /// WA 0x536550 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_536550(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x536550, 0);
        let mut pc = 0x536550u32;
        loop {
            match pc {
            0x536550 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esp.wrapping_add(4)); fl_b = ecx;
                self.m.w32(eax.wrapping_add(0x484), (4));
                self.m.w32(eax.wrapping_add(0x47C), (ecx));
                self.m.w32(eax.wrapping_add(0x480), (ecx));
                if fl_a == fl_b { pc = 0x536578; continue; }
                pc = 0x53656E;
                continue;
            }
            0x53656E => {
                self.m.w32(eax.wrapping_add(0xEC), (0xFFFFFFFF));
                pc = 0x536578;
                continue;
            }
            0x536578 => {
                edx = self.m.r32(eax.wrapping_add(0x488));
                edx = self.m.r32(edx.wrapping_add(0x24));
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 0x4D;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x53659B; continue; }
                pc = 0x53658A;
                continue;
            }
            0x53658A => {
                eax = self.m.r32(eax.wrapping_add(8));
                edx = self.m.r32(eax);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x75; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                eax = self.m.r32(edx.wrapping_add(8));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53659B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x53659B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x536550, 0x53659B);
                pc = 0x53659B;
                continue;
            }
            0x53659B => {
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5365a0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5365a0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5365A0, 0);
        let mut pc = 0x5365A0u32;
        loop {
            match pc {
            0x5365A0 => {
                ecx = self.m.r32(esi.wrapping_add(8));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0xC));
                fl_a = esp; fl_b = 0x394;
                esp = esp.wrapping_sub(0x394);
                edx = esp;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x394; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x7D3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5365BE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5365BE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5365A0, 0x5365BE);
                eax = self.m.r32(esi.wrapping_add(0x47C));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5365E6; continue; }
                pc = 0x5365C8;
                continue;
            }
            0x5365C8 => {
                let addo = 0xFFFFFFFF;
                eax = eax.wrapping_add(0xFFFFFFFF);
                fl_a = eax; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x47C), (eax));
                if (fl_a as i32) > 0 { pc = 0x536618; continue; }
                pc = 0x5365D5;
                continue;
            }
            0x5365D5 => {
                self.m.w32(esi.wrapping_add(0x47C), (0));
                let addo = 0x394;
                esp = esp.wrapping_add(0x394);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5365E6 => {
                eax = self.m.r32(esi.wrapping_add(0x480));
                ecx = eax;
                ecx = ecx & 0xFFFF0000;
                fl_a = ecx; fl_b = 0;
                fl_a = ecx; fl_b = 0x10000;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x53660E; continue; }
                pc = 0x5365FC;
                continue;
            }
            0x5365FC => {
                let addo = 0x51E;
                eax = eax.wrapping_add(0x51E);
                fl_a = eax; fl_b = addo;
                self.m.w32(esi.wrapping_add(0x480), (eax));
                let addo = 0x394;
                esp = esp.wrapping_add(0x394);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x53660E => {
                self.m.w32(esi.wrapping_add(0x484), (5));
                pc = 0x536618;
                continue;
            }
            0x536618 => {
                let addo = 0x394;
                esp = esp.wrapping_add(0x394);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x536620 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_536620(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x536620, 0);
        let mut pc = 0x536620u32;
        loop {
            match pc {
            0x536620 => {
                eax = self.m.r32(esi.wrapping_add(0x488));
                fl_a = esp; fl_b = 0x414;
                esp = esp.wrapping_sub(0x414);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(eax.wrapping_add(0x7260)); fl_b = ebx;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x536747; continue; }
                pc = 0x53663D;
                continue;
            }
            0x53663D => {
                fl_a = self.m.r32(esi.wrapping_add(0xE0)); fl_b = ebx;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x536661; continue; }
                pc = 0x536645;
                continue;
            }
            0x536645 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53664A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_56dea0(&mut r) { self.gen_bt.push(0x53664A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x536620, 0x53664A);
                self.m.w32(esi.wrapping_add(0xD8), (eax));
                self.m.w32(esi.wrapping_add(0xDC), (edx));
                self.m.w32(esi.wrapping_add(0xE4), (ebx));
                pc = 0x53672B;
                continue;
            }
            0x536661 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x536666);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_56dea0(&mut r) { self.gen_bt.push(0x536666); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x536620, 0x536666);
                ebp = eax;
                ecx = ebp;
                fl_a = ecx; fl_b = self.m.r32(esi.wrapping_add(0xD8));
                ecx = ecx.wrapping_sub(self.m.r32(esi.wrapping_add(0xD8)));
                eax = edx;
                self.m.w32(esp.wrapping_add(0x14), (eax));
                { let c = (fl_a < fl_b) as u32; let a = eax; let b = self.m.r32(esi.wrapping_add(0xDC)); fl_a = a; fl_b = b; fl_c = c; }
                eax = fl_a.wrapping_sub(fl_b).wrapping_sub(fl_c);
                edi = 0x20;
                fl_a = edi; fl_b = self.m.r32(esi.wrapping_add(0xE4));
                edi = edi.wrapping_sub(self.m.r32(esi.wrapping_add(0xE4)));
                fl_a = eax; fl_b = ebx;
                if fl_a < fl_b { pc = 0x536731; continue; }
                pc = 0x53668F;
                continue;
            }
            0x53668F => {
                if fl_a > fl_b { pc = 0x536699; continue; }
                pc = 0x536691;
                continue;
            }
            0x536691 => {
                fl_a = ecx; fl_b = edi;
                if fl_a < fl_b { pc = 0x536731; continue; }
                pc = 0x536699;
                continue;
            }
            0x536699 => {
                fl_a = eax; fl_b = ebx;
                self.m.w32(esi.wrapping_add(0xE4), (ebx));
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5366B0; continue; }
                pc = 0x5366A3;
                continue;
            }
            0x5366A3 => {
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5366A9; continue; }
                pc = 0x5366A5;
                continue;
            }
            0x5366A5 => {
                fl_a = ecx; fl_b = ebx;
                if fl_a >= fl_b { pc = 0x5366B0; continue; }
                pc = 0x5366A9;
                continue;
            }
            0x5366A9 => {
                eax = 0xFF;
                pc = 0x5366E7;
                continue;
            }
            0x5366B0 => {
                edx = ecx;
                fl_a = edx; fl_b = edi;
                edx = edx.wrapping_sub(edi);
                edi = eax;
                { let c = (fl_a < fl_b) as u32; let a = edi; let b = ebx; fl_a = a; fl_b = b; fl_c = c; }
                edi = fl_a.wrapping_sub(fl_b).wrapping_sub(fl_c);
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edi; fl_b = ebx;
                if fl_a > fl_b { pc = 0x5366D5; continue; }
                pc = 0x5366BE;
                continue;
            }
            0x5366BE => {
                if fl_a < fl_b { pc = 0x5366C8; continue; }
                pc = 0x5366C0;
                continue;
            }
            0x5366C0 => {
                fl_a = edx; fl_b = 0xFE;
                if fl_a >= fl_b { pc = 0x5366D5; continue; }
                pc = 0x5366C8;
                continue;
            }
            0x5366C8 => {
                eax = edx;
                edx = edx & 0x1F;
                fl_a = edx; fl_b = 0;
                self.m.w32(esi.wrapping_add(0xE4), (edx));
                pc = 0x5366E7;
                continue;
            }
            0x5366D5 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x40; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5366DF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db650(&mut r) { self.gen_bt.push(0x5366DF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x536620, 0x5366DF);
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                let addo = 0xFE;
                eax = eax.wrapping_add(0xFE);
                fl_a = eax; fl_b = addo;
                pc = 0x5366E7;
                continue;
            }
            0x5366E7 => {
                ecx = self.m.r32(esi.wrapping_add(0xE8));
                fl_c = ((ecx as u64) >> (32 - 8)) as u32 & 1;
                ecx = ecx.wrapping_shl(8 & 31);
                fl_a = ecx; fl_b = 0;
                edx = eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x2020202);
                eax = esp.wrapping_add(0x18);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x428));
                { let v = 0xC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 8;
                self.m.w32(esp.wrapping_add(0x20), (edx));
                self.m.w32(esp.wrapping_add(0x24), (0x1E));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53671B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541130(&mut r) { self.gen_bt.push(0x53671B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x536620, 0x53671B);
                ecx = self.m.r32(esp.wrapping_add(0x14));
                self.m.w32(esi.wrapping_add(0xD8), (ebp));
                self.m.w32(esi.wrapping_add(0xDC), (ecx));
                pc = 0x53672B;
                continue;
            }
            0x53672B => {
                self.m.w32(esi.wrapping_add(0xE8), (ebx));
                pc = 0x536731;
                continue;
            }
            0x536731 => {
                self.m.w32(esi.wrapping_add(0xE0), (1));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x414;
                esp = esp.wrapping_add(0x414);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x536747 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(esi.wrapping_add(0xE0), (ebx));
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x414;
                esp = esp.wrapping_add(0x414);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x536760 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_536760(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x536760, 0);
        let mut pc = 0x536760u32;
        loop {
            match pc {
            0x536760 => {
                fl_a = esi & esi; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                if fl_a == 0 { pc = 0x53678F; continue; }
                pc = 0x536767;
                continue;
            }
            0x536767 => {
                eax = self.m.r32(edi.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = (((self.m.r8(ecx.wrapping_add(0xD9DD)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x53678F; continue; }
                pc = 0x536779;
                continue;
            }
            0x536779 => {
                fl_a = self.m.r32(eax.wrapping_add(0x7258)); fl_b = 0;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x53680B; continue; }
                pc = 0x536786;
                continue;
            }
            0x536786 => {
                fl_a = self.m.r32(eax.wrapping_add(0x726C)); fl_b = 0;
                if fl_a != fl_b { pc = 0x53680B; continue; }
                pc = 0x53678F;
                continue;
            }
            0x53678F => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x536798);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52e180(&mut r) { self.gen_bt.push(0x536798); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x536760, 0x536798);
                fl_a = (((self.m.r8(edi.wrapping_add(0x490)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x53680B; continue; }
                pc = 0x5367A1;
                continue;
            }
            0x5367A1 => {
                fl_a = self.m.r32(edi.wrapping_add(0x49C)); fl_b = 0x11;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x53680B; continue; }
                pc = 0x5367AA;
                continue;
            }
            0x5367AA => {
                eax = self.m.r32(edi.wrapping_add(0x488));
                fl_a = self.m.r32(eax.wrapping_add(0x7258)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5367EB; continue; }
                pc = 0x5367B9;
                continue;
            }
            0x5367B9 => {
                edx = self.m.r32(edi.wrapping_add(8));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5367C2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_55ca20(&mut r) { self.gen_bt.push(0x5367C2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x536760, 0x5367C2);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5367E4; continue; }
                pc = 0x5367C6;
                continue;
            }
            0x5367C6 => {
                ecx = self.m.r32(edi.wrapping_add(0x488));
                eax = eax.wrapping_mul(0xBB8);
                ecx = self.m.r32(ecx.wrapping_add(0x24));
                edx = (edx & !0xFF) | (((self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_sub(0x768)) as u32)) & 0xFF);
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = (((self.m.r8(ecx.wrapping_add(0xD9DD)) as u32)) & 0xFF);
                if fl_a == fl_b { pc = 0x536807; continue; }
                pc = 0x5367E4;
                continue;
            }
            0x5367E4 => {
                eax = 1;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5367EB => {
                fl_a = self.m.r32(eax.wrapping_add(0x726C)); fl_b = esi;
                if fl_a != fl_b { pc = 0x536807; continue; }
                pc = 0x5367F3;
                continue;
            }
            0x5367F3 => {
                fl_a = (((self.m.r8(eax.wrapping_add(esi.wrapping_mul(1)).wrapping_add(0x7DBC)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x5367E4; continue; }
                pc = 0x5367FD;
                continue;
            }
            0x5367FD => {
                fl_a = (((self.m.r8(eax.wrapping_add(esi.wrapping_mul(1)).wrapping_add(0x7DC9)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x5367E4; continue; }
                pc = 0x536807;
                continue;
            }
            0x536807 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x53680B => {
                eax = (eax & !0xFF) | ((0) & 0xFF);
                fl_a = 0; fl_b = 0;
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

    /// WA 0x536810 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_536810(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x536810, 0);
        let mut pc = 0x536810u32;
        loop {
            match pc {
            0x536810 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                fl_a = esp; fl_b = 0xB40;
                esp = esp.wrapping_sub(0xB40);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ebp.wrapping_add(8));
                fl_a = self.m.r32(esi.wrapping_add(0x484)); fl_b = 1;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a != fl_b { pc = 0x536ACB; continue; }
                pc = 0x53682C;
                continue;
            }
            0x53682C => {
                eax = self.m.r32(esi.wrapping_add(0x488));
                edi = self.m.r32(eax.wrapping_add(0x77C0));
                ebx = self.m.r32(eax.wrapping_add(0x77C4));
                eax = self.m.r32(eax.wrapping_add(0x20));
                edx = self.m.r32(eax);
                ecx = eax;
                eax = self.m.r32(edx.wrapping_add(0x54));
                self.m.w32(ebp.wrapping_sub(0x18), (edi));
                self.m.w32(ebp.wrapping_sub(0x2C), (ebx));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x536850);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x536850); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x536810, 0x536850);
                ecx = self.m.r32(eax.wrapping_add(8));
                edx = self.m.r32(eax.wrapping_add(0x10));
                eax = self.m.r32(esi.wrapping_add(0x488));
                self.m.w32(ebp.wrapping_sub(0x20), (ecx));
                ecx = self.m.r32(eax.wrapping_add(0x20));
                self.m.w32(ebp.wrapping_sub(0x40), (edx));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x50));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53686C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x53686C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x536810, 0x53686C);
                ecx = self.m.r32(eax.wrapping_add(8));
                edx = self.m.r32(eax.wrapping_add(0x10));
                eax = self.m.r32(esi.wrapping_add(0x488));
                self.m.w32(ebp.wrapping_sub(0x28), (ecx));
                ecx = self.m.r32(eax.wrapping_add(0x777C));
                fl_a = 0; fl_b = ecx;
                ecx = 0u32.wrapping_sub(ecx);
                ecx = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                self.m.w32(ebp.wrapping_sub(0x44), (edx));
                edx = 8;
                ecx = ecx & edx;
                fl_a = ecx; fl_b = 0;
                self.m.w32(ebp.wrapping_sub(0x30), (ecx));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                ecx = (ecx & !0xFF) | (((self.m.r8(ecx.wrapping_add(0xD94B)) as u32)) & 0xFF);
                fl_a = (((ecx & 0xFF) & (ecx & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w32(ebp.wrapping_sub(0x34), (0));
                self.m.w32(ebp.wrapping_sub(0x3C), (edi));
                self.m.w32(ebp.wrapping_sub(0x10), (ebx));
                if fl_a == 0 { pc = 0x5368BE; continue; }
                pc = 0x5368AC;
                continue;
            }
            0x5368AC => {
                self.m.w32(ebp.wrapping_sub(0x34), (edx));
                self.m.w32(ebp.wrapping_sub(0x30), (edx));
                let addo = 0xFFFFFFF8;
                edi = edi.wrapping_add(0xFFFFFFF8);
                fl_a = edi; fl_b = addo;
                edx = ebx.wrapping_sub(8);
                self.m.w32(ebp.wrapping_sub(0x3C), (edi));
                self.m.w32(ebp.wrapping_sub(0x10), (edx));
                pc = 0x5368BE;
                continue;
            }
            0x5368BE => {
                edi = self.m.r32(eax.wrapping_add(0x5E0));
                fl_a = edi & edi; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x536ACB; continue; }
                pc = 0x5368CC;
                continue;
            }
            0x5368CC => {
                fl_a = (((ecx & 0xFF) & (ecx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5368E0; continue; }
                pc = 0x5368D0;
                continue;
            }
            0x5368D0 => {
                ebx = edi.wrapping_sub(1);
                fl_c = (ebx >> (3 - 1)) & 1;
                ebx = (ebx >> (3 & 31));
                fl_a = ebx; fl_b = 0;
                ebx = ebx.wrapping_mul(8).wrapping_add(8);
                self.m.w32(ebp.wrapping_sub(0x2C), (ebx));
                pc = 0x5368E0;
                continue;
            }
            0x5368E0 => {
                eax = edi;
                eax = eax.wrapping_mul(0x64);
                let addo = 0x63;
                eax = eax.wrapping_add(0x63);
                fl_a = eax; fl_b = addo;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ebx as i32 as i64; if d == 0 { return Err(Gap::Insn(0x5368E9)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                edx = 0x64;
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                fl_a = edx; fl_b = 0x64;
                self.m.w32(ebp.wrapping_sub(0x48), (edx));
                if fl_a > fl_b { pc = 0x53691D; continue; }
                pc = 0x5368FA;
                continue;
            }
            0x5368FA => {
                ecx = 0x64;
                fl_a = ecx; fl_b = edx;
                ecx = ecx.wrapping_sub(edx);
                ecx = ecx.wrapping_mul(ebx);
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
                fl_a = eax; fl_b = edi;
                if fl_a == fl_b { pc = 0x5369C0; continue; }
                pc = 0x53691D;
                continue;
            }
            0x53691D => {
                eax = self.m.r32(esi.wrapping_add(0x488));
                eax = self.m.r32(eax.wrapping_add(0x5E0));
                self.m.w32(ebp.wrapping_sub(0x1C), (eax));
                eax = eax.wrapping_mul(0x64);
                let addo = 0xFFFFFFFF;
                eax = eax.wrapping_add(0xFFFFFFFF);
                fl_a = eax; fl_b = addo;
                self.m.w32(ebp.wrapping_sub(0x38), (eax));
                pc = 0x536935;
                continue;
            }
            0x536935 => {
                ecx = 1;
                fl_a = (((ecx & 0xFF) & (ebx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x536946; continue; }
                pc = 0x53693E;
                continue;
            }
            0x53693E => {
                pc = 0x536940;
                continue;
            }
            0x536940 => {
                let addo = ecx;
                ecx = ecx.wrapping_add(ecx);
                fl_a = ecx; fl_b = addo;
                fl_a = ebx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x536940; continue; }
                pc = 0x536946;
                continue;
            }
            0x536946 => {
                fl_a = ebx; fl_b = ecx;
                esi = 1;
                eax = ebx;
                self.m.w32(ebp.wrapping_sub(0xC), (ecx));
                edx = esi;
                self.m.w32(ebp.wrapping_sub(8), (ebx));
                if fl_a == fl_b { pc = 0x536976; continue; }
                pc = 0x536959;
                continue;
            }
            0x536959 => {
                pc = 0x536960;
                continue;
            }
            0x536960 => {
                fl_c = ((self.m.r32(ebp.wrapping_sub(0xC)) as u64) >> (32 - 1)) as u32 & 1;
                { let v = (self.m.r32(ebp.wrapping_sub(0xC)).wrapping_shl(1 & 31)); self.m.w32(ebp.wrapping_sub(0xC), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0xC)); fl_b = 0;
                fl_c = ((self.m.r32(ebp.wrapping_sub(8)) as u64) >> (32 - 1)) as u32 & 1;
                { let v = (self.m.r32(ebp.wrapping_sub(8)).wrapping_shl(1 & 31)); self.m.w32(ebp.wrapping_sub(8), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(8)); fl_b = 0;
                let addo = edx;
                edx = edx.wrapping_add(edx);
                fl_a = edx; fl_b = addo;
                fl_a = self.m.r32(ebp.wrapping_sub(0xC)) & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x536972; continue; }
                pc = 0x53696D;
                continue;
            }
            0x53696D => {
                let addo = self.m.r32(ebp.wrapping_sub(8));
                eax = eax.wrapping_add(self.m.r32(ebp.wrapping_sub(8)));
                fl_a = eax; fl_b = addo;
                let addo = edx;
                esi = esi.wrapping_add(edx);
                fl_a = esi; fl_b = addo;
                pc = 0x536972;
                continue;
            }
            0x536972 => {
                fl_a = eax; fl_b = ecx;
                if fl_a != fl_b { pc = 0x536960; continue; }
                pc = 0x536976;
                continue;
            }
            0x536976 => {
                eax = self.m.r32(ebp.wrapping_sub(0x38));
                edx = 0;
                fl_a = 0; fl_b = 0;
                { let n = ((edx as u64) << 32) | eax as u64; let d = ecx as u64; if d == 0 { return Err(Gap::Insn(0x53697B)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                ecx = eax;
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                ecx = ecx.wrapping_mul(esi);
                ecx = ecx & 0x1FFFFFFF;
                fl_a = ecx; fl_b = 0;
                eax = 0x64;
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                ecx = 0x64;
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                ecx = ecx.wrapping_mul(ebx);
                self.m.w32(ebp.wrapping_sub(0x48), (eax));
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
                fl_a = eax; fl_b = self.m.r32(ebp.wrapping_sub(0x1C));
                if fl_a == fl_b { pc = 0x5369BD; continue; }
                pc = 0x5369B5;
                continue;
            }
            0x5369B5 => {
                let addo = 8;
                ebx = ebx.wrapping_add(8);
                fl_a = ebx; fl_b = addo;
                pc = 0x536935;
                continue;
            }
            0x5369BD => {
                self.m.w32(ebp.wrapping_sub(0x2C), (ebx));
                pc = 0x5369C0;
                continue;
            }
            0x5369C0 => {
                fl_a = self.m.r32(ebp.wrapping_sub(0x10)); fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5369C8; continue; }
                pc = 0x5369C5;
                continue;
            }
            0x5369C5 => {
                self.m.w32(ebp.wrapping_sub(0x10), (ebx));
                pc = 0x5369C8;
                continue;
            }
            0x5369C8 => {
                ecx = 6;
                esi = 0x665534;
                edi = ebp.wrapping_sub(0x84);
                { let n = ecx.wrapping_mul(4); if edi != esi && edi.wrapping_sub(esi) < n { while ecx != 0 { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); ecx -= 1; } } else { self.m.copy(edi, esi, n); esi = esi.wrapping_add(n); edi = edi.wrapping_add(n); ecx = 0; } }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ebp.wrapping_sub(0x84);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r16(esi); self.m.w16(edi, v); esi = esi.wrapping_add(2); edi = edi.wrapping_add(2); }
                let tgt = self.m.r32(0x61A38C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5369EB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5369EB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x536810, 0x5369EB);
                esi = 0;
                fl_a = 0; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(0x84);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x665550; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x8B1EB8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x536A04);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d125a(&mut r) { self.gen_bt.push(0x536A04); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x536810, 0x536A04);
                edi = self.m.r32(0x61A2C8);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                { let v = 0x4000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp.wrapping_sub(0x23C);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x8B1EB8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x536A20);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x536A20); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x536810, 0x536A20);
                fl_a = eax; fl_b = 0xFFFFFFFF;
                if fl_a == fl_b { pc = 0x536A5A; continue; }
                pc = 0x536A25;
                continue;
            }
            0x536A25 => {
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ebp.wrapping_sub(0x84);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x665550; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x8B1EB8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x536A3F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d125a(&mut r) { self.gen_bt.push(0x536A3F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x536810, 0x536A3F);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                { let v = 0x4000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(0x23C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x8B1EB8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x536A55);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x536A55); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x536810, 0x536A55);
                fl_a = eax; fl_b = 0xFFFFFFFF;
                if fl_a != fl_b { pc = 0x536A25; continue; }
                pc = 0x536A5A;
                continue;
            }
            0x536A5A => {
                { let v = 0x64DA70; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x8B1EB8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x536A69);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d3271(&mut r) { self.gen_bt.push(0x536A69); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x536810, 0x536A69);
                ebx = eax;
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                fl_a = ebx & ebx; fl_b = 0;
                self.m.w32(ebp.wrapping_sub(0x1C), (ebx));
                if fl_a == 0 { pc = 0x536ACB; continue; }
                pc = 0x536A75;
                continue;
            }
            0x536A75 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x536A7A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a8c80(&mut r) { self.gen_bt.push(0x536A7A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x536810, 0x536A7A);
                esi = eax;
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(ebp.wrapping_sub(0x24), (esi));
                if fl_a != 0 { pc = 0x536A87; continue; }
                pc = 0x536A83;
                continue;
            }
            0x536A83 => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x536AB1;
                continue;
            }
            0x536A87 => {
                ecx = self.m.r32(esi.wrapping_add(0x19C));
                eax = self.m.r32(esi.wrapping_add(0x1A0));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 2;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x536A9E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ab100(&mut r) { self.gen_bt.push(0x536A9E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x536810, 0x536A9E);
                edi = eax;
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x536AB1; continue; }
                pc = 0x536AA4;
                continue;
            }
            0x536AA4 => {
                { let v = 0x48; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x536AAE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x536AAE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x536810, 0x536AAE);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x536AB1;
                continue;
            }
            0x536AB1 => {
                fl_a = edi & edi; fl_b = 0;
                self.m.w32(ebp.wrapping_sub(0x14), (edi));
                if fl_a != 0 { pc = 0x536AD6; continue; }
                pc = 0x536AB8;
                continue;
            }
            0x536AB8 => {
                edx = ebp.wrapping_sub(0x24);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x536AC2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a90c0(&mut r) { self.gen_bt.push(0x536AC2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x536810, 0x536AC2);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x536AC8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d399b(&mut r) { self.gen_bt.push(0x536AC8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x536810, 0x536AC8);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x536ACB;
                continue;
            }
            0x536ACB => {
                eax = 0;
                fl_a = 0; fl_b = 0;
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
            0x536AD6 => {
                eax = self.m.r32(ebp.wrapping_sub(0x18));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x536ADF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x536ADF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x536810, 0x536ADF);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(ebp.wrapping_sub(0x38), (eax));
                if fl_a == 0 { pc = 0x536AF2; continue; }
                pc = 0x536AE9;
                continue;
            }
            0x536AE9 => {
                self.m.w32(esi.wrapping_add(0x40), (0x5D687C));
                pc = 0x536AF4;
                continue;
            }
            0x536AF2 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x536AF4;
                continue;
            }
            0x536AF4 => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x536AFC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_6062cc(&mut r) { self.gen_bt.push(0x536AFC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x536810, 0x536AFC);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x536B33; continue; }
                pc = 0x536B03;
                continue;
            }
            0x536B03 => {
                ecx = ebp.wrapping_sub(0x14);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ebp.wrapping_sub(0x24);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x536B10);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a90c0(&mut r) { self.gen_bt.push(0x536B10); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x536810, 0x536B10);
                eax = self.m.r32(ebp.wrapping_sub(0x38));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x536B19);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x536B19); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x536810, 0x536B19);
                ecx = self.m.r32(ebp.wrapping_sub(0x1C));
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x536B25);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d399b(&mut r) { self.gen_bt.push(0x536B25); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x536810, 0x536B25);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                eax = 0;
                fl_a = 0; fl_b = 0;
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
            0x536B33 => {
                eax = self.m.r32(ebp.wrapping_sub(0x24));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x536B4E; continue; }
                pc = 0x536B3A;
                continue;
            }
            0x536B3A => {
                edx = self.m.r32(ebp.wrapping_sub(0x1C));
                self.m.w32(eax.wrapping_add(0x58), (edx));
                { let v = (self.m.r32(eax.wrapping_add(0x60)) | 2); self.m.w32(eax.wrapping_add(0x60), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x60)); fl_b = 0;
                self.m.w32(eax.wrapping_add(0xA8), (9));
                pc = 0x536B4E;
                continue;
            }
            0x536B4E => {
                ecx = self.m.r32(ebp.wrapping_sub(0x18));
                edi = self.m.r32(ebp.wrapping_sub(0x2C));
                esi = self.m.r32(ebp.wrapping_sub(0x14));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x536B68);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a8640(&mut r) { self.gen_bt.push(0x536B68); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x536810, 0x536B68);
                let addo = 0x1C;
                esp = esp.wrapping_add(0x1C);
                fl_a = esp; fl_b = addo;
                { let v = 0x8AC8C8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp.wrapping_sub(0x83C);
                eax = ebp.wrapping_sub(0x68);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x536B7E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a10e0(&mut r) { self.gen_bt.push(0x536B7E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x536810, 0x536B7E);
                { let v = 0x100; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ebp.wrapping_sub(0x1B4);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x536B91);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x536B91); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x536810, 0x536B91);
                eax = self.m.r32(ebp.wrapping_sub(0x30));
                edx = self.m.r32(ebp.wrapping_sub(0x20));
                ecx = eax;
                ecx = ecx.wrapping_mul(self.m.r32(ebp.wrapping_sub(0x40)));
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                edx = self.m.r32(ebp.wrapping_sub(0x28));
                self.m.w32(ebp.wrapping_sub(0x4C), (ecx));
                edi = ecx;
                ecx = eax;
                ecx = ecx.wrapping_mul(self.m.r32(ebp.wrapping_sub(0x44)));
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = eax; fl_b = self.m.r32(ebp.wrapping_sub(0x10));
                self.m.w32(ebp.wrapping_sub(0x50), (ecx));
                esi = ecx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x536C03; continue; }
                pc = 0x536BBC;
                continue;
            }
            0x536BBC => {
                eax = self.m.r32(ebp.wrapping_sub(0x10));
                fl_a = eax; fl_b = self.m.r32(ebp.wrapping_sub(0x30));
                eax = eax.wrapping_sub(self.m.r32(ebp.wrapping_sub(0x30)));
                self.m.w32(ebp.wrapping_sub(8), (eax));
                pc = 0x536BC5;
                continue;
            }
            0x536BC5 => {
                ecx = self.m.r32(ebp.wrapping_sub(0x34));
                fl_a = ecx; fl_b = self.m.r32(ebp.wrapping_sub(0x3C));
                ebx = (ebx & !0xFF) | ((1) & 0xFF);
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x536BF7; continue; }
                pc = 0x536BCF;
                continue;
            }
            0x536BCF => {
                pc = 0x536BD0;
                continue;
            }
            0x536BD0 => {
                eax = ecx;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 7;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_c = (((eax as i32) >> (3 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (3 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = (((self.m.r8(eax.wrapping_add(esi.wrapping_mul(1))) as u32) & (ebx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x536BED; continue; }
                pc = 0x536BE0;
                continue;
            }
            0x536BE0 => {
                eax = (eax & !0xFF) | (((self.m.r8(ecx.wrapping_add(edi.wrapping_mul(1))) as u32)) & 0xFF);
                edx = (eax & 0xFF);
                self.m.w8(ebp.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(0x1B4), ((eax & 0xFF)) as u8);
                pc = 0x536BED;
                continue;
            }
            0x536BED => {
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                ebx = (ebx & !0xFF) | (((((ebx & 0xFF) as u8).rotate_left((1) as u32 & 31) as u32)) & 0xFF);
                fl_a = ecx; fl_b = self.m.r32(ebp.wrapping_sub(0x3C));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x536BD0; continue; }
                pc = 0x536BF7;
                continue;
            }
            0x536BF7 => {
                let addo = self.m.r32(ebp.wrapping_sub(0x40));
                edi = edi.wrapping_add(self.m.r32(ebp.wrapping_sub(0x40)));
                fl_a = edi; fl_b = addo;
                let addo = self.m.r32(ebp.wrapping_sub(0x44));
                esi = esi.wrapping_add(self.m.r32(ebp.wrapping_sub(0x44)));
                fl_a = esi; fl_b = addo;
                fl_a = self.m.r32(ebp.wrapping_sub(8)); fl_b = 1;
                { let v = (self.m.r32(ebp.wrapping_sub(8)).wrapping_sub(1)); self.m.w32(ebp.wrapping_sub(8), v); }
                if fl_a != fl_b { pc = 0x536BC5; continue; }
                pc = 0x536C03;
                continue;
            }
            0x536C03 => {
                ecx = 1;
                pc = 0x536C10;
                continue;
            }
            0x536C10 => {
                edx = ecx.wrapping_add(1);
                fl_a = edx; fl_b = 0x100;
                eax = edx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x536C5B; continue; }
                pc = 0x536C1D;
                continue;
            }
            0x536C1D => {
                pc = 0x536C20;
                continue;
            }
            0x536C20 => {
                fl_a = (((self.m.r8(ebp.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x1B4)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x536C51; continue; }
                pc = 0x536C2A;
                continue;
            }
            0x536C2A => {
                esi = self.m.r32(ebp.wrapping_add(eax.wrapping_mul(4)).wrapping_sub(0x83C));
                fl_a = esi; fl_b = self.m.r32(ebp.wrapping_add(ecx.wrapping_mul(4)).wrapping_sub(0x83C));
                if fl_a != fl_b { pc = 0x536C51; continue; }
                pc = 0x536C3A;
                continue;
            }
            0x536C3A => {
                esi = self.m.r32(ebp.wrapping_add(eax.wrapping_mul(4)).wrapping_sub(0x838));
                fl_a = esi; fl_b = self.m.r32(ebp.wrapping_add(ecx.wrapping_mul(4)).wrapping_sub(0x838));
                if fl_a != fl_b { pc = 0x536C51; continue; }
                pc = 0x536C4A;
                continue;
            }
            0x536C4A => {
                self.m.w8(ebp.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x1B4), ((ecx & 0xFF)) as u8);
                pc = 0x536C51;
                continue;
            }
            0x536C51 => {
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0x100;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x536C20; continue; }
                pc = 0x536C5B;
                continue;
            }
            0x536C5B => {
                ecx = edx;
                fl_a = ecx; fl_b = 0x100;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x536C10; continue; }
                pc = 0x536C65;
                continue;
            }
            0x536C65 => {
                edx = 1;
                self.m.w8(ebp.wrapping_sub(0x43C), (0) as u8);
                self.m.w32(ebp.wrapping_sub(0xC), (edx));
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x536C80;
                continue;
            }
            0x536C80 => {
                esi = (self.m.r8(ebp.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x1B3)) as u32);
                ecx = eax.wrapping_add(1);
                fl_a = esi; fl_b = ecx;
                if fl_a != fl_b { pc = 0x536C99; continue; }
                pc = 0x536C8F;
                continue;
            }
            0x536C8F => {
                self.m.w8(ebp.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x43B), ((edx & 0xFF)) as u8);
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                pc = 0x536C99;
                continue;
            }
            0x536C99 => {
                eax = ecx;
                ecx = eax.wrapping_add(1);
                fl_a = ecx; fl_b = 0x100;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x536C80; continue; }
                pc = 0x536CA6;
                continue;
            }
            0x536CA6 => {
                self.m.w32(ebp.wrapping_sub(0xC), (edx));
                eax = 0;
                fl_a = 0; fl_b = 0;
                ecx = ebp.wrapping_sub(0xB3B);
                pc = 0x536CB1;
                continue;
            }
            0x536CB1 => {
                esi = (self.m.r8(ebp.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x1B4)) as u32);
                fl_a = esi; fl_b = eax;
                if fl_a != fl_b { pc = 0x536CE0; continue; }
                pc = 0x536CBD;
                continue;
            }
            0x536CBD => {
                ebx = (self.m.r8(ebp.wrapping_add(eax.wrapping_mul(4)).wrapping_sub(0x83C)) as u32);
                self.m.w8(ecx.wrapping_sub(1), ((ebx & 0xFF)) as u8);
                ebx = (self.m.r8(ebp.wrapping_add(eax.wrapping_mul(4)).wrapping_sub(0x83B)) as u32);
                self.m.w8(ecx, ((ebx & 0xFF)) as u8);
                ebx = (self.m.r8(ebp.wrapping_add(eax.wrapping_mul(4)).wrapping_sub(0x83A)) as u32);
                self.m.w8(ecx.wrapping_add(1), ((ebx & 0xFF)) as u8);
                let addo = 3;
                ecx = ecx.wrapping_add(3);
                fl_a = ecx; fl_b = addo;
                pc = 0x536CE0;
                continue;
            }
            0x536CE0 => {
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0x100;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x536CB1; continue; }
                pc = 0x536CEA;
                continue;
            }
            0x536CEA => {
                let addo = 0xFFFFFFFF;
                edx = edx.wrapping_add(0xFFFFFFFF);
                fl_a = edx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ebp.wrapping_sub(0x33B);
                { let v = 0xFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w8(ebp.wrapping_sub(0x33C), (0) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x536D06);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x536D06); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x536810, 0x536D06);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                eax = 1;
                pc = 0x536D10;
                continue;
            }
            0x536D10 => {
                ecx = (self.m.r8(ebp.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x1B4)) as u32);
                edx = (edx & !0xFF) | (((self.m.r8(ebp.wrapping_add(ecx.wrapping_mul(1)).wrapping_sub(0x43C)) as u32)) & 0xFF);
                self.m.w8(ebp.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x1B4), ((edx & 0xFF)) as u8);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0x100;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x536D10; continue; }
                pc = 0x536D30;
                continue;
            }
            0x536D30 => {
                eax = self.m.r32(ebp.wrapping_add(8));
                eax = self.m.r32(eax.wrapping_add(0x488));
                ecx = 0xA;
                esi = 0x6B2DAC;
                edi = ebp.wrapping_sub(0xB0);
                { let n = ecx.wrapping_mul(4); if edi != esi && edi.wrapping_sub(esi) < n { while ecx != 0 { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); ecx -= 1; } } else { self.m.copy(edi, esi, n); esi = esi.wrapping_add(n); edi = edi.wrapping_add(n); ecx = 0; } }
                ebx = self.m.r32(ebp.wrapping_sub(0x24));
                { let v = self.m.r16(esi); self.m.w16(edi, v); esi = esi.wrapping_add(2); edi = edi.wrapping_add(2); }
                ecx = self.m.r32(eax.wrapping_add(0x777C));
                self.m.w32(ebp.wrapping_sub(0xA8), (ecx));
                edx = self.m.r32(eax.wrapping_add(0x24));
                ecx = self.m.r32(ebp.wrapping_sub(0x48));
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((self.m.r8(edx.wrapping_add(0xD94B)) as u32)) & 0xFF); fl_b = (((eax & 0xFF)) & 0xFF);
                self.m.w32(ebp.wrapping_sub(0x94), (ecx));
                ecx = self.m.r32(ebp.wrapping_sub(0x14));
                eax = (eax & !0xFF) | (((fl_a == fl_b) as u32) & 0xFF);
                edx = ebp.wrapping_sub(0xB0);
                self.m.w32(ebp.wrapping_sub(0x64), (0x564C6177));
                self.m.w8(ebp.wrapping_sub(0x60), (0) as u8);
                self.m.w32(ebp.wrapping_sub(0x5C), (edx));
                self.m.w32(ebp.wrapping_sub(0x58), (0x2A));
                self.m.w32(ebp.wrapping_sub(0xA0), (eax));
                eax = ebp.wrapping_sub(0x64);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x536DA3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a88a0(&mut r) { self.gen_bt.push(0x536DA3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x536810, 0x536DA3);
                edi = self.m.r32(ebp.wrapping_sub(0x14));
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x536DC9; continue; }
                pc = 0x536DAD;
                continue;
            }
            0x536DAD => {
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x536DBE; continue; }
                pc = 0x536DB1;
                continue;
            }
            0x536DB1 => {
                fl_a = self.m.r32(edi.wrapping_add(0x40)); fl_b = 0;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x536DBE; continue; }
                pc = 0x536DB7;
                continue;
            }
            0x536DB7 => {
                edx = self.m.r32(edi.wrapping_add(0x3C));
                self.m.w8(edx.wrapping_add(0x10), (1) as u8);
                pc = 0x536DBE;
                continue;
            }
            0x536DBE => {
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x536DC9; continue; }
                pc = 0x536DC2;
                continue;
            }
            0x536DC2 => {
                { let v = (self.m.r32(ebx.wrapping_add(0x60)) | 0x18000); self.m.w32(ebx.wrapping_add(0x60), v); }
                fl_a = self.m.r32(ebx.wrapping_add(0x60)); fl_b = 0;
                pc = 0x536DC9;
                continue;
            }
            0x536DC9 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x536DD1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a89d0(&mut r) { self.gen_bt.push(0x536DD1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x536810, 0x536DD1);
                eax = self.m.r32(ebp.wrapping_sub(0xC));
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp.wrapping_sub(0xB3C);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x536DE6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a86f0(&mut r) { self.gen_bt.push(0x536DE6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x536810, 0x536DE6);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x536EBF; continue; }
                pc = 0x536DF1;
                continue;
            }
            0x536DF1 => {
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x536EBF; continue; }
                pc = 0x536DF9;
                continue;
            }
            0x536DF9 => {
                eax = self.m.r32(ebp.wrapping_sub(0xC));
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x536EAD; continue; }
                pc = 0x536E04;
                continue;
            }
            0x536E04 => {
                fl_a = eax; fl_b = 0x100;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x536EAD; continue; }
                pc = 0x536E0F;
                continue;
            }
            0x536E0F => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x2000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x536E1D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a8170(&mut r) { self.gen_bt.push(0x536E1D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x536810, 0x536E1D);
                eax = self.m.r32(ebx.wrapping_add(0x1A0));
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                { let v = 0x100; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == 0 { pc = 0x536E34; continue; }
                pc = 0x536E2F;
                continue;
            }
            0x536E2F => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x536E32);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x536E32); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x536810, 0x536E32);
                pc = 0x536E3C;
                continue;
            }
            0x536E34 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x536E39);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0f65(&mut r) { self.gen_bt.push(0x536E39); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x536810, 0x536E39);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x536E3C;
                continue;
            }
            0x536E3C => {
                esi = eax;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x536E71; continue; }
                pc = 0x536E42;
                continue;
            }
            0x536E42 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x60)) & 0x100000; fl_b = 0;
                if fl_a != 0 { pc = 0x536E71; continue; }
                pc = 0x536E4B;
                continue;
            }
            0x536E4B => {
                eax = self.m.r32(ebx.wrapping_add(0x44));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x536E5D; continue; }
                pc = 0x536E52;
                continue;
            }
            0x536E52 => {
                { let v = 0x678F90; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x536E5A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x536E5A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x536810, 0x536E5A);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                pc = 0x536E5D;
                continue;
            }
            0x536E5D => {
                eax = self.m.r32(ebx.wrapping_add(0x40));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x536E6C; continue; }
                pc = 0x536E64;
                continue;
            }
            0x536E64 => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x536E69);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x536E69); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x536810, 0x536E69);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                pc = 0x536E6C;
                continue;
            }
            0x536E6C => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x536E71);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d8b76(&mut r) { self.gen_bt.push(0x536E71); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x536810, 0x536E71);
                pc = 0x536E71;
                continue;
            }
            0x536E71 => {
                eax = self.m.r32(ebp.wrapping_sub(0xC));
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(edi.wrapping_add(0x28), (esi));
                self.m.w32(ebx.wrapping_add(0x130), (esi));
                if (fl_a as i32) <= 0 { pc = 0x536E98; continue; }
                pc = 0x536E81;
                continue;
            }
            0x536E81 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edi.wrapping_add(0x28));
                edx = ebp.wrapping_sub(0x33C);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x536E92);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x536E92); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x536810, 0x536E92);
                eax = self.m.r32(ebp.wrapping_sub(0xC));
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x536E98;
                continue;
            }
            0x536E98 => {
                fl_a = eax & eax; fl_b = 0;
                self.m.w16(edi.wrapping_add(0x16), ((eax & 0xFFFF)) as u16);
                if fl_a == 0 { pc = 0x536EBF; continue; }
                pc = 0x536EA0;
                continue;
            }
            0x536EA0 => {
                { let v = (self.m.r32(edi.wrapping_add(8)) | 0x10); self.m.w32(edi.wrapping_add(8), v); }
                fl_a = self.m.r32(edi.wrapping_add(8)); fl_b = 0;
                { let v = (self.m.r32(edi.wrapping_add(0x38)) | 0x2000); self.m.w32(edi.wrapping_add(0x38), v); }
                fl_a = self.m.r32(edi.wrapping_add(0x38)); fl_b = 0;
                pc = 0x536EBF;
                continue;
            }
            0x536EAD => {
                eax = self.m.r32(ebx.wrapping_add(0x48));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x536EBF; continue; }
                pc = 0x536EB4;
                continue;
            }
            0x536EB4 => {
                { let v = 0x678AD4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x536EBC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x536EBC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x536810, 0x536EBC);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                pc = 0x536EBF;
                continue;
            }
            0x536EBF => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x536EC7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a8ab0(&mut r) { self.gen_bt.push(0x536EC7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x536810, 0x536EC7);
                ecx = self.m.r32(ebp.wrapping_sub(0x18));
                edi = self.m.r32(ebp.wrapping_sub(0x38));
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x536ED9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x536ED9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x536810, 0x536ED9);
                esi = self.m.r32(ebp.wrapping_sub(0x30));
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = esi & esi; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x536EF7; continue; }
                pc = 0x536EE3;
                continue;
            }
            0x536EE3 => {
                self.m.w32(ebp.wrapping_sub(8), (esi));
                pc = 0x536EE6;
                continue;
            }
            0x536EE6 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x536EEE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a8f00(&mut r) { self.gen_bt.push(0x536EEE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x536810, 0x536EEE);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                fl_a = self.m.r32(ebp.wrapping_sub(8)); fl_b = 1;
                { let v = (self.m.r32(ebp.wrapping_sub(8)).wrapping_sub(1)); self.m.w32(ebp.wrapping_sub(8), v); }
                if fl_a != fl_b { pc = 0x536EE6; continue; }
                pc = 0x536EF7;
                continue;
            }
            0x536EF7 => {
                fl_a = esi; fl_b = self.m.r32(ebp.wrapping_sub(0x10));
                edx = self.m.r32(ebp.wrapping_sub(0x4C));
                eax = self.m.r32(ebp.wrapping_sub(0x50));
                self.m.w32(ebp.wrapping_sub(0x20), (edx));
                self.m.w32(ebp.wrapping_sub(0x28), (eax));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x536FFB; continue; }
                pc = 0x536F0C;
                continue;
            }
            0x536F0C => {
                eax = self.m.r32(ebp.wrapping_sub(0x18));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 7;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_c = (((eax as i32) >> (3 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (3 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                self.m.w32(ebp.wrapping_sub(8), (eax));
                eax = self.m.r32(ebp.wrapping_sub(0x10));
                fl_a = eax; fl_b = esi;
                eax = eax.wrapping_sub(esi);
                self.m.w32(ebp.wrapping_sub(0xC), (eax));
                pc = 0x536F23;
                continue;
            }
            0x536F23 => {
                esi = self.m.r32(ebp.wrapping_sub(0x18));
                fl_a = esi & esi; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x536F46; continue; }
                pc = 0x536F2A;
                continue;
            }
            0x536F2A => {
                ecx = self.m.r32(ebp.wrapping_sub(0x20));
                eax = edi;
                fl_a = ecx; fl_b = edi;
                ecx = ecx.wrapping_sub(edi);
                pc = 0x536F31;
                continue;
            }
            0x536F31 => {
                edx = (self.m.r8(ecx.wrapping_add(eax.wrapping_mul(1))) as u32);
                edx = (edx & !0xFF) | (((self.m.r8(ebp.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(0x1B4)) as u32)) & 0xFF);
                self.m.w8(eax, ((edx & 0xFF)) as u8);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = esi; fl_b = 1;
                esi = esi.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x536F31; continue; }
                pc = 0x536F46;
                continue;
            }
            0x536F46 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ebp.wrapping_sub(8)); fl_b = esi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x536FC3; continue; }
                pc = 0x536F51;
                continue;
            }
            0x536F51 => {
                eax = edi.wrapping_add(2);
                pc = 0x536F54;
                continue;
            }
            0x536F54 => {
                ecx = self.m.r32(ebp.wrapping_sub(0x28));
                ecx = (ecx & !0xFF) | (((self.m.r8(esi.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                edx = (edx & !0xFF) | (((ecx & 0xFF)) & 0xFF);
                edx = (edx & !0xFF) | (((edx & 0xFF) & 1) & 0xFF);
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = 0; fl_b = (((edx & 0xFF)) & 0xFF);
                edx = (edx & !0xFF) | ((0u32.wrapping_sub((edx & 0xFF))) & 0xFF);
                { let v = ((self.m.r8(eax.wrapping_sub(2)) as u32) & (edx & 0xFF)) as u8; self.m.w8(eax.wrapping_sub(2), v); }
                fl_a = (((self.m.r8(eax.wrapping_sub(2)) as u32)) & 0xFF); fl_b = 0;
                edx = (edx & !0xFF) | (((ecx & 0xFF)) & 0xFF);
                fl_c = ((((edx & 0xFF)) & 0xFF) >> (1 - 1)) & 1;
                edx = (edx & !0xFF) | ((((((edx & 0xFF)) & 0xFF) >> (1 & 31))) & 0xFF);
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = 0;
                edx = (edx & !0xFF) | (((edx & 0xFF) & 1) & 0xFF);
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = 0; fl_b = (((edx & 0xFF)) & 0xFF);
                edx = (edx & !0xFF) | ((0u32.wrapping_sub((edx & 0xFF))) & 0xFF);
                { let v = ((self.m.r8(eax.wrapping_sub(1)) as u32) & (edx & 0xFF)) as u8; self.m.w8(eax.wrapping_sub(1), v); }
                fl_a = (((self.m.r8(eax.wrapping_sub(1)) as u32)) & 0xFF); fl_b = 0;
                edx = (edx & !0xFF) | (((ecx & 0xFF)) & 0xFF);
                fl_c = ((((edx & 0xFF)) & 0xFF) >> (2 - 1)) & 1;
                edx = (edx & !0xFF) | ((((((edx & 0xFF)) & 0xFF) >> (2 & 31))) & 0xFF);
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = 0;
                edx = (edx & !0xFF) | (((edx & 0xFF) & 1) & 0xFF);
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = 0; fl_b = (((edx & 0xFF)) & 0xFF);
                edx = (edx & !0xFF) | ((0u32.wrapping_sub((edx & 0xFF))) & 0xFF);
                { let v = ((self.m.r8(eax) as u32) & (edx & 0xFF)) as u8; self.m.w8(eax, v); }
                fl_a = (((self.m.r8(eax) as u32)) & 0xFF); fl_b = 0;
                edx = (edx & !0xFF) | (((ecx & 0xFF)) & 0xFF);
                fl_c = ((((edx & 0xFF)) & 0xFF) >> (3 - 1)) & 1;
                edx = (edx & !0xFF) | ((((((edx & 0xFF)) & 0xFF) >> (3 & 31))) & 0xFF);
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = 0;
                edx = (edx & !0xFF) | (((edx & 0xFF) & 1) & 0xFF);
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = 0; fl_b = (((edx & 0xFF)) & 0xFF);
                edx = (edx & !0xFF) | ((0u32.wrapping_sub((edx & 0xFF))) & 0xFF);
                { let v = ((self.m.r8(eax.wrapping_add(1)) as u32) & (edx & 0xFF)) as u8; self.m.w8(eax.wrapping_add(1), v); }
                fl_a = (((self.m.r8(eax.wrapping_add(1)) as u32)) & 0xFF); fl_b = 0;
                edx = (edx & !0xFF) | (((ecx & 0xFF)) & 0xFF);
                fl_c = ((((edx & 0xFF)) & 0xFF) >> (4 - 1)) & 1;
                edx = (edx & !0xFF) | ((((((edx & 0xFF)) & 0xFF) >> (4 & 31))) & 0xFF);
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = 0;
                edx = (edx & !0xFF) | (((edx & 0xFF) & 1) & 0xFF);
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = 0; fl_b = (((edx & 0xFF)) & 0xFF);
                edx = (edx & !0xFF) | ((0u32.wrapping_sub((edx & 0xFF))) & 0xFF);
                { let v = ((self.m.r8(eax.wrapping_add(2)) as u32) & (edx & 0xFF)) as u8; self.m.w8(eax.wrapping_add(2), v); }
                fl_a = (((self.m.r8(eax.wrapping_add(2)) as u32)) & 0xFF); fl_b = 0;
                edx = (edx & !0xFF) | (((ecx & 0xFF)) & 0xFF);
                fl_c = ((((edx & 0xFF)) & 0xFF) >> (5 - 1)) & 1;
                edx = (edx & !0xFF) | ((((((edx & 0xFF)) & 0xFF) >> (5 & 31))) & 0xFF);
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = 0;
                edx = (edx & !0xFF) | (((edx & 0xFF) & 1) & 0xFF);
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = 0; fl_b = (((edx & 0xFF)) & 0xFF);
                edx = (edx & !0xFF) | ((0u32.wrapping_sub((edx & 0xFF))) & 0xFF);
                { let v = ((self.m.r8(eax.wrapping_add(3)) as u32) & (edx & 0xFF)) as u8; self.m.w8(eax.wrapping_add(3), v); }
                fl_a = (((self.m.r8(eax.wrapping_add(3)) as u32)) & 0xFF); fl_b = 0;
                edx = (edx & !0xFF) | (((ecx & 0xFF)) & 0xFF);
                fl_c = ((((edx & 0xFF)) & 0xFF) >> (6 - 1)) & 1;
                edx = (edx & !0xFF) | ((((((edx & 0xFF)) & 0xFF) >> (6 & 31))) & 0xFF);
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = 0;
                edx = (edx & !0xFF) | (((edx & 0xFF) & 1) & 0xFF);
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = 0;
                fl_c = ((((ecx & 0xFF)) & 0xFF) >> (7 - 1)) & 1;
                ecx = (ecx & !0xFF) | ((((((ecx & 0xFF)) & 0xFF) >> (7 & 31))) & 0xFF);
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = 0; fl_b = (((edx & 0xFF)) & 0xFF);
                edx = (edx & !0xFF) | ((0u32.wrapping_sub((edx & 0xFF))) & 0xFF);
                { let v = ((self.m.r8(eax.wrapping_add(4)) as u32) & (edx & 0xFF)) as u8; self.m.w8(eax.wrapping_add(4), v); }
                fl_a = (((self.m.r8(eax.wrapping_add(4)) as u32)) & 0xFF); fl_b = 0;
                fl_a = 0; fl_b = (((ecx & 0xFF)) & 0xFF);
                ecx = (ecx & !0xFF) | ((0u32.wrapping_sub((ecx & 0xFF))) & 0xFF);
                { let v = ((self.m.r8(eax.wrapping_add(5)) as u32) & (ecx & 0xFF)) as u8; self.m.w8(eax.wrapping_add(5), v); }
                fl_a = (((self.m.r8(eax.wrapping_add(5)) as u32)) & 0xFF); fl_b = 0;
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                let addo = 8;
                eax = eax.wrapping_add(8);
                fl_a = eax; fl_b = addo;
                fl_a = esi; fl_b = self.m.r32(ebp.wrapping_sub(8));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x536F54; continue; }
                pc = 0x536FC3;
                continue;
            }
            0x536FC3 => {
                fl_a = self.m.r32(ebp.wrapping_sub(0x34)); fl_b = 0;
                if fl_a == fl_b { pc = 0x536FDA; continue; }
                pc = 0x536FC9;
                continue;
            }
            0x536FC9 => {
                ecx = self.m.r32(ebp.wrapping_sub(0x3C));
                eax = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(edi, (eax));
                self.m.w32(edi.wrapping_add(4), (eax));
                self.m.w32(edi.wrapping_add(ecx.wrapping_mul(1)), (eax));
                self.m.w32(edi.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(4), (eax));
                pc = 0x536FDA;
                continue;
            }
            0x536FDA => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x536FE2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a8f00(&mut r) { self.gen_bt.push(0x536FE2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x536810, 0x536FE2);
                eax = self.m.r32(ebp.wrapping_sub(0x40));
                ecx = self.m.r32(ebp.wrapping_sub(0x44));
                let addo = eax;
                { let v = (self.m.r32(ebp.wrapping_sub(0x20)).wrapping_add(eax)); self.m.w32(ebp.wrapping_sub(0x20), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x20)); fl_b = addo;
                let addo = ecx;
                { let v = (self.m.r32(ebp.wrapping_sub(0x28)).wrapping_add(ecx)); self.m.w32(ebp.wrapping_sub(0x28), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x28)); fl_b = addo;
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                fl_a = self.m.r32(ebp.wrapping_sub(0xC)); fl_b = 1;
                { let v = (self.m.r32(ebp.wrapping_sub(0xC)).wrapping_sub(1)); self.m.w32(ebp.wrapping_sub(0xC), v); }
                if fl_a != fl_b { pc = 0x536F23; continue; }
                pc = 0x536FFB;
                continue;
            }
            0x536FFB => {
                edx = self.m.r32(ebp.wrapping_sub(0x18));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x537007);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x537007); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x536810, 0x537007);
                eax = self.m.r32(ebp.wrapping_sub(0x2C));
                ecx = self.m.r32(ebp.wrapping_sub(0x10));
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = ecx; fl_b = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x537028; continue; }
                pc = 0x537014;
                continue;
            }
            0x537014 => {
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                esi = eax;
                pc = 0x537018;
                continue;
            }
            0x537018 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x537020);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a8f00(&mut r) { self.gen_bt.push(0x537020); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x536810, 0x537020);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                fl_a = esi; fl_b = 1;
                esi = esi.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x537018; continue; }
                pc = 0x537028;
                continue;
            }
            0x537028 => {
                eax = self.m.r32(ebp.wrapping_sub(0x14));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x537033);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a8b90(&mut r) { self.gen_bt.push(0x537033); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x536810, 0x537033);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                ecx = ebp.wrapping_sub(0x14);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ebp.wrapping_sub(0x24);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x537043);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a90c0(&mut r) { self.gen_bt.push(0x537043); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x536810, 0x537043);
                eax = self.m.r32(ebp.wrapping_sub(0x1C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53704C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d399b(&mut r) { self.gen_bt.push(0x53704C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x536810, 0x53704C);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0x8B1EB8;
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

    /// WA 0x537060 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_537060(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x537060, 0);
        let mut pc = 0x537060u32;
        loop {
            match pc {
            0x537060 => {
                ecx = self.m.r32(eax.wrapping_add(0x488));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = self.m.r32(edx.wrapping_add(0xEF3C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5370BD; continue; }
                pc = 0x537072;
                continue;
            }
            0x537072 => {
                ecx = self.m.r32(eax.wrapping_add(0x484));
                fl_a = ecx; fl_b = 1;
                if fl_a == fl_b { pc = 0x537082; continue; }
                pc = 0x53707D;
                continue;
            }
            0x53707D => {
                fl_a = ecx; fl_b = 4;
                if fl_a != fl_b { pc = 0x5370BD; continue; }
                pc = 0x537082;
                continue;
            }
            0x537082 => {
                fl_a = self.m.r32(eax.wrapping_add(0x434)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5370BD; continue; }
                pc = 0x53708B;
                continue;
            }
            0x53708B => {
                fl_a = self.m.r32(eax.wrapping_add(0x424)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5370BD; continue; }
                pc = 0x537094;
                continue;
            }
            0x537094 => {
                ecx = self.m.r32(0x7A0884);
                fl_a = self.m.r32(ecx.wrapping_add(0x5C)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5370BD; continue; }
                pc = 0x5370A0;
                continue;
            }
            0x5370A0 => {
                eax = self.m.r32(eax.wrapping_add(0x488));
                edx = self.m.r32(eax.wrapping_add(0x24));
                eax = self.m.r32(eax.wrapping_add(0x5CC));
                fl_a = eax; fl_b = self.m.r32(edx.wrapping_add(0xF344));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5370BD; continue; }
                pc = 0x5370B7;
                continue;
            }
            0x5370B7 => {
                eax = 1;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5370BD => {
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

    /// WA 0x5370c0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5370c0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5370C0, 0);
        let mut pc = 0x5370C0u32;
        loop {
            match pc {
            0x5370C0 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(8));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x10));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0x1C));
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x5370DA; continue; }
                pc = 0x5370D4;
                continue;
            }
            0x5370D4 => {
                fl_a = edi; fl_b = self.m.r32(esp.wrapping_add(0x24));
                if fl_a == fl_b { pc = 0x5370DF; continue; }
                pc = 0x5370DA;
                continue;
            }
            0x5370DA => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5370DF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x5370DF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5370C0, 0x5370DF);
                pc = 0x5370DF;
                continue;
            }
            0x5370DF => {
                esi = self.m.r32(esp.wrapping_add(0x20));
                eax = self.m.r32(esp.wrapping_add(0x28));
                fl_a = esi; fl_b = eax;
                if fl_a == fl_b { pc = 0x537117; continue; }
                pc = 0x5370EB;
                continue;
            }
            0x5370EB => {
                ecx = self.m.r32(ebx.wrapping_add(8));
                edx = ecx;
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                fl_c = (((edx as i32) >> (2 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (2 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                fl_a = eax; fl_b = ecx;
                edi = esi.wrapping_add(edx.wrapping_mul(4));
                if fl_a == fl_b { pc = 0x537110; continue; }
                pc = 0x5370FC;
                continue;
            }
            0x5370FC => {
                edx = esi;
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                pc = 0x537100;
                continue;
            }
            0x537100 => {
                ebp = self.m.r32(eax);
                self.m.w32(edx.wrapping_add(eax.wrapping_mul(1)), (ebp));
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = ecx;
                if fl_a != fl_b { pc = 0x537100; continue; }
                pc = 0x53710C;
                continue;
            }
            0x53710C => {
                ebp = self.m.r32(esp.wrapping_add(0x18));
                pc = 0x537110;
                continue;
            }
            0x537110 => {
                self.m.w32(ebx.wrapping_add(8), (edi));
                edi = self.m.r32(esp.wrapping_add(0x1C));
                pc = 0x537117;
                continue;
            }
            0x537117 => {
                self.m.w32(ebp, (edi));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ebp.wrapping_add(4), (esi));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x1C);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// AssignWeaponPanelSlots 0x537130 (EAX = weapon table): each weapon's panel row (entry +8)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_537130(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x537130, 0);
        let mut pc = 0x537130u32;
        loop {
            match pc {
            0x537130 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(eax.wrapping_add(8), (ecx));
                self.m.w32(eax.wrapping_add(0x7408), (ecx));
                self.m.w32(eax.wrapping_add(0x75D8), (ecx));
                self.m.w32(eax.wrapping_add(0x77A8), (ecx));
                self.m.w32(eax.wrapping_add(0x7238), (ecx));
                self.m.w32(eax.wrapping_add(0x7068), (ecx));
                self.m.w32(eax.wrapping_add(0x7978), (ecx));
                self.m.w32(eax.wrapping_add(0x7B48), (ecx));
                self.m.w32(eax.wrapping_add(0x7EE8), (ecx));
                self.m.w32(eax.wrapping_add(0x7D18), (ecx));
                ecx = 1;
                self.m.w32(eax.wrapping_add(0x1D8), (ecx));
                self.m.w32(eax.wrapping_add(0x3A8), (ecx));
                self.m.w32(eax.wrapping_add(0x578), (ecx));
                self.m.w32(eax.wrapping_add(0x918), (ecx));
                self.m.w32(eax.wrapping_add(0x748), (ecx));
                ecx = 2;
                self.m.w32(eax.wrapping_add(0xAE8), (ecx));
                self.m.w32(eax.wrapping_add(0xCB8), (ecx));
                self.m.w32(eax.wrapping_add(0xE88), (ecx));
                self.m.w32(eax.wrapping_add(0x1058), (ecx));
                self.m.w32(eax.wrapping_add(0x1228), (ecx));
                ecx = 3;
                self.m.w32(eax.wrapping_add(0x13F8), (ecx));
                self.m.w32(eax.wrapping_add(0x15C8), (ecx));
                self.m.w32(eax.wrapping_add(0x1798), (ecx));
                self.m.w32(eax.wrapping_add(0x1968), (ecx));
                self.m.w32(eax.wrapping_add(0x1B38), (ecx));
                ecx = 4;
                self.m.w32(eax.wrapping_add(0x1D08), (ecx));
                self.m.w32(eax.wrapping_add(0x1ED8), (ecx));
                self.m.w32(eax.wrapping_add(0x20A8), (ecx));
                self.m.w32(eax.wrapping_add(0x2278), (ecx));
                self.m.w32(eax.wrapping_add(0x2448), (ecx));
                ecx = 5;
                self.m.w32(eax.wrapping_add(0x29B8), (ecx));
                self.m.w32(eax.wrapping_add(0x2F28), (ecx));
                self.m.w32(eax.wrapping_add(0x2B88), (ecx));
                self.m.w32(eax.wrapping_add(0x2D58), (ecx));
                self.m.w32(eax.wrapping_add(0x2618), (ecx));
                self.m.w32(eax.wrapping_add(0x27E8), (ecx));
                ecx = 6;
                self.m.w32(eax.wrapping_add(0x30F8), (ecx));
                self.m.w32(eax.wrapping_add(0x3668), (ecx));
                self.m.w32(eax.wrapping_add(0x3838), (ecx));
                self.m.w32(eax.wrapping_add(0x32C8), (ecx));
                self.m.w32(eax.wrapping_add(0x3498), (ecx));
                ecx = 7;
                self.m.w32(eax.wrapping_add(0x3A08), (ecx));
                self.m.w32(eax.wrapping_add(0x3DA8), (ecx));
                self.m.w32(eax.wrapping_add(0x4148), (ecx));
                self.m.w32(eax.wrapping_add(0x3BD8), (ecx));
                self.m.w32(eax.wrapping_add(0x3F78), (ecx));
                ecx = 8;
                self.m.w32(eax.wrapping_add(0x4888), (ecx));
                self.m.w32(eax.wrapping_add(0x4318), (ecx));
                self.m.w32(eax.wrapping_add(0x44E8), (ecx));
                self.m.w32(eax.wrapping_add(0x46B8), (ecx));
                self.m.w32(eax.wrapping_add(0x4A58), (ecx));
                ecx = 9;
                self.m.w32(eax.wrapping_add(0x4FC8), (ecx));
                self.m.w32(eax.wrapping_add(0x4DF8), (ecx));
                self.m.w32(eax.wrapping_add(0x5368), (ecx));
                self.m.w32(eax.wrapping_add(0x5198), (ecx));
                self.m.w32(eax.wrapping_add(0x4C28), (ecx));
                ecx = 0xA;
                self.m.w32(eax.wrapping_add(0x5538), (ecx));
                self.m.w32(eax.wrapping_add(0x5708), (ecx));
                self.m.w32(eax.wrapping_add(0x58D8), (ecx));
                self.m.w32(eax.wrapping_add(0x5AA8), (ecx));
                self.m.w32(eax.wrapping_add(0x5C78), (ecx));
                ecx = 0xB;
                self.m.w32(eax.wrapping_add(0x61E8), (ecx));
                self.m.w32(eax.wrapping_add(0x63B8), (ecx));
                self.m.w32(eax.wrapping_add(0x6588), (ecx));
                self.m.w32(eax.wrapping_add(0x6018), (ecx));
                self.m.w32(eax.wrapping_add(0x5E48), (ecx));
                ecx = 0xC;
                self.m.w32(eax.wrapping_add(0x6E98), (ecx));
                self.m.w32(eax.wrapping_add(0x6928), (ecx));
                self.m.w32(eax.wrapping_add(0x6758), (ecx));
                self.m.w32(eax.wrapping_add(0x6CC8), (ecx));
                self.m.w32(eax.wrapping_add(0x6AF8), (ecx));
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// InitWeaponDefaultsBaseline 0x537320 (EAX = weapon table; GameInfo, the range cap)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_537320(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x537320, 0);
        let mut pc = 0x537320u32;
        loop {
            match pc {
            0x537320 => {
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                edx = (edx & !0xFF) | (((self.m.r8(ecx.wrapping_add(0xD963)) as u32)) & 0xFF);
                ebx = 0x64;
                ebp = 1;
                self.m.w32(eax.wrapping_add(0x18), (ebp));
                self.m.w8(esp.wrapping_add(0x13), ((edx & 0xFF)) as u8);
                edx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(eax.wrapping_add(0x10), (edx));
                self.m.w32(eax.wrapping_add(0xC), (edx));
                self.m.w32(eax.wrapping_add(0x14), (edx));
                self.m.w32(eax.wrapping_add(0x1C), (edx));
                self.m.w32(eax.wrapping_add(0x20), (edx));
                self.m.w32(eax.wrapping_add(0x30), (edx));
                self.m.w32(eax.wrapping_add(0x5188), (ebx));
                self.m.w32(eax.wrapping_add(0x518C), (ebx));
                self.m.w32(eax.wrapping_add(0x4FCC), (ebp));
                self.m.w32(eax.wrapping_add(0x4FD0), (ebp));
                self.m.w32(eax.wrapping_add(0x4FD4), (ebp));
                self.m.w32(eax.wrapping_add(0x4FD8), (ebp));
                self.m.w32(eax.wrapping_add(0x4FE0), (ebp));
                self.m.w32(eax.wrapping_add(0x4FDC), (edx));
                self.m.w32(eax.wrapping_add(0x4FF0), (ebp));
                self.m.w32(eax.wrapping_add(0x4FF4), (9));
                self.m.w32(eax.wrapping_add(0x4FF8), (ebp));
                self.m.w32(eax.wrapping_add(0x4FFC), (0x38));
                self.m.w32(eax.wrapping_add(0x5000), (edx));
                self.m.w32(eax.wrapping_add(0x5004), (0x190));
                self.m.w32(eax.wrapping_add(0x5008), (0x7D0));
                ecx = 3;
                esi = 0x32;
                self.m.w32(eax.wrapping_add(0x204), (ecx));
                self.m.w32(eax.wrapping_add(0x208), (ecx));
                ecx = 2;
                self.m.w32(eax.wrapping_add(0x398), (ebx));
                self.m.w32(eax.wrapping_add(0x39C), (ebx));
                self.m.w32(eax.wrapping_add(0x1DC), (ebp));
                self.m.w32(eax.wrapping_add(0x1E0), (ebp));
                self.m.w32(eax.wrapping_add(0x1E4), (ebp));
                self.m.w32(eax.wrapping_add(0x1E8), (ebp));
                self.m.w32(eax.wrapping_add(0x1F0), (ebp));
                self.m.w32(eax.wrapping_add(0x1EC), (edx));
                self.m.w32(eax.wrapping_add(0x200), (ebp));
                self.m.w32(eax.wrapping_add(0x214), (edx));
                self.m.w32(eax.wrapping_add(0x20C), (ecx));
                self.m.w32(eax.wrapping_add(0x210), (edx));
                self.m.w32(eax.wrapping_add(0x2C4), (edx));
                self.m.w32(eax.wrapping_add(0x218), (0x2187E));
                self.m.w32(eax.wrapping_add(0x21C), (edx));
                self.m.w32(eax.wrapping_add(0x220), (ebx));
                self.m.w32(eax.wrapping_add(0x224), (esi));
                self.m.w32(eax.wrapping_add(0x228), (edx));
                self.m.w32(eax.wrapping_add(0x230), (0x30));
                self.m.w32(eax.wrapping_add(0x234), (ecx));
                self.m.w32(eax.wrapping_add(0x238), (0x83));
                self.m.w32(eax.wrapping_add(0x23C), (esi));
                self.m.w32(eax.wrapping_add(0x240), (ebx));
                self.m.w32(eax.wrapping_add(0x244), (esi));
                self.m.w32(eax.wrapping_add(0x248), (ebx));
                self.m.w32(eax.wrapping_add(0x24C), (ebx));
                self.m.w32(eax.wrapping_add(0x250), (edx));
                self.m.w32(eax.wrapping_add(0x254), (ebx));
                self.m.w32(eax.wrapping_add(0x258), (edx));
                self.m.w32(eax.wrapping_add(0x25C), (0x2328));
                self.m.w32(eax.wrapping_add(0x260), (edx));
                self.m.w32(eax.wrapping_add(0x264), (edx));
                self.m.w32(eax.wrapping_add(0x268), (edx));
                self.m.w32(eax.wrapping_add(0x26C), (edx));
                self.m.w32(eax.wrapping_add(0x270), (edx));
                self.m.w32(eax.wrapping_add(0x274), (ecx));
                self.m.w32(eax.wrapping_add(0x278), (0x400000));
                self.m.w32(eax.wrapping_add(0x284), (edx));
                self.m.w32(eax.wrapping_add(0x27C), (ebp));
                self.m.w32(eax.wrapping_add(0x280), (edx));
                self.m.w32(eax.wrapping_add(0x288), (8));
                self.m.w32(eax.wrapping_add(0x28C), (edx));
                self.m.w32(eax.wrapping_add(0x290), (edx));
                self.m.w32(eax.wrapping_add(0x294), (edx));
                self.m.w32(eax.wrapping_add(0x298), (edx));
                self.m.w32(eax.wrapping_add(0x29C), (edx));
                self.m.w32(eax.wrapping_add(0x2A0), (edx));
                self.m.w32(eax.wrapping_add(0x2C0), (edx));
                esi = self.m.r32(esp.wrapping_add(0x1C));
                self.m.w32(eax.wrapping_add(0x568), (ebx));
                self.m.w32(eax.wrapping_add(0x56C), (ebx));
                self.m.w32(eax.wrapping_add(0x3AC), (edx));
                self.m.w32(eax.wrapping_add(0x3B0), (ebp));
                self.m.w32(eax.wrapping_add(0x3B4), (ebp));
                self.m.w32(eax.wrapping_add(0x3B8), (ebp));
                self.m.w32(eax.wrapping_add(0x3BC), (edx));
                self.m.w32(eax.wrapping_add(0x3C0), (ebp));
                self.m.w32(eax.wrapping_add(0x3D0), (ebp));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(0xD778)); fl_b = 0x21;
                self.m.w32(eax.wrapping_add(0x3D8), (3));
                ecx = (ecx & !0xFF) | ((((fl_a as i32) < (fl_b as i32)) as u32) & 0xFF);
                self.m.w32(eax.wrapping_add(0x3E4), (edx));
                self.m.w32(eax.wrapping_add(0x3E0), (edx));
                self.m.w32(eax.wrapping_add(0x494), (edx));
                self.m.w32(eax.wrapping_add(0x3E8), (0x2187E));
                self.m.w32(eax.wrapping_add(0x3EC), (edx));
                self.m.w32(eax.wrapping_add(0x3F0), (ebx));
                fl_a = ecx; fl_b = ebp;
                ecx = ecx.wrapping_sub(ebp);
                self.m.w32(eax.wrapping_add(0x3F8), (edx));
                self.m.w32(eax.wrapping_add(0x400), (0x3B));
                self.m.w32(eax.wrapping_add(0x404), (ebp));
                self.m.w32(eax.wrapping_add(0x408), (edx));
                self.m.w32(eax.wrapping_add(0x40C), (edx));
                self.m.w32(eax.wrapping_add(0x410), (ebx));
                self.m.w32(eax.wrapping_add(0x418), (ebx));
                self.m.w32(eax.wrapping_add(0x41C), (edx));
                self.m.w32(eax.wrapping_add(0x420), (edx));
                self.m.w32(eax.wrapping_add(0x424), (ebx));
                self.m.w32(eax.wrapping_add(0x428), (edx));
                self.m.w32(eax.wrapping_add(0x42C), (0x2710));
                self.m.w32(eax.wrapping_add(0x430), (edx));
                self.m.w32(eax.wrapping_add(0x434), (edx));
                self.m.w32(eax.wrapping_add(0x438), (edx));
                self.m.w32(eax.wrapping_add(0x43C), (edx));
                self.m.w32(eax.wrapping_add(0x440), (edx));
                self.m.w32(eax.wrapping_add(0x444), (ebp));
                self.m.w32(eax.wrapping_add(0x44C), (0x3A));
                self.m.w32(eax.wrapping_add(0x454), (0x83));
                self.m.w32(eax.wrapping_add(0x45C), (ebx));
                self.m.w32(eax.wrapping_add(0x464), (ebp));
                self.m.w32(eax.wrapping_add(0x468), (0x1F4));
                self.m.w32(eax.wrapping_add(0x46C), (0x1194));
                self.m.w32(eax.wrapping_add(0x490), (edx));
                ecx = ecx & 5;
                fl_a = ecx; fl_b = 0;
                let addo = 7;
                ecx = ecx.wrapping_add(7);
                fl_a = ecx; fl_b = addo;
                self.m.w32(eax.wrapping_add(0x3D4), (ecx));
                ecx = 0x32;
                self.m.w32(eax.wrapping_add(0x3F4), (ecx));
                self.m.w32(eax.wrapping_add(0x414), (ecx));
                self.m.w32(eax.wrapping_add(0x458), (ecx));
                self.m.w32(eax.wrapping_add(0x460), (ecx));
                esi = 2;
                self.m.w32(eax.wrapping_add(0x3DC), (esi));
                self.m.w32(eax.wrapping_add(0x450), (esi));
                esi = self.m.r32(esp.wrapping_add(0x1C));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(eax.wrapping_add(0x738), (ebx));
                self.m.w32(eax.wrapping_add(0x73C), (ebx));
                self.m.w32(eax.wrapping_add(0x57C), (ebp));
                self.m.w32(eax.wrapping_add(0x580), (ebp));
                self.m.w32(eax.wrapping_add(0x584), (ebp));
                self.m.w32(eax.wrapping_add(0x588), (ebp));
                self.m.w32(eax.wrapping_add(0x58C), (edx));
                self.m.w32(eax.wrapping_add(0x590), (ebp));
                self.m.w32(eax.wrapping_add(0x5A0), (ebp));
                fl_a = self.m.r32(esi.wrapping_add(0xD778)); fl_b = 0x21;
                self.m.w32(eax.wrapping_add(0x5A8), (3));
                ecx = (ecx & !0xFF) | ((((fl_a as i32) >= (fl_b as i32)) as u32) & 0xFF);
                self.m.w32(eax.wrapping_add(0x5B4), (edx));
                self.m.w32(eax.wrapping_add(0x5B0), (ebx));
                ecx = ecx.wrapping_mul(8).wrapping_add(3);
                self.m.w32(eax.wrapping_add(0x5A4), (ecx));
                ecx = 2;
                self.m.w32(eax.wrapping_add(0x5AC), (ecx));
                self.m.w32(eax.wrapping_add(0x5D4), (ecx));
                self.m.w32(eax.wrapping_add(0x614), (ecx));
                self.m.w32(eax.wrapping_add(0x5B8), (0x2187E));
                self.m.w32(eax.wrapping_add(0x5BC), (edx));
                self.m.w32(eax.wrapping_add(0x5C0), (ebx));
                self.m.w32(eax.wrapping_add(0x5C8), (edx));
                self.m.w32(eax.wrapping_add(0x5D0), (0x34));
                self.m.w32(eax.wrapping_add(0x5D8), (0x83));
                self.m.w32(eax.wrapping_add(0x5DC), (0x32));
                self.m.w32(eax.wrapping_add(0x5E0), (ebx));
                self.m.w32(eax.wrapping_add(0x5E4), (0x32));
                self.m.w32(eax.wrapping_add(0x5E8), (ebx));
                self.m.w32(eax.wrapping_add(0x5EC), (edx));
                self.m.w32(eax.wrapping_add(0x5F0), (edx));
                self.m.w32(eax.wrapping_add(0x5F4), (ebx));
                self.m.w32(eax.wrapping_add(0x5F8), (edx));
                self.m.w32(eax.wrapping_add(0x5FC), (0x2328));
                self.m.w32(eax.wrapping_add(0x600), (edx));
                self.m.w32(eax.wrapping_add(0x604), (edx));
                self.m.w32(eax.wrapping_add(0x608), (edx));
                self.m.w32(eax.wrapping_add(0x60C), (edx));
                self.m.w32(eax.wrapping_add(0x610), (edx));
                self.m.w32(eax.wrapping_add(0x618), (0x400000));
                self.m.w32(eax.wrapping_add(0x624), (edx));
                self.m.w32(eax.wrapping_add(0x61C), (ebp));
                self.m.w32(eax.wrapping_add(0x620), (edx));
                self.m.w32(eax.wrapping_add(0x628), (8));
                self.m.w32(eax.wrapping_add(0x62C), (edx));
                self.m.w32(eax.wrapping_add(0x630), (edx));
                self.m.w32(eax.wrapping_add(0x634), (edx));
                self.m.w32(eax.wrapping_add(0x638), (edx));
                self.m.w32(eax.wrapping_add(0x63C), (edx));
                self.m.w32(eax.wrapping_add(0x640), (edx));
                self.m.w32(eax.wrapping_add(0x664), (edx));
                self.m.w32(eax.wrapping_add(0x660), (ebp));
                self.m.w32(eax.wrapping_add(0x668), (5));
                self.m.w32(eax.wrapping_add(0x674), (0xFFFFFFFF));
                self.m.w32(eax.wrapping_add(0x678), (0x2D));
                edi = 0x1E;
                self.m.w32(eax.wrapping_add(0x5C4), (edi));
                self.m.w32(eax.wrapping_add(0x66C), (edi));
                self.m.w32(eax.wrapping_add(0x670), (edi));
                esi = eax.wrapping_add(0x5B8);
                edi = eax.wrapping_add(0x67C);
                ecx = 0x2A;
                { let n = ecx.wrapping_mul(4); if edi != esi && edi.wrapping_sub(esi) < n { while ecx != 0 { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); ecx -= 1; } } else { self.m.copy(edi, esi, n); esi = esi.wrapping_add(n); edi = edi.wrapping_add(n); ecx = 0; } }
                self.m.w32(eax.wrapping_add(0x690), (ebp));
                self.m.w32(eax.wrapping_add(0x694), (0x36));
                self.m.w32(eax.wrapping_add(0x6A0), (0x14));
                self.m.w32(eax.wrapping_add(0x6BC), (edx));
                self.m.w32(eax.wrapping_add(0x6C0), (0x2328));
                self.m.w32(eax.wrapping_add(0x6C4), (edx));
                self.m.w32(eax.wrapping_add(0x67C), (0x2183E));
                ecx = 0x32;
                esi = 2;
                self.m.w32(eax.wrapping_add(0xAD8), (ebx));
                self.m.w32(eax.wrapping_add(0xADC), (edx));
                self.m.w32(eax.wrapping_add(0x91C), (edx));
                self.m.w32(eax.wrapping_add(0x920), (ebp));
                self.m.w32(eax.wrapping_add(0x924), (ebp));
                self.m.w32(eax.wrapping_add(0x928), (ebp));
                self.m.w32(eax.wrapping_add(0x92C), (edx));
                self.m.w32(eax.wrapping_add(0x930), (ebp));
                self.m.w32(eax.wrapping_add(0x940), (ebp));
                self.m.w32(eax.wrapping_add(0x944), (8));
                self.m.w32(eax.wrapping_add(0x948), (3));
                self.m.w32(eax.wrapping_add(0x954), (edx));
                self.m.w32(eax.wrapping_add(0x94C), (esi));
                self.m.w32(eax.wrapping_add(0x950), (ecx));
                self.m.w32(eax.wrapping_add(0xA04), (ecx));
                self.m.w32(eax.wrapping_add(0x958), (0x2187E));
                self.m.w32(eax.wrapping_add(0x95C), (edx));
                self.m.w32(eax.wrapping_add(0x960), (edx));
                self.m.w32(eax.wrapping_add(0x964), (edx));
                self.m.w32(eax.wrapping_add(0x968), (edx));
                self.m.w32(eax.wrapping_add(0x970), (0x41));
                self.m.w32(eax.wrapping_add(0x974), (esi));
                self.m.w32(eax.wrapping_add(0x978), (0x83));
                self.m.w32(eax.wrapping_add(0x97C), (ecx));
                self.m.w32(eax.wrapping_add(0x980), (ebx));
                self.m.w32(eax.wrapping_add(0x984), (ecx));
                esi = self.m.r32(esp.wrapping_add(0x1C));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(eax.wrapping_add(0x988), (ebx));
                self.m.w32(eax.wrapping_add(0x98C), (edx));
                self.m.w32(eax.wrapping_add(0x990), (edx));
                self.m.w32(eax.wrapping_add(0x994), (ebx));
                self.m.w32(eax.wrapping_add(0x998), (edx));
                self.m.w32(eax.wrapping_add(0x99C), (0x4E20));
                self.m.w32(eax.wrapping_add(0x9A0), (edx));
                self.m.w32(eax.wrapping_add(0x9A4), (edx));
                self.m.w32(eax.wrapping_add(0x9A8), (edx));
                self.m.w32(eax.wrapping_add(0x9AC), (edx));
                self.m.w32(eax.wrapping_add(0x9B0), (ebp));
                fl_a = self.m.r32(esi.wrapping_add(0xD778)); fl_b = 0x1F0;
                self.m.w32(eax.wrapping_add(0x9B8), (0x400000));
                ecx = (ecx & !0xFF) | ((((fl_a as i32) < (fl_b as i32)) as u32) & 0xFF);
                self.m.w32(eax.wrapping_add(0x9C4), (edx));
                self.m.w32(eax.wrapping_add(0x9BC), (ebp));
                self.m.w32(eax.wrapping_add(0x9C0), (edx));
                self.m.w32(eax.wrapping_add(0x9C8), (8));
                self.m.w32(eax.wrapping_add(0x9CC), (edx));
                self.m.w32(eax.wrapping_add(0x9D0), (edx));
                fl_a = ecx; fl_b = ebp;
                ecx = ecx.wrapping_sub(ebp);
                ecx = ecx & 3;
                fl_a = ecx; fl_b = 0;
                let addo = 2;
                ecx = ecx.wrapping_add(2);
                fl_a = ecx; fl_b = addo;
                self.m.w32(eax.wrapping_add(0x9B4), (ecx));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(eax.wrapping_add(0x9D4), (edx));
                self.m.w32(eax.wrapping_add(0x9D8), (edx));
                self.m.w32(eax.wrapping_add(0x9DC), (edx));
                self.m.w32(eax.wrapping_add(0x9E0), (edx));
                fl_a = self.m.r32(esi.wrapping_add(0xD778)); fl_b = 0x1F0;
                esi = 0x42187E;
                ecx = (ecx & !0xFF) | ((((fl_a as i32) >= (fl_b as i32)) as u32) & 0xFF);
                edi = 3;
                self.m.w32(eax.wrapping_add(0xA08), (ebp));
                self.m.w32(eax.wrapping_add(0xA0C), (edx));
                self.m.w32(eax.wrapping_add(0xA10), (edx));
                self.m.w32(eax.wrapping_add(0xA14), (edx));
                self.m.w32(eax.wrapping_add(0xA18), (edx));
                ecx = ecx.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(1);
                self.m.w32(eax.wrapping_add(0xA00), (ecx));
                ecx = 0x32;
                self.m.w32(eax.wrapping_add(0xA1C), (edx));
                self.m.w32(eax.wrapping_add(0xA20), (edx));
                self.m.w32(eax.wrapping_add(0xA24), (ebx));
                self.m.w32(eax.wrapping_add(0xA28), (0x4B));
                self.m.w32(eax.wrapping_add(0xA2C), (edx));
                self.m.w32(eax.wrapping_add(0xA34), (0x98));
                self.m.w32(eax.wrapping_add(0xA38), (6));
                self.m.w32(eax.wrapping_add(0xA30), (ebp));
                self.m.w32(eax.wrapping_add(0xA3C), (0x83));
                self.m.w32(eax.wrapping_add(0xA40), (edx));
                self.m.w32(eax.wrapping_add(0xA44), (ebx));
                self.m.w32(eax.wrapping_add(0xA48), (ecx));
                self.m.w32(eax.wrapping_add(0xA4C), (ebx));
                self.m.w32(eax.wrapping_add(0xA50), (edx));
                self.m.w32(eax.wrapping_add(0xA54), (edx));
                self.m.w32(eax.wrapping_add(0xA58), (ebx));
                self.m.w32(eax.wrapping_add(0xA5C), (0x1388));
                self.m.w32(eax.wrapping_add(0xA60), (0x2710));
                self.m.w32(eax.wrapping_add(0xA64), (edx));
                self.m.w32(eax.wrapping_add(0xA68), (edx));
                self.m.w32(eax.wrapping_add(0xA6C), (edx));
                self.m.w32(eax.wrapping_add(0xA70), (edx));
                self.m.w32(eax.wrapping_add(0xA74), (ebp));
                self.m.w32(eax.wrapping_add(0xA78), (edi));
                self.m.w32(eax.wrapping_add(0xA7C), (esi));
                self.m.w32(eax.wrapping_add(0xA80), (esi));
                self.m.w32(eax.wrapping_add(0xA84), (ebx));
                self.m.w32(eax.wrapping_add(0xA88), (4));
                self.m.w32(eax.wrapping_add(0xA8C), (edx));
                self.m.w32(eax.wrapping_add(0xA94), (edx));
                self.m.w32(eax.wrapping_add(0xA98), (0x19));
                self.m.w32(eax.wrapping_add(0xA9C), (ebx));
                self.m.w32(eax.wrapping_add(0xAA0), (ecx));
                self.m.w32(eax.wrapping_add(0xAB4), (edx));
                self.m.w32(eax.wrapping_add(0xAB8), (edx));
                self.m.w32(eax.wrapping_add(0xABC), (edx));
                self.m.w32(eax.wrapping_add(0xAC0), (edx));
                self.m.w32(eax.wrapping_add(0xAA4), (0xFFFFFFF6));
                self.m.w32(eax.wrapping_add(0xAA8), (edx));
                self.m.w32(eax.wrapping_add(0xAAC), (edx));
                self.m.w32(eax.wrapping_add(0x908), (ebx));
                self.m.w32(eax.wrapping_add(0x90C), (ebx));
                self.m.w32(eax.wrapping_add(0x74C), (edx));
                self.m.w32(eax.wrapping_add(0x750), (ebp));
                self.m.w32(eax.wrapping_add(0x754), (ebp));
                self.m.w32(eax.wrapping_add(0x758), (ebp));
                self.m.w32(eax.wrapping_add(0x75C), (edx));
                self.m.w32(eax.wrapping_add(0x760), (ebp));
                self.m.w32(eax.wrapping_add(0x770), (ebp));
                self.m.w32(eax.wrapping_add(0x774), (7));
                self.m.w32(eax.wrapping_add(0x778), (edi));
                self.m.w32(eax.wrapping_add(0x784), (edx));
                self.m.w32(eax.wrapping_add(0x780), (0x21));
                self.m.w32(eax.wrapping_add(0x834), (0x33));
                self.m.w32(eax.wrapping_add(0x788), (0x42187E));
                self.m.w32(eax.wrapping_add(0x78C), (edx));
                self.m.w32(eax.wrapping_add(0x790), (ebx));
                self.m.w32(eax.wrapping_add(0x794), (0x4B));
                self.m.w32(eax.wrapping_add(0x798), (edx));
                self.m.w32(eax.wrapping_add(0x7A0), (0xAF));
                self.m.w32(eax.wrapping_add(0x7A4), (edi));
                self.m.w32(eax.wrapping_add(0x7A8), (edx));
                self.m.w32(eax.wrapping_add(0x7AC), (edx));
                self.m.w32(eax.wrapping_add(0x7B0), (ebx));
                self.m.w32(eax.wrapping_add(0x7B4), (ecx));
                self.m.w32(eax.wrapping_add(0x7B8), (ebx));
                self.m.w32(eax.wrapping_add(0x7BC), (edx));
                self.m.w32(eax.wrapping_add(0x7C0), (edx));
                self.m.w32(eax.wrapping_add(0x7C4), (ebx));
                self.m.w32(eax.wrapping_add(0x7C8), (edx));
                self.m.w32(eax.wrapping_add(0x7CC), (0x2710));
                self.m.w32(eax.wrapping_add(0x7D0), (edx));
                self.m.w32(eax.wrapping_add(0x7D4), (edx));
                self.m.w32(eax.wrapping_add(0x7D8), (edx));
                self.m.w32(eax.wrapping_add(0x7DC), (edx));
                self.m.w32(eax.wrapping_add(0x7E0), (edx));
                self.m.w32(eax.wrapping_add(0x7E4), (ebp));
                self.m.w32(eax.wrapping_add(0x7EC), (0xAF));
                self.m.w32(eax.wrapping_add(0x7F0), (edi));
                self.m.w32(eax.wrapping_add(0x7F4), (0x86));
                self.m.w32(eax.wrapping_add(0x7F8), (0xA));
                self.m.w32(eax.wrapping_add(0x7FC), (0x14));
                self.m.w32(eax.wrapping_add(0x800), (ecx));
                self.m.w32(eax.wrapping_add(0x808), (0x1F4));
                self.m.w32(eax.wrapping_add(0x80C), (0x1194));
                self.m.w32(eax.wrapping_add(0x830), (edx));
                esi = 2;
                self.m.w32(eax.wrapping_add(0x77C), (esi));
                self.m.w32(eax.wrapping_add(0x804), (esi));
                self.m.w32(eax.wrapping_add(0x7058), (ebx));
                self.m.w32(eax.wrapping_add(0x705C), (ebx));
                self.m.w32(eax.wrapping_add(0x6E9C), (edx));
                self.m.w32(eax.wrapping_add(0x6EA0), (ebp));
                self.m.w32(eax.wrapping_add(0x6EA4), (ebp));
                self.m.w32(eax.wrapping_add(0x6EA8), (ebp));
                self.m.w32(eax.wrapping_add(0x6EAC), (edx));
                self.m.w32(eax.wrapping_add(0x6EB0), (ebp));
                self.m.w32(eax.wrapping_add(0x6EC0), (ebp));
                self.m.w32(eax.wrapping_add(0x6EC4), (7));
                self.m.w32(eax.wrapping_add(0x6EC8), (edi));
                self.m.w32(eax.wrapping_add(0x6ED4), (edx));
                self.m.w32(eax.wrapping_add(0x6ECC), (esi));
                self.m.w32(eax.wrapping_add(0x6ED0), (0x42));
                self.m.w32(eax.wrapping_add(0x6F84), (edx));
                self.m.w32(eax.wrapping_add(0x6ED8), (0x2187E));
                self.m.w32(eax.wrapping_add(0x6EDC), (edx));
                self.m.w32(eax.wrapping_add(0x6EE0), (ebx));
                self.m.w32(eax.wrapping_add(0x6EE4), (ebx));
                self.m.w32(eax.wrapping_add(0x6EE8), (edx));
                self.m.w32(eax.wrapping_add(0x6EF0), (0x31));
                self.m.w32(eax.wrapping_add(0x6EF4), (ebp));
                self.m.w32(eax.wrapping_add(0x6EF8), (edx));
                self.m.w32(eax.wrapping_add(0x6EFC), (edx));
                self.m.w32(eax.wrapping_add(0x6F00), (ebx));
                self.m.w32(eax.wrapping_add(0x6F04), (ecx));
                self.m.w32(eax.wrapping_add(0x6F08), (ebx));
                self.m.w32(eax.wrapping_add(0x6F0C), (edx));
                self.m.w32(eax.wrapping_add(0x6F10), (edx));
                self.m.w32(eax.wrapping_add(0x6F14), (ebx));
                self.m.w32(eax.wrapping_add(0x6F48), (ecx));
                self.m.w32(eax.wrapping_add(0x6F50), (ecx));
                self.m.w32(eax.wrapping_add(0x6F18), (edx));
                self.m.w32(eax.wrapping_add(0x6F1C), (0x2710));
                self.m.w32(eax.wrapping_add(0x6F20), (0x1003E));
                self.m.w32(eax.wrapping_add(0x6F24), (edx));
                self.m.w32(eax.wrapping_add(0x6F28), (edx));
                self.m.w32(eax.wrapping_add(0x6F2C), (edx));
                self.m.w32(eax.wrapping_add(0x6F30), (edx));
                self.m.w32(eax.wrapping_add(0x6F34), (ebp));
                self.m.w32(eax.wrapping_add(0x6F3C), (0x31));
                self.m.w32(eax.wrapping_add(0x6F40), (esi));
                self.m.w32(eax.wrapping_add(0x6F44), (0x87));
                self.m.w32(eax.wrapping_add(0x6F4C), (ebx));
                self.m.w32(eax.wrapping_add(0x6F54), (esi));
                self.m.w32(eax.wrapping_add(0x6F58), (ebx));
                self.m.w32(eax.wrapping_add(0x6F5C), (0x26AC));
                self.m.w32(eax.wrapping_add(0x6F80), (edx));
                fl_a = (((self.m.r8(esp.wrapping_add(0x13)) as u32)) & 0xFF); fl_b = ((2) & 0xFF);
                self.m.w32(eax.wrapping_add(0xB34), (ecx));
                self.m.w32(eax.wrapping_add(0xB40), (ecx));
                self.m.w32(eax.wrapping_add(0xB54), (ecx));
                ecx = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                let addo = ebp;
                ecx = ecx.wrapping_add(ebp);
                fl_a = ecx; fl_b = addo;
                fl_a = 0; fl_b = ecx;
                ecx = 0u32.wrapping_sub(ecx);
                ecx = ecx & 0x20;
                fl_a = ecx; fl_b = 0;
                self.m.w32(eax.wrapping_add(0xCA8), (ebx));
                self.m.w32(eax.wrapping_add(0xCAC), (0x46));
                self.m.w32(eax.wrapping_add(0xAEC), (ebp));
                self.m.w32(eax.wrapping_add(0xAF0), (ebp));
                self.m.w32(eax.wrapping_add(0xAF4), (ebp));
                self.m.w32(eax.wrapping_add(0xAF8), (ebp));
                self.m.w32(eax.wrapping_add(0xAFC), (edx));
                self.m.w32(eax.wrapping_add(0xB00), (ebp));
                self.m.w32(eax.wrapping_add(0xB10), (ebp));
                self.m.w32(eax.wrapping_add(0xB14), (esi));
                self.m.w32(eax.wrapping_add(0xB18), (edi));
                self.m.w32(eax.wrapping_add(0xB24), (ebp));
                self.m.w32(eax.wrapping_add(0xB1C), (esi));
                self.m.w32(eax.wrapping_add(0xB20), (edx));
                self.m.w32(eax.wrapping_add(0xBD4), (edx));
                self.m.w32(eax.wrapping_add(0xB28), (edx));
                self.m.w32(eax.wrapping_add(0xB2C), (edx));
                self.m.w32(eax.wrapping_add(0xB30), (ebx));
                self.m.w32(eax.wrapping_add(0xB38), (edx));
                self.m.w32(eax.wrapping_add(0xB44), (ebp));
                self.m.w32(eax.wrapping_add(0xB48), (0x83));
                self.m.w32(eax.wrapping_add(0xB4C), (edx));
                self.m.w32(eax.wrapping_add(0xB50), (ebx));
                self.m.w32(eax.wrapping_add(0xB58), (ebx));
                self.m.w32(eax.wrapping_add(0xB5C), (edx));
                self.m.w32(eax.wrapping_add(0xB60), (edx));
                self.m.w32(eax.wrapping_add(0xB64), (ebx));
                self.m.w32(eax.wrapping_add(0xB68), (0x1388));
                self.m.w32(eax.wrapping_add(0xB6C), (edx));
                self.m.w32(eax.wrapping_add(0xB70), (edx));
                self.m.w32(eax.wrapping_add(0xB74), (edx));
                self.m.w32(eax.wrapping_add(0xB78), (edx));
                self.m.w32(eax.wrapping_add(0xB7C), (edx));
                self.m.w32(eax.wrapping_add(0xB80), (edx));
                self.m.w32(eax.wrapping_add(0xB84), (esi));
                self.m.w32(eax.wrapping_add(0xB94), (0x71));
                self.m.w32(eax.wrapping_add(0xB8C), (edx));
                self.m.w32(eax.wrapping_add(0xB90), (ebx));
                self.m.w32(eax.wrapping_add(0xB98), (8));
                self.m.w32(eax.wrapping_add(0xB9C), (edx));
                self.m.w32(eax.wrapping_add(0xBA0), (edx));
                self.m.w32(eax.wrapping_add(0xBA4), (edx));
                self.m.w32(eax.wrapping_add(0xBA8), (edx));
                self.m.w32(eax.wrapping_add(0xBAC), (edx));
                self.m.w32(eax.wrapping_add(0xBB0), (edx));
                self.m.w32(eax.wrapping_add(0xBD0), (edx));
                self.m.w32(esp.wrapping_add(0x14), (ecx));
                ecx = ecx | 0x42185E;
                fl_a = ecx; fl_b = 0;
                self.m.w32(eax.wrapping_add(0xB88), (ecx));
                self.m.w32(esp.wrapping_add(0x1C), (ecx));
                self.m.w32(eax.wrapping_add(0xE78), (0x19));
                self.m.w32(eax.wrapping_add(0xE7C), (0x46));
                self.m.w32(eax.wrapping_add(0xCBC), (ebp));
                self.m.w32(eax.wrapping_add(0xCC0), (ebp));
                self.m.w32(eax.wrapping_add(0xCC4), (ebp));
                self.m.w32(eax.wrapping_add(0xD58), (ecx));
                self.m.w32(eax.wrapping_add(0xCF8), (edx));
                self.m.w32(eax.wrapping_add(0xCFC), (edx));
                self.m.w32(eax.wrapping_add(0xD00), (ebx));
                self.m.w32(eax.wrapping_add(0xD04), (0x1E));
                self.m.w32(eax.wrapping_add(0xD08), (edx));
                self.m.w32(eax.wrapping_add(0xD10), (0x35));
                self.m.w32(eax.wrapping_add(0xD14), (ebp));
                self.m.w32(eax.wrapping_add(0xD18), (0x83));
                self.m.w32(eax.wrapping_add(0xD1C), (edx));
                self.m.w32(eax.wrapping_add(0xD20), (ebx));
                self.m.w32(eax.wrapping_add(0xD24), (0x32));
                self.m.w32(eax.wrapping_add(0xD28), (ebx));
                self.m.w32(eax.wrapping_add(0xD2C), (edx));
                self.m.w32(eax.wrapping_add(0xD30), (edx));
                self.m.w32(eax.wrapping_add(0xD34), (ebx));
                self.m.w32(eax.wrapping_add(0xD38), (0x1388));
                self.m.w32(eax.wrapping_add(0xD3C), (edx));
                self.m.w32(eax.wrapping_add(0xD40), (edx));
                self.m.w32(eax.wrapping_add(0xD44), (edx));
                self.m.w32(eax.wrapping_add(0xD48), (edx));
                self.m.w32(eax.wrapping_add(0xD4C), (edx));
                self.m.w32(eax.wrapping_add(0xD50), (edx));
                self.m.w32(eax.wrapping_add(0xD64), (0x71));
                self.m.w32(eax.wrapping_add(0xD5C), (edx));
                self.m.w32(eax.wrapping_add(0xD60), (ebx));
                self.m.w32(eax.wrapping_add(0xD68), (8));
                self.m.w32(eax.wrapping_add(0xD6C), (edx));
                self.m.w32(eax.wrapping_add(0xD70), (edx));
                self.m.w32(eax.wrapping_add(0xD74), (edx));
                self.m.w32(eax.wrapping_add(0xD78), (edx));
                self.m.w32(eax.wrapping_add(0xD7C), (edx));
                self.m.w32(eax.wrapping_add(0xD80), (edx));
                self.m.w32(eax.wrapping_add(0xCC8), (ebp));
                self.m.w32(eax.wrapping_add(0xCCC), (edx));
                self.m.w32(eax.wrapping_add(0xCD0), (ebp));
                self.m.w32(eax.wrapping_add(0xCE0), (ebp));
                self.m.w32(eax.wrapping_add(0xCE8), (3));
                self.m.w32(eax.wrapping_add(0xCF4), (ebp));
                self.m.w32(eax.wrapping_add(0xCF0), (edx));
                self.m.w32(eax.wrapping_add(0xDA4), (edx));
                self.m.w32(eax.wrapping_add(0xDA0), (ebp));
                self.m.w32(eax.wrapping_add(0xDA8), (5));
                self.m.w32(eax.wrapping_add(0xDB4), (edx));
                self.m.w32(eax.wrapping_add(0xDB8), (0x2D));
                edi = esi;
                self.m.w32(eax.wrapping_add(0xCE4), (edi));
                self.m.w32(eax.wrapping_add(0xCEC), (edi));
                self.m.w32(eax.wrapping_add(0xD54), (edi));
                ecx = 0x1E;
                self.m.w32(eax.wrapping_add(0xDAC), (ecx));
                self.m.w32(eax.wrapping_add(0xDB0), (ecx));
                esi = eax.wrapping_add(0xCF8);
                edi = eax.wrapping_add(0xDBC);
                ecx = 0x2A;
                { let n = ecx.wrapping_mul(4); if edi != esi && edi.wrapping_sub(esi) < n { while ecx != 0 { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); ecx -= 1; } } else { self.m.copy(edi, esi, n); esi = esi.wrapping_add(n); edi = edi.wrapping_add(n); ecx = 0; } }
                self.m.w32(eax.wrapping_add(0xDD0), (ebp));
                self.m.w32(eax.wrapping_add(0xDD4), (0x36));
                self.m.w32(eax.wrapping_add(0xDE0), (0x14));
                self.m.w32(eax.wrapping_add(0xDFC), (edx));
                self.m.w32(eax.wrapping_add(0xE00), (0x2328));
                self.m.w32(eax.wrapping_add(0xE04), (edx));
                self.m.w32(eax.wrapping_add(0xDBC), (0x2187E));
                ecx = 2;
                esi = eax.wrapping_add(0xEC8);
                self.m.w32(eax.wrapping_add(0x1048), (0x19));
                self.m.w32(eax.wrapping_add(0x104C), (ebx));
                self.m.w32(eax.wrapping_add(0xE8C), (edx));
                self.m.w32(eax.wrapping_add(0xE90), (ebp));
                self.m.w32(eax.wrapping_add(0xE94), (ebp));
                self.m.w32(eax.wrapping_add(0xE98), (ebp));
                self.m.w32(eax.wrapping_add(0xE9C), (edx));
                self.m.w32(eax.wrapping_add(0xEA0), (ebp));
                self.m.w32(eax.wrapping_add(0xEB0), (ebp));
                self.m.w32(eax.wrapping_add(0xEB4), (ecx));
                self.m.w32(eax.wrapping_add(0xEB8), (3));
                self.m.w32(eax.wrapping_add(0xEC4), (ebp));
                self.m.w32(eax.wrapping_add(0xEBC), (ecx));
                self.m.w32(eax.wrapping_add(0xEC0), (edx));
                self.m.w32(eax.wrapping_add(0xF74), (edx));
                self.m.w32(esi, (edx));
                self.m.w32(eax.wrapping_add(0xF24), (ecx));
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                self.m.w32(eax.wrapping_add(0xF28), (ecx));
                self.m.w32(eax.wrapping_add(0xECC), (edx));
                self.m.w32(eax.wrapping_add(0xED0), (ebx));
                self.m.w32(eax.wrapping_add(0xED4), (0x4B));
                self.m.w32(eax.wrapping_add(0xED8), (edx));
                self.m.w32(eax.wrapping_add(0xEE0), (0x33));
                self.m.w32(eax.wrapping_add(0xEE4), (ebp));
                self.m.w32(eax.wrapping_add(0xEE8), (0x83));
                self.m.w32(eax.wrapping_add(0xEEC), (edx));
                self.m.w32(eax.wrapping_add(0xEF0), (ebx));
                self.m.w32(eax.wrapping_add(0xEF4), (0x32));
                self.m.w32(eax.wrapping_add(0xEF8), (ebx));
                self.m.w32(eax.wrapping_add(0xEFC), (edx));
                self.m.w32(eax.wrapping_add(0xF00), (edx));
                self.m.w32(eax.wrapping_add(0xF04), (ebx));
                self.m.w32(eax.wrapping_add(0xF08), (0x1388));
                self.m.w32(eax.wrapping_add(0xF10), (edx));
                self.m.w32(eax.wrapping_add(0xF0C), (edx));
                self.m.w32(eax.wrapping_add(0xF14), (edx));
                self.m.w32(eax.wrapping_add(0xF18), (edx));
                self.m.w32(eax.wrapping_add(0xF1C), (edx));
                self.m.w32(eax.wrapping_add(0xF20), (edx));
                self.m.w32(eax.wrapping_add(0xF34), (0x6F));
                self.m.w32(eax.wrapping_add(0xF2C), (0x3C));
                self.m.w32(eax.wrapping_add(0xF30), (ebx));
                self.m.w32(eax.wrapping_add(0xF38), (8));
                self.m.w32(eax.wrapping_add(0xF3C), (edx));
                self.m.w32(eax.wrapping_add(0xF40), (edx));
                self.m.w32(eax.wrapping_add(0xF44), (edx));
                self.m.w32(eax.wrapping_add(0xF48), (edx));
                self.m.w32(eax.wrapping_add(0xF4C), (edx));
                self.m.w32(eax.wrapping_add(0xF50), (edx));
                self.m.w32(eax.wrapping_add(0xF70), (ebp));
                self.m.w32(eax.wrapping_add(0xF78), (5));
                self.m.w32(eax.wrapping_add(0xF7C), (0x23));
                self.m.w32(eax.wrapping_add(0xF80), (0x1E));
                self.m.w32(eax.wrapping_add(0xF84), (edx));
                self.m.w32(eax.wrapping_add(0xF88), (0x2D));
                edi = eax.wrapping_add(0xF8C);
                ecx = 0x2A;
                { let n = ecx.wrapping_mul(4); if edi != esi && edi.wrapping_sub(esi) < n { while ecx != 0 { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); ecx -= 1; } } else { self.m.copy(edi, esi, n); esi = esi.wrapping_add(n); edi = edi.wrapping_add(n); ecx = 0; } }
                self.m.w32(eax.wrapping_add(0xFA0), (ebp));
                self.m.w32(eax.wrapping_add(0xFA4), (0x33));
                self.m.w32(eax.wrapping_add(0xFB0), (edx));
                self.m.w32(eax.wrapping_add(0xFCC), (edx));
                self.m.w32(eax.wrapping_add(0xFD0), (0x2328));
                self.m.w32(eax.wrapping_add(0xFD4), (edx));
                self.m.w32(eax.wrapping_add(0xF8C), (0x2187E));
                edi = 0x32;
                ecx = 2;
                self.m.w32(eax.wrapping_add(0x4FB8), (edi));
                self.m.w32(eax.wrapping_add(0x4FBC), (edx));
                self.m.w32(eax.wrapping_add(0x4DFC), (edx));
                self.m.w32(eax.wrapping_add(0x4E00), (ebp));
                self.m.w32(eax.wrapping_add(0x4E04), (ebp));
                self.m.w32(eax.wrapping_add(0x4E08), (ebp));
                self.m.w32(eax.wrapping_add(0x4E0C), (edx));
                self.m.w32(eax.wrapping_add(0x4E10), (ebp));
                self.m.w32(eax.wrapping_add(0x4E20), (ebp));
                self.m.w32(eax.wrapping_add(0x4E24), (ecx));
                self.m.w32(eax.wrapping_add(0x4E28), (3));
                self.m.w32(eax.wrapping_add(0x4E34), (ebp));
                self.m.w32(eax.wrapping_add(0x4E2C), (ecx));
                self.m.w32(eax.wrapping_add(0x4E30), (edx));
                self.m.w32(eax.wrapping_add(0x4EE4), (edx));
                self.m.w32(eax.wrapping_add(0x4E38), (edx));
                self.m.w32(eax.wrapping_add(0x4E3C), (edx));
                self.m.w32(eax.wrapping_add(0x4E40), (ebx));
                self.m.w32(eax.wrapping_add(0x4E44), (ebx));
                self.m.w32(eax.wrapping_add(0x4E48), (edx));
                self.m.w32(eax.wrapping_add(0x4E50), (0x38));
                self.m.w32(eax.wrapping_add(0x4E54), (ebp));
                self.m.w32(eax.wrapping_add(0x4E58), (0x83));
                self.m.w32(eax.wrapping_add(0x4E5C), (edx));
                self.m.w32(eax.wrapping_add(0x4E60), (ebx));
                self.m.w32(eax.wrapping_add(0x4E64), (edi));
                self.m.w32(eax.wrapping_add(0x4E68), (ebx));
                self.m.w32(eax.wrapping_add(0x4E6C), (edx));
                self.m.w32(eax.wrapping_add(0x4E70), (edx));
                self.m.w32(eax.wrapping_add(0x4E74), (ebx));
                self.m.w32(eax.wrapping_add(0x4E80), (edx));
                self.m.w32(eax.wrapping_add(0x4E84), (ebp));
                self.m.w32(eax.wrapping_add(0x4E88), (0x68));
                self.m.w32(eax.wrapping_add(0x4E8C), (0x708));
                self.m.w32(eax.wrapping_add(0x4E90), (edx));
                self.m.w32(eax.wrapping_add(0x4E94), (ecx));
                self.m.w32(eax.wrapping_add(0x4EA4), (0x69));
                self.m.w32(eax.wrapping_add(0x4E9C), (0x1E));
                self.m.w32(eax.wrapping_add(0x4EA0), (ebx));
                self.m.w32(eax.wrapping_add(0x4EAC), (edx));
                self.m.w32(eax.wrapping_add(0x4EB0), (edx));
                self.m.w32(eax.wrapping_add(0x4EB4), (edx));
                self.m.w32(eax.wrapping_add(0x4EB8), (edx));
                self.m.w32(eax.wrapping_add(0x4EBC), (edx));
                self.m.w32(eax.wrapping_add(0x4EC0), (edx));
                self.m.w32(eax.wrapping_add(0x4EE0), (edx));
                esi = 0xBB8;
                self.m.w32(eax.wrapping_add(0x4E78), (esi));
                self.m.w32(eax.wrapping_add(0x4E7C), (esi));
                esi = self.m.r32(esp.wrapping_add(0x14));
                esi = esi | 0x4042185E;
                fl_a = esi; fl_b = 0;
                self.m.w32(eax.wrapping_add(0x4E98), (esi));
                esi = 8;
                self.m.w32(eax.wrapping_add(0x4EA8), (esi));
                self.m.w32(eax.wrapping_add(0x56F8), (0x19));
                self.m.w32(eax.wrapping_add(0x56FC), (edx));
                self.m.w32(eax.wrapping_add(0x553C), (ebp));
                self.m.w32(eax.wrapping_add(0x5540), (ebp));
                self.m.w32(eax.wrapping_add(0x5544), (ebp));
                self.m.w32(eax.wrapping_add(0x5548), (ebp));
                self.m.w32(eax.wrapping_add(0x554C), (edx));
                self.m.w32(eax.wrapping_add(0x5550), (ebp));
                self.m.w32(eax.wrapping_add(0x5560), (ebp));
                self.m.w32(eax.wrapping_add(0x5564), (ecx));
                self.m.w32(eax.wrapping_add(0x5568), (3));
                self.m.w32(eax.wrapping_add(0x5574), (ebp));
                self.m.w32(eax.wrapping_add(0x556C), (ecx));
                self.m.w32(eax.wrapping_add(0x5570), (edx));
                self.m.w32(eax.wrapping_add(0x5624), (edx));
                self.m.w32(eax.wrapping_add(0x5578), (0x2187E));
                self.m.w32(eax.wrapping_add(0x557C), (edx));
                self.m.w32(eax.wrapping_add(0x5580), (ebx));
                self.m.w32(eax.wrapping_add(0x5584), (edx));
                self.m.w32(eax.wrapping_add(0x5588), (edx));
                self.m.w32(eax.wrapping_add(0x5590), (0x37));
                self.m.w32(eax.wrapping_add(0x5594), (ebp));
                self.m.w32(eax.wrapping_add(0x5598), (0x83));
                self.m.w32(eax.wrapping_add(0x559C), (edx));
                self.m.w32(eax.wrapping_add(0x55A0), (ebx));
                self.m.w32(eax.wrapping_add(0x55A4), (edi));
                self.m.w32(eax.wrapping_add(0x55A8), (ebx));
                self.m.w32(eax.wrapping_add(0x55AC), (edx));
                self.m.w32(eax.wrapping_add(0x55B0), (edx));
                self.m.w32(eax.wrapping_add(0x55B4), (ebx));
                self.m.w32(eax.wrapping_add(0x55B8), (edx));
                self.m.w32(eax.wrapping_add(0x55BC), (0x2328));
                self.m.w32(eax.wrapping_add(0x55C0), (edx));
                self.m.w32(eax.wrapping_add(0x55C4), (edx));
                self.m.w32(eax.wrapping_add(0x55C8), (edx));
                self.m.w32(eax.wrapping_add(0x55CC), (edx));
                self.m.w32(eax.wrapping_add(0x55D0), (edx));
                self.m.w32(eax.wrapping_add(0x55D4), (ecx));
                self.m.w32(eax.wrapping_add(0x55D8), (0x400000));
                self.m.w32(eax.wrapping_add(0x55E4), (0x71));
                self.m.w32(eax.wrapping_add(0x55DC), (ebp));
                self.m.w32(eax.wrapping_add(0x55E0), (ebx));
                self.m.w32(eax.wrapping_add(0x55E8), (esi));
                self.m.w32(eax.wrapping_add(0x55EC), (edx));
                self.m.w32(eax.wrapping_add(0x55F0), (edx));
                self.m.w32(eax.wrapping_add(0x55F4), (edx));
                self.m.w32(eax.wrapping_add(0x55F8), (edx));
                self.m.w32(eax.wrapping_add(0x55FC), (edx));
                self.m.w32(eax.wrapping_add(0x5600), (edx));
                self.m.w32(eax.wrapping_add(0x5620), (ecx));
                self.m.w32(eax.wrapping_add(0x5628), (0x28));
                self.m.w32(eax.wrapping_add(0x562C), (ebx));
                self.m.w32(eax.wrapping_add(0x5630), (0x1388));
                self.m.w32(eax.wrapping_add(0x5634), (ebp));
                self.m.w32(eax.wrapping_add(0x15B8), (0xA));
                self.m.w32(eax.wrapping_add(0x15BC), (0x14));
                self.m.w32(eax.wrapping_add(0x13FC), (ebp));
                self.m.w32(eax.wrapping_add(0x1400), (ebp));
                self.m.w32(eax.wrapping_add(0x1404), (ecx));
                self.m.w32(eax.wrapping_add(0x1408), (ebp));
                self.m.w32(eax.wrapping_add(0x140C), (edx));
                self.m.w32(eax.wrapping_add(0x1410), (ebp));
                self.m.w32(eax.wrapping_add(0x1420), (ebp));
                self.m.w32(eax.wrapping_add(0x1428), (ecx));
                self.m.w32(eax.wrapping_add(0x142C), (ebp));
                self.m.w32(eax.wrapping_add(0x1430), (0x1F4));
                self.m.w32(eax.wrapping_add(0x1434), (edx));
                self.m.w32(eax.wrapping_add(0x1438), (ebp));
                self.m.w32(eax.wrapping_add(0x143C), (edx));
                self.m.w32(eax.wrapping_add(0x1440), (0x421C7E));
                self.m.w32(eax.wrapping_add(0x1448), (ebx));
                self.m.w32(eax.wrapping_add(0x1444), (edx));
                self.m.w32(eax.wrapping_add(0x144C), (0x19));
                self.m.w32(eax.wrapping_add(0x1450), (edx));
                self.m.w32(eax.wrapping_add(0x1454), (ecx));
                edi = self.m.r32(esp.wrapping_add(0x20));
                self.m.w32(eax.wrapping_add(0x1458), (edi));
                esi = 5;
                self.m.w32(eax.wrapping_add(0x1424), (esi));
                self.m.w32(eax.wrapping_add(0x1788), (0xA));
                self.m.w32(eax.wrapping_add(0x178C), (0xA));
                self.m.w32(eax.wrapping_add(0x15CC), (ebp));
                self.m.w32(eax.wrapping_add(0x15D0), (ebp));
                self.m.w32(eax.wrapping_add(0x15D4), (ebp));
                self.m.w32(eax.wrapping_add(0x15D8), (ebp));
                self.m.w32(eax.wrapping_add(0x15DC), (edx));
                self.m.w32(eax.wrapping_add(0x15E0), (ebp));
                self.m.w32(eax.wrapping_add(0x15F0), (ebp));
                self.m.w32(eax.wrapping_add(0x15F4), (6));
                self.m.w32(eax.wrapping_add(0x15F8), (ecx));
                self.m.w32(eax.wrapping_add(0x15FC), (3));
                self.m.w32(eax.wrapping_add(0x1600), (0x1F4));
                self.m.w32(eax.wrapping_add(0x1604), (esi));
                self.m.w32(eax.wrapping_add(0x1608), (ebp));
                self.m.w32(eax.wrapping_add(0x160C), (edx));
                self.m.w32(eax.wrapping_add(0x1610), (0x421C7E));
                self.m.w32(eax.wrapping_add(0x1618), (ebx));
                self.m.w32(eax.wrapping_add(0x1614), (edx));
                self.m.w32(eax.wrapping_add(0x161C), (esi));
                self.m.w32(eax.wrapping_add(0x1620), (edx));
                self.m.w32(eax.wrapping_add(0x1624), (4));
                self.m.w32(eax.wrapping_add(0x1628), (edi));
                self.m.w32(eax.wrapping_add(0x1958), (0xA));
                self.m.w32(eax.wrapping_add(0x195C), (0x14));
                self.m.w32(eax.wrapping_add(0x179C), (ebp));
                self.m.w32(eax.wrapping_add(0x17A0), (ebp));
                self.m.w32(eax.wrapping_add(0x17A4), (ebp));
                self.m.w32(eax.wrapping_add(0x17A8), (ebp));
                self.m.w32(eax.wrapping_add(0x17AC), (edx));
                self.m.w32(eax.wrapping_add(0x17B0), (ebp));
                self.m.w32(eax.wrapping_add(0x17C0), (ebp));
                self.m.w32(eax.wrapping_add(0x17C4), (ebp));
                self.m.w32(eax.wrapping_add(0x17C8), (ecx));
                self.m.w32(eax.wrapping_add(0x17CC), (0xA));
                self.m.w32(eax.wrapping_add(0x17D0), (edx));
                self.m.w32(eax.wrapping_add(0x17D4), (esi));
                self.m.w32(eax.wrapping_add(0x17D8), (ebp));
                self.m.w32(eax.wrapping_add(0x17DC), (edx));
                self.m.w32(eax.wrapping_add(0x17E0), (0x421C7E));
                self.m.w32(eax.wrapping_add(0x17E8), (0xC8));
                self.m.w32(eax.wrapping_add(0x17E4), (edx));
                self.m.w32(eax.wrapping_add(0x17EC), (esi));
                self.m.w32(eax.wrapping_add(0x17F0), (edx));
                self.m.w32(eax.wrapping_add(0x17F4), (esi));
                self.m.w32(eax.wrapping_add(0x17F8), (edi));
                self.m.w32(eax.wrapping_add(0x1B28), (0xA));
                self.m.w32(eax.wrapping_add(0x1B2C), (0x14));
                self.m.w32(eax.wrapping_add(0x196C), (edx));
                self.m.w32(eax.wrapping_add(0x1970), (ebp));
                self.m.w32(eax.wrapping_add(0x1974), (ebp));
                self.m.w32(eax.wrapping_add(0x1978), (ebp));
                self.m.w32(eax.wrapping_add(0x197C), (edx));
                self.m.w32(eax.wrapping_add(0x1980), (ebp));
                self.m.w32(eax.wrapping_add(0x1990), (ebp));
                self.m.w32(eax.wrapping_add(0x1994), (4));
                self.m.w32(eax.wrapping_add(0x1998), (ecx));
                self.m.w32(eax.wrapping_add(0x199C), (0x14));
                self.m.w32(eax.wrapping_add(0x19C8), (edi));
                self.m.w32(eax.wrapping_add(0x19A0), (edx));
                self.m.w32(eax.wrapping_add(0x19A4), (0x14));
                self.m.w32(eax.wrapping_add(0x19A8), (ebp));
                self.m.w32(eax.wrapping_add(0x19AC), (edx));
                self.m.w32(eax.wrapping_add(0x19B0), (0x421C7E));
                self.m.w32(eax.wrapping_add(0x19B8), (0xC8));
                self.m.w32(eax.wrapping_add(0x19B4), (edx));
                self.m.w32(eax.wrapping_add(0x19BC), (esi));
                self.m.w32(eax.wrapping_add(0x19C0), (edx));
                self.m.w32(eax.wrapping_add(0x19C4), (3));
                self.m.w32(eax.wrapping_add(0x1CF8), (ebx));
                self.m.w32(eax.wrapping_add(0x1CFC), (ebx));
                self.m.w32(eax.wrapping_add(0x1B3C), (ebp));
                self.m.w32(eax.wrapping_add(0x1B40), (ebp));
                self.m.w32(eax.wrapping_add(0x1B44), (ecx));
                self.m.w32(eax.wrapping_add(0x1B48), (ebp));
                self.m.w32(eax.wrapping_add(0x1B4C), (edx));
                self.m.w32(eax.wrapping_add(0x1B50), (ebp));
                self.m.w32(eax.wrapping_add(0x1B60), (ebp));
                self.m.w32(eax.wrapping_add(0x1B64), (0xA));
                self.m.w32(eax.wrapping_add(0x1B6C), (0xF));
                edi = 4;
                self.m.w32(eax.wrapping_add(0x1B68), (edi));
                self.m.w32(eax.wrapping_add(0x1EC8), (ebx));
                self.m.w32(eax.wrapping_add(0x1ECC), (edx));
                self.m.w32(eax.wrapping_add(0x1D0C), (ebp));
                self.m.w32(eax.wrapping_add(0x1D10), (ebp));
                self.m.w32(eax.wrapping_add(0x1D14), (ebp));
                self.m.w32(eax.wrapping_add(0x1D18), (ebp));
                self.m.w32(eax.wrapping_add(0x1D1C), (edx));
                self.m.w32(eax.wrapping_add(0x1D20), (ebp));
                self.m.w32(eax.wrapping_add(0x1D30), (edi));
                self.m.w32(eax.wrapping_add(0x1D34), (ebp));
                self.m.w32(eax.wrapping_add(0x1D38), (0x1E));
                self.m.w32(eax.wrapping_add(0x1D40), (0x3C));
                self.m.w32(eax.wrapping_add(0x1D3C), (0x1E));
                self.m.w32(eax.wrapping_add(0x1D44), (ebx));
                self.m.w32(eax.wrapping_add(0x2098), (ebx));
                self.m.w32(eax.wrapping_add(0x209C), (edx));
                self.m.w32(eax.wrapping_add(0x1EDC), (ebp));
                self.m.w32(eax.wrapping_add(0x1EE0), (ebp));
                self.m.w32(eax.wrapping_add(0x1EE4), (ebp));
                self.m.w32(eax.wrapping_add(0x1EE8), (ebp));
                self.m.w32(eax.wrapping_add(0x1EEC), (edx));
                self.m.w32(eax.wrapping_add(0x1EF0), (ebp));
                self.m.w32(eax.wrapping_add(0x1F00), (edi));
                self.m.w32(eax.wrapping_add(0x1F04), (3));
                self.m.w32(eax.wrapping_add(0x1F08), (0x63));
                self.m.w32(eax.wrapping_add(0x1F0C), (ebx));
                self.m.w32(eax.wrapping_add(0x1F10), (0x53));
                self.m.w32(eax.wrapping_add(0x1F14), (0x1E));
                self.m.w32(eax.wrapping_add(0x1F1C), (0x3C));
                self.m.w32(eax.wrapping_add(0x1F18), (0x3C));
                self.m.w32(eax.wrapping_add(0x1F20), (0x1F4));
                self.m.w32(eax.wrapping_add(0x2268), (ebx));
                self.m.w32(eax.wrapping_add(0x226C), (edx));
                self.m.w32(eax.wrapping_add(0x20AC), (edx));
                self.m.w32(eax.wrapping_add(0x20B0), (ebp));
                self.m.w32(eax.wrapping_add(0x20B4), (ebp));
                self.m.w32(eax.wrapping_add(0x20B8), (ebp));
                self.m.w32(eax.wrapping_add(0x20BC), (edx));
                self.m.w32(eax.wrapping_add(0x20C0), (ebp));
                self.m.w32(eax.wrapping_add(0x20D0), (edi));
                self.m.w32(eax.wrapping_add(0x20D4), (edi));
                self.m.w32(eax.wrapping_add(0x20D8), (0x1F4));
                self.m.w32(eax.wrapping_add(0x20DC), (0x32));
                self.m.w32(eax.wrapping_add(0x20E0), (0x5F));
                self.m.w32(eax.wrapping_add(0x20E4), (0x1E));
                self.m.w32(eax.wrapping_add(0x20E8), (0x78));
                self.m.w32(eax.wrapping_add(0x20EC), (0x1E));
                self.m.w32(eax.wrapping_add(0x2438), (ebx));
                self.m.w32(eax.wrapping_add(0x243C), (edx));
                self.m.w32(eax.wrapping_add(0x227C), (edx));
                self.m.w32(eax.wrapping_add(0x2280), (ebp));
                self.m.w32(eax.wrapping_add(0x2284), (ebp));
                self.m.w32(eax.wrapping_add(0x2288), (ebp));
                self.m.w32(eax.wrapping_add(0x228C), (edx));
                self.m.w32(eax.wrapping_add(0x2290), (ebp));
                self.m.w32(eax.wrapping_add(0x22A0), (edi));
                self.m.w32(eax.wrapping_add(0x22A4), (esi));
                self.m.w32(eax.wrapping_add(0x22A8), (esi));
                self.m.w32(eax.wrapping_add(0x22AC), (0x1E));
                self.m.w32(eax.wrapping_add(0x27D8), (0x32));
                self.m.w32(eax.wrapping_add(0x27DC), (ebx));
                self.m.w32(eax.wrapping_add(0x261C), (edx));
                self.m.w32(eax.wrapping_add(0x2620), (ebp));
                self.m.w32(eax.wrapping_add(0x2624), (ebp));
                self.m.w32(eax.wrapping_add(0x2628), (ebp));
                self.m.w32(eax.wrapping_add(0x2630), (ebp));
                self.m.w32(eax.wrapping_add(0x2640), (ecx));
                self.m.w32(eax.wrapping_add(0x2644), (edx));
                self.m.w32(eax.wrapping_add(0x2648), (ecx));
                self.m.w32(eax.wrapping_add(0x2654), (ebp));
                self.m.w32(eax.wrapping_add(0x264C), (ecx));
                self.m.w32(eax.wrapping_add(0x2650), (esi));
                self.m.w32(eax.wrapping_add(0x2704), (edx));
                self.m.w32(eax.wrapping_add(0x2658), (edx));
                self.m.w32(eax.wrapping_add(0x265C), (0x14));
                self.m.w32(eax.wrapping_add(0x2660), (ebx));
                self.m.w32(eax.wrapping_add(0x2664), (0x4B));
                self.m.w32(eax.wrapping_add(0x2668), (edx));
                self.m.w32(eax.wrapping_add(0x2670), (0x4E));
                self.m.w32(eax.wrapping_add(0x2674), (edx));
                self.m.w32(eax.wrapping_add(0x2678), (0x83));
                self.m.w32(eax.wrapping_add(0x267C), (edx));
                self.m.w32(eax.wrapping_add(0x2680), (ebx));
                self.m.w32(eax.wrapping_add(0x2684), (0x32));
                self.m.w32(eax.wrapping_add(0x2688), (ebx));
                self.m.w32(eax.wrapping_add(0x268C), (edx));
                self.m.w32(eax.wrapping_add(0x2690), (edx));
                self.m.w32(eax.wrapping_add(0x2694), (ebx));
                self.m.w32(eax.wrapping_add(0x26A0), (0x10042));
                self.m.w32(eax.wrapping_add(0x26A4), (edx));
                self.m.w32(eax.wrapping_add(0x26A8), (edx));
                self.m.w32(eax.wrapping_add(0x26AC), (edx));
                self.m.w32(eax.wrapping_add(0x26B0), (edx));
                self.m.w32(eax.wrapping_add(0x26B4), (ecx));
                self.m.w32(eax.wrapping_add(0x26C4), (0x71));
                self.m.w32(eax.wrapping_add(0x26BC), (0x1E));
                self.m.w32(eax.wrapping_add(0x26C0), (edx));
                self.m.w32(eax.wrapping_add(0x26C8), (8));
                self.m.w32(eax.wrapping_add(0x26CC), (edx));
                self.m.w32(eax.wrapping_add(0x26D0), (edx));
                self.m.w32(eax.wrapping_add(0x26D4), (edx));
                self.m.w32(eax.wrapping_add(0x26D8), (edx));
                self.m.w32(eax.wrapping_add(0x26DC), (edx));
                self.m.w32(eax.wrapping_add(0x26E0), (edx));
                self.m.w32(eax.wrapping_add(0x2700), (edx));
                edi = 0x1388;
                self.m.w32(eax.wrapping_add(0x262C), (edi));
                self.m.w32(eax.wrapping_add(0x2698), (edi));
                self.m.w32(eax.wrapping_add(0x269C), (edi));
                edi = self.m.r32(esp.wrapping_add(0x1C));
                self.m.w32(eax.wrapping_add(0x26B8), (edi));
                self.m.w32(eax.wrapping_add(0x29AC), (edx));
                self.m.w32(eax.wrapping_add(0x27EC), (edx));
                self.m.w32(eax.wrapping_add(0x27F0), (ebp));
                self.m.w32(eax.wrapping_add(0x27F4), (ebp));
                self.m.w32(eax.wrapping_add(0x27F8), (ebp));
                self.m.w32(eax.wrapping_add(0x27FC), (0x1388));
                self.m.w32(eax.wrapping_add(0x2800), (ebp));
                self.m.w32(eax.wrapping_add(0x2810), (ecx));
                self.m.w32(eax.wrapping_add(0x2814), (edx));
                self.m.w32(eax.wrapping_add(0x2818), (ebp));
                self.m.w32(eax.wrapping_add(0x281C), (0x30));
                self.m.w32(eax.wrapping_add(0x2820), (0x1388));
                self.m.w32(eax.wrapping_add(0x2824), (0x3C));
                self.m.w32(eax.wrapping_add(0x2828), (0xBB8));
                self.m.w32(eax.wrapping_add(0x282C), (0x14));
                self.m.w32(eax.wrapping_add(0x2830), (ebx));
                self.m.w32(eax.wrapping_add(0x2838), (edx));
                edi = 0x32;
                self.m.w32(eax.wrapping_add(0x29A8), (edi));
                self.m.w32(eax.wrapping_add(0x2834), (edi));
                self.m.w32(eax.wrapping_add(0x5A98), (edi));
                self.m.w32(eax.wrapping_add(0x5A9C), (ebx));
                self.m.w32(eax.wrapping_add(0x58DC), (edx));
                self.m.w32(eax.wrapping_add(0x58E0), (ebp));
                self.m.w32(eax.wrapping_add(0x58E4), (ebp));
                self.m.w32(eax.wrapping_add(0x58E8), (ebp));
                self.m.w32(eax.wrapping_add(0x58EC), (0x1388));
                self.m.w32(eax.wrapping_add(0x5900), (ecx));
                self.m.w32(eax.wrapping_add(0x5908), (ecx));
                self.m.w32(eax.wrapping_add(0x590C), (ecx));
                self.m.w32(eax.wrapping_add(0x5974), (ecx));
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                self.m.w32(eax.wrapping_add(0x591C), (edi));
                self.m.w32(eax.wrapping_add(0x5944), (edi));
                self.m.w32(eax.wrapping_add(0x5978), (ecx));
                self.m.w32(eax.wrapping_add(0x5910), (esi));
                self.m.w32(eax.wrapping_add(0x5918), (edx));
                self.m.w32(eax.wrapping_add(0x5920), (ebx));
                self.m.w32(eax.wrapping_add(0x5924), (0x4B));
                self.m.w32(eax.wrapping_add(0x5928), (edx));
                self.m.w32(eax.wrapping_add(0x5930), (0x4A));
                self.m.w32(eax.wrapping_add(0x5934), (edx));
                self.m.w32(eax.wrapping_add(0x5938), (0x83));
                self.m.w32(eax.wrapping_add(0x593C), (edx));
                self.m.w32(eax.wrapping_add(0x5940), (ebx));
                self.m.w32(eax.wrapping_add(0x5948), (ebx));
                self.m.w32(eax.wrapping_add(0x594C), (edx));
                self.m.w32(eax.wrapping_add(0x5950), (edx));
                self.m.w32(eax.wrapping_add(0x5954), (ebx));
                self.m.w32(eax.wrapping_add(0x5960), (edx));
                self.m.w32(eax.wrapping_add(0x5964), (edx));
                self.m.w32(eax.wrapping_add(0x5968), (edx));
                self.m.w32(eax.wrapping_add(0x596C), (edx));
                self.m.w32(eax.wrapping_add(0x5970), (edx));
                self.m.w32(eax.wrapping_add(0x5984), (0x71));
                self.m.w32(eax.wrapping_add(0x5980), (edx));
                self.m.w32(eax.wrapping_add(0x5988), (8));
                self.m.w32(eax.wrapping_add(0x598C), (edx));
                self.m.w32(eax.wrapping_add(0x5990), (edx));
                self.m.w32(eax.wrapping_add(0x5994), (edx));
                self.m.w32(eax.wrapping_add(0x5998), (edx));
                self.m.w32(eax.wrapping_add(0x599C), (edx));
                self.m.w32(eax.wrapping_add(0x59A0), (edx));
                self.m.w32(eax.wrapping_add(0x58F0), (ebp));
                self.m.w32(eax.wrapping_add(0x5904), (edx));
                self.m.w32(eax.wrapping_add(0x5914), (ebp));
                self.m.w32(eax.wrapping_add(0x59C4), (edx));
                self.m.w32(eax.wrapping_add(0x59C0), (ebp));
                self.m.w32(eax.wrapping_add(0x59C8), (3));
                self.m.w32(eax.wrapping_add(0x59CC), (0x28));
                self.m.w32(eax.wrapping_add(0x59D4), (edx));
                self.m.w32(eax.wrapping_add(0x59D8), (0x19));
                edi = 0x1388;
                self.m.w32(eax.wrapping_add(0x5958), (edi));
                self.m.w32(eax.wrapping_add(0x595C), (edi));
                ecx = 0x1E;
                self.m.w32(eax.wrapping_add(0x597C), (ecx));
                self.m.w32(eax.wrapping_add(0x59D0), (ecx));
                esi = eax.wrapping_add(0x5918);
                edi = eax.wrapping_add(0x59DC);
                ecx = 0x2A;
                { let n = ecx.wrapping_mul(4); if edi != esi && edi.wrapping_sub(esi) < n { while ecx != 0 { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); ecx -= 1; } } else { self.m.copy(edi, esi, n); esi = esi.wrapping_add(n); edi = edi.wrapping_add(n); ecx = 0; } }
                self.m.w32(eax.wrapping_add(0x59F4), (0x4B));
                self.m.w32(eax.wrapping_add(0x59FC), (0x84));
                self.m.w32(eax.wrapping_add(0x5A00), (edx));
                self.m.w32(eax.wrapping_add(0x5A04), (ebx));
                self.m.w32(eax.wrapping_add(0x5A1C), (edx));
                self.m.w32(eax.wrapping_add(0x5A20), (0x2328));
                self.m.w32(eax.wrapping_add(0x5A24), (edx));
                self.m.w32(eax.wrapping_add(0x59DC), (0x2187E));
                esi = 3;
                self.m.w32(eax.wrapping_add(0x59F0), (esi));
                edi = 5;
                self.m.w32(eax.wrapping_add(0x59F8), (edi));
                ecx = 0x32;
                self.m.w32(eax.wrapping_add(0x5A08), (ecx));
                self.m.w32(eax.wrapping_add(0x5C68), (0xA));
                self.m.w32(eax.wrapping_add(0x5C6C), (ebx));
                self.m.w32(eax.wrapping_add(0x5AAC), (edx));
                self.m.w32(eax.wrapping_add(0x5AB0), (edx));
                self.m.w32(eax.wrapping_add(0x5AB4), (ebp));
                self.m.w32(eax.wrapping_add(0x5AB8), (ebp));
                self.m.w32(eax.wrapping_add(0x5ABC), (edx));
                self.m.w32(eax.wrapping_add(0x5AC0), (ebp));
                self.m.w32(eax.wrapping_add(0x5AD0), (esi));
                self.m.w32(eax.wrapping_add(0x5AD4), (edx));
                self.m.w32(eax.wrapping_add(0x5AD8), (0x5A));
                self.m.w32(eax.wrapping_add(0x5ADC), (edi));
                self.m.w32(eax.wrapping_add(0x5B18), (ebp));
                self.m.w32(eax.wrapping_add(0x5AE0), (0x20));
                self.m.w32(eax.wrapping_add(0x5AE4), (ebx));
                self.m.w32(eax.wrapping_add(0x5AE8), (6));
                self.m.w32(eax.wrapping_add(0x5AF8), (edx));
                self.m.w32(eax.wrapping_add(0x5AF4), (edx));
                self.m.w32(eax.wrapping_add(0x5BA8), (edx));
                self.m.w32(eax.wrapping_add(0x5AFC), (edx));
                self.m.w32(eax.wrapping_add(0x5B00), (edx));
                self.m.w32(eax.wrapping_add(0x5B04), (ebx));
                self.m.w32(eax.wrapping_add(0x5B08), (ecx));
                self.m.w32(eax.wrapping_add(0x5B0C), (edx));
                self.m.w32(eax.wrapping_add(0x5B14), (0x40));
                self.m.w32(eax.wrapping_add(0x5B1C), (0x50));
                self.m.w32(eax.wrapping_add(0x5B20), (0x14));
                self.m.w32(eax.wrapping_add(0x5B24), (ecx));
                self.m.w32(eax.wrapping_add(0x5B28), (edx));
                self.m.w32(eax.wrapping_add(0x5B2C), (ebx));
                self.m.w32(eax.wrapping_add(0x5B30), (edx));
                self.m.w32(eax.wrapping_add(0x5B34), (edx));
                self.m.w32(eax.wrapping_add(0x5B38), (ebx));
                self.m.w32(eax.wrapping_add(0x5B3C), (edx));
                self.m.w32(eax.wrapping_add(0x5B40), (0x2328));
                self.m.w32(eax.wrapping_add(0x5B44), (edx));
                self.m.w32(eax.wrapping_add(0x5B48), (edx));
                self.m.w32(eax.wrapping_add(0x5B4C), (edx));
                self.m.w32(eax.wrapping_add(0x5B50), (edx));
                self.m.w32(eax.wrapping_add(0x5B54), (edx));
                self.m.w32(eax.wrapping_add(0x5B68), (edx));
                self.m.w32(eax.wrapping_add(0x5B5C), (0x40007E));
                self.m.w32(eax.wrapping_add(0x5B60), (ecx));
                self.m.w32(eax.wrapping_add(0x5B6C), (8));
                self.m.w32(eax.wrapping_add(0x5B70), (ecx));
                self.m.w32(eax.wrapping_add(0x5B74), (edx));
                self.m.w32(eax.wrapping_add(0x5B78), (ebx));
                self.m.w32(eax.wrapping_add(0x5B7C), (ecx));
                self.m.w32(eax.wrapping_add(0x5B80), (edx));
                self.m.w32(eax.wrapping_add(0x5BA4), (edx));
                esi = 2;
                self.m.w32(eax.wrapping_add(0x5AEC), (esi));
                self.m.w32(eax.wrapping_add(0x5AF0), (esi));
                self.m.w32(eax.wrapping_add(0x5B58), (esi));
                self.m.w32(eax.wrapping_add(0x5B84), (esi));
                edi = 0x1E;
                self.m.w32(eax.wrapping_add(0x5B64), (edi));
                self.m.w32(eax.wrapping_add(0x5C84), (ebp));
                self.m.w32(eax.wrapping_add(0x5C88), (ebp));
                self.m.w32(eax.wrapping_add(0x5C90), (ebp));
                ebp = 5;
                self.m.w32(eax.wrapping_add(0x5E38), (0xA));
                self.m.w32(eax.wrapping_add(0x5E3C), (ebx));
                self.m.w32(eax.wrapping_add(0x5C7C), (edx));
                self.m.w32(eax.wrapping_add(0x5C80), (edx));
                self.m.w32(eax.wrapping_add(0x5C8C), (edx));
                self.m.w32(eax.wrapping_add(0x5CA0), (3));
                self.m.w32(eax.wrapping_add(0x5CA4), (edx));
                self.m.w32(eax.wrapping_add(0x5CA8), (0x5B));
                self.m.w32(eax.wrapping_add(0x5CAC), (ebp));
                self.m.w32(eax.wrapping_add(0x5CB0), (0x20));
                self.m.w32(eax.wrapping_add(0x5CB4), (ebx));
                self.m.w32(eax.wrapping_add(0x5CB8), (0x34));
                self.m.w32(eax.wrapping_add(0x5CBC), (esi));
                self.m.w32(eax.wrapping_add(0x5CC8), (edx));
                self.m.w32(eax.wrapping_add(0x5CC0), (esi));
                self.m.w32(eax.wrapping_add(0x5CC4), (edx));
                self.m.w32(eax.wrapping_add(0x5D78), (edx));
                self.m.w32(eax.wrapping_add(0x5CCC), (edx));
                self.m.w32(eax.wrapping_add(0x5CD0), (edx));
                self.m.w32(eax.wrapping_add(0x5CD4), (ebx));
                self.m.w32(eax.wrapping_add(0x5CD8), (edi));
                self.m.w32(eax.wrapping_add(0x5CDC), (edx));
                self.m.w32(eax.wrapping_add(0x5CE4), (0x3F));
                self.m.w32(eax.wrapping_add(0x5CE8), (6));
                self.m.w32(eax.wrapping_add(0x5CEC), (0x83));
                self.m.w32(eax.wrapping_add(0x5CF0), (edx));
                self.m.w32(eax.wrapping_add(0x5CF4), (ebx));
                self.m.w32(eax.wrapping_add(0x5CF8), (ecx));
                self.m.w32(eax.wrapping_add(0x5CFC), (ebx));
                self.m.w32(eax.wrapping_add(0x5D00), (edx));
                self.m.w32(eax.wrapping_add(0x5D04), (edx));
                self.m.w32(eax.wrapping_add(0x5D08), (ebx));
                self.m.w32(eax.wrapping_add(0x5D34), (edi));
                self.m.w32(eax.wrapping_add(0x5D4C), (edi));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(eax.wrapping_add(0x5D28), (esi));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(eax.wrapping_add(0x5D54), (ebp));
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(eax.wrapping_add(0x5D48), (ebx));
                self.m.w32(eax.wrapping_add(0x5D0C), (edx));
                self.m.w32(eax.wrapping_add(0x5D10), (0x2328));
                self.m.w32(eax.wrapping_add(0x5D14), (edx));
                self.m.w32(eax.wrapping_add(0x5D18), (edx));
                self.m.w32(eax.wrapping_add(0x5D1C), (edx));
                self.m.w32(eax.wrapping_add(0x5D20), (edx));
                self.m.w32(eax.wrapping_add(0x5D24), (edx));
                self.m.w32(eax.wrapping_add(0x5D38), (edx));
                self.m.w32(eax.wrapping_add(0x5D2C), (0x40007E));
                self.m.w32(eax.wrapping_add(0x5D30), (0x46));
                self.m.w32(eax.wrapping_add(0x5D3C), (8));
                self.m.w32(eax.wrapping_add(0x5D40), (ecx));
                self.m.w32(eax.wrapping_add(0x5D44), (edx));
                self.m.w32(eax.wrapping_add(0x5D50), (edx));
                self.m.w32(eax.wrapping_add(0x5D74), (edx));
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 8;
                esp = esp.wrapping_add(8);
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
