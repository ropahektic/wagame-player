//! Part of wagen.rs (generated: do not edit).

use crate::wa::call::Regs;
use crate::wa::{Gap, Wa};

impl Wa {
    /// WA 0x46a660 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_46a660(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x46A660, 0);
        let mut pc = 0x46A660u32;
        loop {
            match pc {
            0x46A660 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((self.m.r8(ecx.wrapping_add(0x748)) as u32)) & 0xFF); fl_b = (((eax & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x46A671; continue; }
                pc = 0x46A66A;
                continue;
            }
            0x46A66A => {
                eax = (((self.m.r8(ecx.wrapping_add(0x6BC)) as u32) as u8 as i8 as i32) as u32);
                pc = 0x46A671;
                continue;
            }
            0x46A671 => {
                fl_a = (((self.m.r8(ecx.wrapping_add(0x14C3)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x46A683; continue; }
                pc = 0x46A67A;
                continue;
            }
            0x46A67A => {
                edx = (((self.m.r8(ecx.wrapping_add(0x1437)) as u32) as u8 as i8 as i32) as u32);
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                pc = 0x46A683;
                continue;
            }
            0x46A683 => {
                fl_a = (((self.m.r8(ecx.wrapping_add(0x223E)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x46A695; continue; }
                pc = 0x46A68C;
                continue;
            }
            0x46A68C => {
                edx = (((self.m.r8(ecx.wrapping_add(0x21B2)) as u32) as u8 as i8 as i32) as u32);
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                pc = 0x46A695;
                continue;
            }
            0x46A695 => {
                fl_a = (((self.m.r8(ecx.wrapping_add(0x2FB9)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x46A6A7; continue; }
                pc = 0x46A69E;
                continue;
            }
            0x46A69E => {
                edx = (((self.m.r8(ecx.wrapping_add(0x2F2D)) as u32) as u8 as i8 as i32) as u32);
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                pc = 0x46A6A7;
                continue;
            }
            0x46A6A7 => {
                fl_a = (((self.m.r8(ecx.wrapping_add(0x3D34)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x46A6B9; continue; }
                pc = 0x46A6B0;
                continue;
            }
            0x46A6B0 => {
                edx = (((self.m.r8(ecx.wrapping_add(0x3CA8)) as u32) as u8 as i8 as i32) as u32);
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                pc = 0x46A6B9;
                continue;
            }
            0x46A6B9 => {
                fl_a = (((self.m.r8(ecx.wrapping_add(0x4AAF)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x46A6CB; continue; }
                pc = 0x46A6C2;
                continue;
            }
            0x46A6C2 => {
                ecx = (((self.m.r8(ecx.wrapping_add(0x4A23)) as u32) as u8 as i8 as i32) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                pc = 0x46A6CB;
                continue;
            }
            0x46A6CB => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x46b190 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_46b190(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x46B190, 0);
        let mut pc = 0x46B190u32;
        loop {
            match pc {
            0x46B190 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                fl_a = esp; fl_b = 0x3C;
                esp = esp.wrapping_sub(0x3C);
                fl_a = self.m.r32(0x88E3A8); fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == fl_b { pc = 0x46B31E; continue; }
                pc = 0x46B1A9;
                continue;
            }
            0x46B1A9 => {
                edi = self.m.r32(ebp.wrapping_add(8));
                eax = self.m.r32(edi.wrapping_add(0x20));
                esi = self.m.r32(0x61A634);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x46B1B8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x46B1B8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x46B190, 0x46B1B8);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x46B1BE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c353f(&mut r) { self.gen_bt.push(0x46B1BE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x46B190, 0x46B1BE);
                edx = self.m.r32(eax.wrapping_add(0x20));
                ecx = esp.wrapping_add(0x38);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A608);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x46B1CD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x46B1CD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x46B190, 0x46B1CD);
                fl_a = self.m.r32(esp.wrapping_add(0x40)); fl_b = 0x280;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x46B31E; continue; }
                pc = 0x46B1DB;
                continue;
            }
            0x46B1DB => {
                ecx = self.m.r32(edi.wrapping_add(0x20));
                eax = esp.wrapping_add(0x18);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A620);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x46B1EA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x46B1EA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x46B190, 0x46B1EA);
                edx = self.m.r32(edi.wrapping_add(0x20));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x46B1F0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x46B1F0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x46B190, 0x46B1F0);
                ebx = eax;
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x1C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A588);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x46B202);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x46B202); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x46B190, 0x46B202);
                edx = self.m.r32(esp.wrapping_add(0x18));
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x46B2CC; continue; }
                pc = 0x46B20E;
                continue;
            }
            0x46B20E => {
                ecx = self.m.r32(edi.wrapping_add(0x20));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x14), (edx));
                let tgt = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x46B218);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x46B218); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x46B190, 0x46B218);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x46B21E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c353f(&mut r) { self.gen_bt.push(0x46B21E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x46B190, 0x46B21E);
                eax = self.m.r32(eax.wrapping_add(0x20));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x24), (eax));
                let tgt = self.m.r32(0x61A57C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x46B232);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x46B232); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x46B190, 0x46B232);
                esi = eax;
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x46B2B2; continue; }
                pc = 0x46B238;
                continue;
            }
            0x46B238 => {
                fl_a = esi; fl_b = self.m.r32(edi.wrapping_add(0x20));
                if fl_a == fl_b { pc = 0x46B29C; continue; }
                pc = 0x46B23D;
                continue;
            }
            0x46B23D => {
                edx = esp.wrapping_add(0x28);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A620);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x46B249);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x46B249); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x46B190, 0x46B249);
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x2C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A588);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x46B259);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x46B259); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x46B190, 0x46B259);
                eax = self.m.r32(esp.wrapping_add(0x2C));
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                fl_a = eax; fl_b = ecx;
                edi = self.m.r32(esp.wrapping_add(0x24));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x46B26D; continue; }
                pc = 0x46B269;
                continue;
            }
            0x46B269 => {
                fl_a = eax; fl_b = edi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x46B281; continue; }
                pc = 0x46B26D;
                continue;
            }
            0x46B26D => {
                edx = self.m.r32(esp.wrapping_add(0x34));
                fl_a = edx; fl_b = ecx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x46B279; continue; }
                pc = 0x46B275;
                continue;
            }
            0x46B275 => {
                fl_a = edx; fl_b = edi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x46B281; continue; }
                pc = 0x46B279;
                continue;
            }
            0x46B279 => {
                fl_a = eax; fl_b = ecx;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x46B299; continue; }
                pc = 0x46B27D;
                continue;
            }
            0x46B27D => {
                fl_a = edx; fl_b = edi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x46B299; continue; }
                pc = 0x46B281;
                continue;
            }
            0x46B281 => {
                eax = self.m.r32(esp.wrapping_add(0x28));
                ecx = self.m.r32(esp.wrapping_add(0x20));
                fl_a = eax; fl_b = ecx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x46B299; continue; }
                pc = 0x46B28D;
                continue;
            }
            0x46B28D => {
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = eax;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x46B299; continue; }
                pc = 0x46B295;
                continue;
            }
            0x46B295 => {
                self.m.w32(esp.wrapping_add(0x10), (eax));
                pc = 0x46B299;
                continue;
            }
            0x46B299 => {
                edi = self.m.r32(ebp.wrapping_add(8));
                pc = 0x46B29C;
                continue;
            }
            0x46B29C => {
                ecx = self.m.r32(esp.wrapping_add(0x14));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A57C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x46B2AC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x46B2AC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x46B190, 0x46B2AC);
                esi = eax;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x46B238; continue; }
                pc = 0x46B2B2;
                continue;
            }
            0x46B2B2 => {
                esi = self.m.r32(esp.wrapping_add(0x20));
                eax = self.m.r32(esp.wrapping_add(0x10));
                edx = self.m.r32(esp.wrapping_add(0x18));
                let addo = eax;
                esi = esi.wrapping_add(eax);
                fl_a = esi; fl_b = addo;
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                self.m.w32(esp.wrapping_add(0x20), (esi));
                self.m.w32(esp.wrapping_add(0x18), (edx));
                pc = 0x46B2D0;
                continue;
            }
            0x46B2CC => {
                esi = self.m.r32(esp.wrapping_add(0x20));
                pc = 0x46B2D0;
                continue;
            }
            0x46B2D0 => {
                eax = self.m.r32(esp.wrapping_add(0x44));
                fl_a = eax; fl_b = 0x1E0;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x46B2E0; continue; }
                pc = 0x46B2DB;
                continue;
            }
            0x46B2DB => {
                eax = 0x1E0;
                pc = 0x46B2E0;
                continue;
            }
            0x46B2E0 => {
                ecx = eax.wrapping_sub(1);
                eax = self.m.r32(esp.wrapping_add(0x24));
                fl_a = eax; fl_b = ecx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x46B2F5; continue; }
                pc = 0x46B2EB;
                continue;
            }
            0x46B2EB => {
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                fl_a = self.m.r32(esp.wrapping_add(0x1C)); fl_b = ecx;
                { let v = (self.m.r32(esp.wrapping_add(0x1C)).wrapping_sub(ecx)); self.m.w32(esp.wrapping_add(0x1C), v); }
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                pc = 0x46B2F7;
                continue;
            }
            0x46B2F5 => {
                eax = ecx;
                pc = 0x46B2F7;
                continue;
            }
            0x46B2F7 => {
                ecx = self.m.r32(esp.wrapping_add(0x40));
                fl_a = esi; fl_b = ecx;
                self.m.w32(esp.wrapping_add(0x24), (eax));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x46B309; continue; }
                pc = 0x46B303;
                continue;
            }
            0x46B303 => {
                esi = ecx;
                self.m.w32(esp.wrapping_add(0x20), (esi));
                pc = 0x46B309;
                continue;
            }
            0x46B309 => {
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x46B31E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c6400(&mut r) { self.gen_bt.push(0x46B31E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x46B190, 0x46B31E);
                pc = 0x46B31E;
                continue;
            }
            0x46B31E => {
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

    /// WA 0x46b330 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_46b330(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x46B330, 0);
        let mut pc = 0x46B330u32;
        loop {
            match pc {
            0x46B330 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60AE78; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = edi; fl_b = self.m.r32(0x88E474);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                if fl_a == fl_b { pc = 0x46B3DA; continue; }
                pc = 0x46B356;
                continue;
            }
            0x46B356 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x46B35C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_46b190(&mut r) { self.gen_bt.push(0x46B35C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x46B330, 0x46B35C);
                ebx = esi.wrapping_add(0x10C);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x46B36A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4a39f0(&mut r) { self.gen_bt.push(0x46B36A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x46B330, 0x46B36A);
                eax = self.m.r32(esi.wrapping_add(0x20));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A578);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x46B374);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x46B374); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x46B330, 0x46B374);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x46B380; continue; }
                pc = 0x46B378;
                continue;
            }
            0x46B378 => {
                eax = self.m.r32(ebx);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x46B380);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_425880(&mut r) { self.gen_bt.push(0x46B380); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x46B330, 0x46B380);
                pc = 0x46B380;
                continue;
            }
            0x46B380 => {
                { let v = 0x6512A8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0xC);
                self.m.w32(0x88E474, (edi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x46B394);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4019f0(&mut r) { self.gen_bt.push(0x46B394); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x46B330, 0x46B394);
                ecx = esp.wrapping_add(8);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0x8728C8;
                self.m.w32(esp.wrapping_add(0x18), (0));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x46B3AB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_401d20(&mut r) { self.gen_bt.push(0x46B3AB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x46B330, 0x46B3AB);
                self.m.w32(esp.wrapping_add(0x14), (0xFFFFFFFF));
                eax = self.m.r32(esp.wrapping_add(8));
                let addo = 0xFFFFFFF0;
                eax = eax.wrapping_add(0xFFFFFFF0);
                fl_a = eax; fl_b = addo;
                edx = eax.wrapping_add(0xC);
                ecx = ecx | 0xFFFFFFFF;
                fl_a = ecx; fl_b = 0;
                { let t = self.m.r32(edx); let n = t.wrapping_add(ecx);
                self.m.w32(edx, (n));
                ecx = t;
                fl_a = n; fl_b = 0; }
                ecx = ecx.wrapping_sub(1);
                fl_a = ecx; fl_b = 0;
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) > 0 { pc = 0x46B3D3; continue; }
                pc = 0x46B3C9;
                continue;
            }
            0x46B3C9 => {
                ecx = self.m.r32(eax);
                edx = self.m.r32(ecx);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(4));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x46B3D3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x46B3D3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x46B330, 0x46B3D3);
                pc = 0x46B3D3;
                continue;
            }
            0x46B3D3 => {
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x46B3DA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_401e00(&mut r) { self.gen_bt.push(0x46B3DA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x46B330, 0x46B3DA);
                pc = 0x46B3DA;
                continue;
            }
            0x46B3DA => {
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

}
