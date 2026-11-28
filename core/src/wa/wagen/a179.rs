//! Part of wagen.rs (generated: do not edit).

use crate::wa::call::Regs;
use crate::wa::{Gap, Wa};

impl Wa {
    /// WA 0x5e40b0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5e40b0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5E40B0, 0);
        let mut pc = 0x5E40B0u32;
        loop {
            match pc {
            0x5E40B0 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(8));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E40BC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d7273(&mut r) { self.gen_bt.push(0x5E40BC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E40B0, 0x5E40BC);
                fl_a = eax; fl_b = 0xFFFFFFFF;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a == fl_b { pc = 0x5E410F; continue; }
                pc = 0x5E40C2;
                continue;
            }
            0x5E40C2 => {
                fl_a = esi; fl_b = 1;
                eax = self.m.r32(0x8C3000);
                if fl_a != fl_b { pc = 0x5E40D2; continue; }
                pc = 0x5E40CC;
                continue;
            }
            0x5E40CC => {
                fl_a = (((self.m.r8(eax.wrapping_add(0x74)) as u32) & 1) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5E40DD; continue; }
                pc = 0x5E40D2;
                continue;
            }
            0x5E40D2 => {
                fl_a = esi; fl_b = 2;
                if fl_a != fl_b { pc = 0x5E40F3; continue; }
                pc = 0x5E40D7;
                continue;
            }
            0x5E40D7 => {
                fl_a = (((self.m.r8(eax.wrapping_add(0x3C)) as u32) & 1) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5E40F3; continue; }
                pc = 0x5E40DD;
                continue;
            }
            0x5E40DD => {
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E40E4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d7273(&mut r) { self.gen_bt.push(0x5E40E4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E40B0, 0x5E40E4);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E40ED);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d7273(&mut r) { self.gen_bt.push(0x5E40ED); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E40B0, 0x5E40ED);
                fl_a = eax; fl_b = edi;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a == fl_b { pc = 0x5E410F; continue; }
                pc = 0x5E40F3;
                continue;
            }
            0x5E40F3 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E40F9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d7273(&mut r) { self.gen_bt.push(0x5E40F9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E40B0, 0x5E40F9);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A378);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E4101);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5E4101); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E40B0, 0x5E4101);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5E410F; continue; }
                pc = 0x5E4105;
                continue;
            }
            0x5E4105 => {
                let tgt = self.m.r32(0x61A3DC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E410B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5E410B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E40B0, 0x5E410B);
                edi = eax;
                pc = 0x5E4111;
                continue;
            }
            0x5E410F => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5E4111;
                continue;
            }
            0x5E4111 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E4117);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d71f2(&mut r) { self.gen_bt.push(0x5E4117); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E40B0, 0x5E4117);
                eax = esi;
                esi = esi & 0x1F;
                fl_a = esi; fl_b = 0;
                esi = esi.wrapping_mul(0x38);
                fl_c = (((eax as i32) >> (5 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (5 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = edi & edi; fl_b = 0;
                eax = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x8C3000));
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w8(eax.wrapping_add(esi.wrapping_mul(1)).wrapping_add(4), (0) as u8);
                if fl_a == 0 { pc = 0x5E413F; continue; }
                pc = 0x5E4133;
                continue;
            }
            0x5E4133 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E4139);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b45(&mut r) { self.gen_bt.push(0x5E4139); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E40B0, 0x5E4139);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x5E4141;
                continue;
            }
            0x5E413F => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5E4141;
                continue;
            }
            0x5E4141 => {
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

    /// WA 0x5e4a9c (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5e4a9c(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5E4A9C, 0);
        let mut pc = 0x5E4A9Cu32;
        loop {
            match pc {
            0x5E4A9C => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                fl_a = esp; fl_b = 0x1C;
                esp = esp.wrapping_sub(0x1C);
                edx = self.m.r32(ebp.wrapping_add(0x10));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ebp.wrapping_add(8));
                { let v = 0xFFFFFFFE; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                fl_a = esi; fl_b = eax;
                self.m.w32(ebp.wrapping_sub(0x14), (eax));
                self.m.w32(ebp.wrapping_sub(0x1C), (edx));
                if fl_a != fl_b { pc = 0x5E4AD1; continue; }
                pc = 0x5E4AB6;
                continue;
            }
            0x5E4AB6 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E4ABB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b32(&mut r) { self.gen_bt.push(0x5E4ABB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E4A9C, 0x5E4ABB);
                { let v = (self.m.r32(eax) & 0); self.m.w32(eax, v); }
                fl_a = self.m.r32(eax); fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E4AC3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5E4AC3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E4A9C, 0x5E4AC3);
                self.m.w32(eax, (9));
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x5E505A;
                continue;
            }
            0x5E4AD1 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi; fl_b = ebx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5E4AE0; continue; }
                pc = 0x5E4AD8;
                continue;
            }
            0x5E4AD8 => {
                fl_a = esi; fl_b = self.m.r32(0x8C2FFC);
                if fl_a < fl_b { pc = 0x5E4B07; continue; }
                pc = 0x5E4AE0;
                continue;
            }
            0x5E4AE0 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E4AE5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b32(&mut r) { self.gen_bt.push(0x5E4AE5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E4A9C, 0x5E4AE5);
                self.m.w32(eax, (ebx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E4AEC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5E4AEC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E4A9C, 0x5E4AEC);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(eax, (9));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E4AFC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1150(&mut r) { self.gen_bt.push(0x5E4AFC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E4A9C, 0x5E4AFC);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x5E5059;
                continue;
            }
            0x5E4B07 => {
                eax = esi;
                esi = esi & 0x1F;
                fl_a = esi; fl_b = 0;
                esi = esi.wrapping_mul(0x38);
                fl_c = (((eax as i32) >> (5 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (5 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax.wrapping_mul(4).wrapping_add(0x8C3000);
                eax = self.m.r32(edi);
                let addo = esi;
                eax = eax.wrapping_add(esi);
                fl_a = eax; fl_b = addo;
                ecx = (ecx & !0xFF) | (((self.m.r8(eax.wrapping_add(4)) as u32)) & 0xFF);
                fl_a = (((ecx & 0xFF) & 1) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5E4B3A; continue; }
                pc = 0x5E4B26;
                continue;
            }
            0x5E4B26 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E4B2B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b32(&mut r) { self.gen_bt.push(0x5E4B2B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E4A9C, 0x5E4B2B);
                self.m.w32(eax, (ebx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E4B32);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5E4B32); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E4A9C, 0x5E4B32);
                self.m.w32(eax, (9));
                pc = 0x5E4BA4;
                continue;
            }
            0x5E4B3A => {
                fl_a = edx; fl_b = 0x7FFFFFFF;
                if fl_a > fl_b { pc = 0x5E4B92; continue; }
                pc = 0x5E4B42;
                continue;
            }
            0x5E4B42 => {
                fl_a = edx; fl_b = ebx;
                self.m.w32(ebp.wrapping_sub(0x10), (ebx));
                if fl_a == fl_b { pc = 0x5E5056; continue; }
                pc = 0x5E4B4D;
                continue;
            }
            0x5E4B4D => {
                fl_a = (((ecx & 0xFF) & 2) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5E5056; continue; }
                pc = 0x5E4B56;
                continue;
            }
            0x5E4B56 => {
                fl_a = self.m.r32(ebp.wrapping_add(0xC)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x5E4B92; continue; }
                pc = 0x5E4B5B;
                continue;
            }
            0x5E4B5B => {
                eax = (eax & !0xFF) | (((self.m.r8(eax.wrapping_add(0x24)) as u32)) & 0xFF);
                let addo = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF).wrapping_add((eax & 0xFF))) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = addo;
                fl_c = ((((eax & 0xFF) as u8 as i8 as i32) >> (1 - 1)) as u32) & 1;
                eax = (eax & !0xFF) | ((((((eax & 0xFF) as u8 as i8 as i32) >> (1 & 31)) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(ebp.wrapping_sub(2), ((eax & 0xFF)) as u8);
                eax = (((eax & 0xFF) as u8 as i8 as i32) as u32);
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a == 0 { pc = 0x5E4B8A; continue; }
                pc = 0x5E4B6E;
                continue;
            }
            0x5E4B6E => {
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5E4B7F; continue; }
                pc = 0x5E4B71;
                continue;
            }
            0x5E4B71 => {
                eax = edx;
                eax = !eax;
                fl_a = (((eax & 0xFF) & 1) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5E4B92; continue; }
                pc = 0x5E4B79;
                continue;
            }
            0x5E4B79 => {
                edx = edx & 0xFFFFFFFE;
                fl_a = edx; fl_b = 0;
                self.m.w32(ebp.wrapping_add(0x10), (edx));
                pc = 0x5E4B7F;
                continue;
            }
            0x5E4B7F => {
                eax = self.m.r32(ebp.wrapping_add(0xC));
                self.m.w32(ebp.wrapping_sub(0xC), (eax));
                pc = 0x5E4C0B;
                continue;
            }
            0x5E4B8A => {
                eax = edx;
                eax = !eax;
                fl_a = (((eax & 0xFF) & 1) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5E4BB3; continue; }
                pc = 0x5E4B92;
                continue;
            }
            0x5E4B92 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E4B97);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b32(&mut r) { self.gen_bt.push(0x5E4B97); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E4A9C, 0x5E4B97);
                self.m.w32(eax, (ebx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E4B9E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5E4B9E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E4A9C, 0x5E4B9E);
                self.m.w32(eax, (0x16));
                pc = 0x5E4BA4;
                continue;
            }
            0x5E4BA4 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E4BAE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1150(&mut r) { self.gen_bt.push(0x5E4BAE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E4A9C, 0x5E4BAE);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                pc = 0x5E4BE7;
                continue;
            }
            0x5E4BB3 => {
                eax = edx;
                fl_c = (eax >> (1 - 1)) & 1;
                eax = (eax >> (1 & 31));
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = ecx;
                self.m.w32(ebp.wrapping_add(0x10), (ecx));
                if fl_a < fl_b { pc = 0x5E4BC1; continue; }
                pc = 0x5E4BBE;
                continue;
            }
            0x5E4BBE => {
                self.m.w32(ebp.wrapping_add(0x10), (eax));
                pc = 0x5E4BC1;
                continue;
            }
            0x5E4BC1 => {
                { let v = self.m.r32(ebp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E4BC9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e032d(&mut r) { self.gen_bt.push(0x5E4BC9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E4A9C, 0x5E4BC9);
                fl_a = eax; fl_b = ebx;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ebp.wrapping_sub(0xC), (eax));
                if fl_a != fl_b { pc = 0x5E4BEF; continue; }
                pc = 0x5E4BD1;
                continue;
            }
            0x5E4BD1 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E4BD6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5E4BD6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E4A9C, 0x5E4BD6);
                self.m.w32(eax, (0xC));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E4BE1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b32(&mut r) { self.gen_bt.push(0x5E4BE1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E4A9C, 0x5E4BE1);
                self.m.w32(eax, (8));
                pc = 0x5E4BE7;
                continue;
            }
            0x5E4BE7 => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x5E5058;
                continue;
            }
            0x5E4BEF => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E4BFB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e53b4(&mut r) { self.gen_bt.push(0x5E4BFB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E4A9C, 0x5E4BFB);
                ecx = self.m.r32(edi);
                self.m.w32(esi.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x28), (eax));
                eax = self.m.r32(ebp.wrapping_sub(0xC));
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                self.m.w32(esi.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x2C), (edx));
                pc = 0x5E4C0B;
                continue;
            }
            0x5E4C0B => {
                ecx = self.m.r32(edi);
                let addo = esi;
                ecx = ecx.wrapping_add(esi);
                fl_a = ecx; fl_b = addo;
                fl_a = (((self.m.r8(ecx.wrapping_add(4)) as u32) & 0x48) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5E4C89; continue; }
                pc = 0x5E4C15;
                continue;
            }
            0x5E4C15 => {
                ecx = (ecx & !0xFF) | (((self.m.r8(ecx.wrapping_add(5)) as u32)) & 0xFF);
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = ((0xA) & 0xFF);
                if fl_a == fl_b { pc = 0x5E4C89; continue; }
                pc = 0x5E4C1D;
                continue;
            }
            0x5E4C1D => {
                fl_a = self.m.r32(ebp.wrapping_add(0x10)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x5E4C89; continue; }
                pc = 0x5E4C22;
                continue;
            }
            0x5E4C22 => {
                self.m.w8(eax, ((ecx & 0xFF)) as u8);
                ecx = self.m.r32(edi);
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                { let v = (self.m.r32(ebp.wrapping_add(0x10)).wrapping_sub(1)); self.m.w32(ebp.wrapping_add(0x10), v); }
                fl_a = self.m.r32(ebp.wrapping_add(0x10)); fl_b = 0;
                fl_a = (((self.m.r8(ebp.wrapping_sub(2)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                self.m.w32(ebp.wrapping_sub(0x10), (1));
                self.m.w8(esi.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(5), (0xA) as u8);
                if fl_a == fl_b { pc = 0x5E4C89; continue; }
                pc = 0x5E4C3B;
                continue;
            }
            0x5E4C3B => {
                ecx = self.m.r32(edi);
                ecx = (ecx & !0xFF) | (((self.m.r8(esi.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x25)) as u32)) & 0xFF);
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = ((0xA) & 0xFF);
                if fl_a == fl_b { pc = 0x5E4C89; continue; }
                pc = 0x5E4C46;
                continue;
            }
            0x5E4C46 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x10)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x5E4C89; continue; }
                pc = 0x5E4C4B;
                continue;
            }
            0x5E4C4B => {
                self.m.w8(eax, ((ecx & 0xFF)) as u8);
                ecx = self.m.r32(edi);
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                { let v = (self.m.r32(ebp.wrapping_add(0x10)).wrapping_sub(1)); self.m.w32(ebp.wrapping_add(0x10), v); }
                fl_a = self.m.r32(ebp.wrapping_add(0x10)); fl_b = 0;
                fl_a = (((self.m.r8(ebp.wrapping_sub(2)) as u32)) & 0xFF); fl_b = ((1) & 0xFF);
                self.m.w32(ebp.wrapping_sub(0x10), (2));
                self.m.w8(esi.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x25), (0xA) as u8);
                if fl_a != fl_b { pc = 0x5E4C89; continue; }
                pc = 0x5E4C65;
                continue;
            }
            0x5E4C65 => {
                ecx = self.m.r32(edi);
                ecx = (ecx & !0xFF) | (((self.m.r8(esi.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x26)) as u32)) & 0xFF);
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = ((0xA) & 0xFF);
                if fl_a == fl_b { pc = 0x5E4C89; continue; }
                pc = 0x5E4C70;
                continue;
            }
            0x5E4C70 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x10)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x5E4C89; continue; }
                pc = 0x5E4C75;
                continue;
            }
            0x5E4C75 => {
                self.m.w8(eax, ((ecx & 0xFF)) as u8);
                ecx = self.m.r32(edi);
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                { let v = (self.m.r32(ebp.wrapping_add(0x10)).wrapping_sub(1)); self.m.w32(ebp.wrapping_add(0x10), v); }
                fl_a = self.m.r32(ebp.wrapping_add(0x10)); fl_b = 0;
                self.m.w32(ebp.wrapping_sub(0x10), (3));
                self.m.w8(esi.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x26), (0xA) as u8);
                pc = 0x5E4C89;
                continue;
            }
            0x5E4C89 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp.wrapping_sub(0x18);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edi);
                { let v = self.m.r32(esi.wrapping_add(eax.wrapping_mul(1))); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A37C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E4C9D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5E4C9D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E4A9C, 0x5E4C9D);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5E5021; continue; }
                pc = 0x5E4CA5;
                continue;
            }
            0x5E4CA5 => {
                ecx = self.m.r32(ebp.wrapping_sub(0x18));
                fl_a = ecx; fl_b = ebx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5E5021; continue; }
                pc = 0x5E4CB0;
                continue;
            }
            0x5E4CB0 => {
                fl_a = ecx; fl_b = self.m.r32(ebp.wrapping_add(0x10));
                if fl_a > fl_b { pc = 0x5E5021; continue; }
                pc = 0x5E4CB9;
                continue;
            }
            0x5E4CB9 => {
                eax = self.m.r32(edi);
                let addo = ecx;
                { let v = (self.m.r32(ebp.wrapping_sub(0x10)).wrapping_add(ecx)); self.m.w32(ebp.wrapping_sub(0x10), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x10)); fl_b = addo;
                eax = esi.wrapping_add(eax.wrapping_mul(1)).wrapping_add(4);
                fl_a = (((self.m.r8(eax) as u32) & 0x80) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5E4EB1; continue; }
                pc = 0x5E4CCB;
                continue;
            }
            0x5E4CCB => {
                fl_a = (((self.m.r8(ebp.wrapping_sub(2)) as u32)) & 0xFF); fl_b = ((2) & 0xFF);
                if fl_a == fl_b { pc = 0x5E4EEB; continue; }
                pc = 0x5E4CD5;
                continue;
            }
            0x5E4CD5 => {
                fl_a = ecx; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5E4CE6; continue; }
                pc = 0x5E4CD9;
                continue;
            }
            0x5E4CD9 => {
                ecx = self.m.r32(ebp.wrapping_sub(0xC));
                fl_a = (((self.m.r8(ecx) as u32)) & 0xFF); fl_b = ((0xA) & 0xFF);
                if fl_a != fl_b { pc = 0x5E4CE6; continue; }
                pc = 0x5E4CE1;
                continue;
            }
            0x5E4CE1 => {
                { let v = ((self.m.r8(eax) as u32) | 4) as u8; self.m.w8(eax, v); }
                fl_a = (((self.m.r8(eax) as u32)) & 0xFF); fl_b = 0;
                pc = 0x5E4CE9;
                continue;
            }
            0x5E4CE6 => {
                { let v = ((self.m.r8(eax) as u32) & 0xFB) as u8; self.m.w8(eax, v); }
                fl_a = (((self.m.r8(eax) as u32)) & 0xFF); fl_b = 0;
                pc = 0x5E4CE9;
                continue;
            }
            0x5E4CE9 => {
                ebx = self.m.r32(ebp.wrapping_sub(0xC));
                eax = self.m.r32(ebp.wrapping_sub(0x10));
                let addo = ebx;
                eax = eax.wrapping_add(ebx);
                fl_a = eax; fl_b = addo;
                fl_a = ebx; fl_b = eax;
                self.m.w32(ebp.wrapping_add(0x10), (ebx));
                self.m.w32(ebp.wrapping_sub(0x10), (eax));
                if fl_a >= fl_b { pc = 0x5E4DCF; continue; }
                pc = 0x5E4CFF;
                continue;
            }
            0x5E4CFF => {
                ecx = self.m.r32(ebp.wrapping_add(0x10));
                eax = (eax & !0xFF) | (((self.m.r8(ecx) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((0x1A) & 0xFF);
                if fl_a == fl_b { pc = 0x5E4DBA; continue; }
                pc = 0x5E4D0C;
                continue;
            }
            0x5E4D0C => {
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((0xD) & 0xFF);
                if fl_a == fl_b { pc = 0x5E4D1C; continue; }
                pc = 0x5E4D10;
                continue;
            }
            0x5E4D10 => {
                self.m.w8(ebx, ((eax & 0xFF)) as u8);
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = 0;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = 0;
                self.m.w32(ebp.wrapping_add(0x10), (ecx));
                pc = 0x5E4DAC;
                continue;
            }
            0x5E4D1C => {
                eax = self.m.r32(ebp.wrapping_sub(0x10));
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                fl_a = ecx; fl_b = eax;
                if fl_a >= fl_b { pc = 0x5E4D3B; continue; }
                pc = 0x5E4D24;
                continue;
            }
            0x5E4D24 => {
                eax = ecx.wrapping_add(1);
                fl_a = (((self.m.r8(eax) as u32)) & 0xFF); fl_b = ((0xA) & 0xFF);
                if fl_a != fl_b { pc = 0x5E4D36; continue; }
                pc = 0x5E4D2C;
                continue;
            }
            0x5E4D2C => {
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = 0;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = 0;
                self.m.w32(ebp.wrapping_add(0x10), (ecx));
                pc = 0x5E4D31;
                continue;
            }
            0x5E4D31 => {
                self.m.w8(ebx, (0xA) as u8);
                pc = 0x5E4DAB;
                continue;
            }
            0x5E4D36 => {
                self.m.w32(ebp.wrapping_add(0x10), (eax));
                pc = 0x5E4DA8;
                continue;
            }
            0x5E4D3B => {
                { let v = (self.m.r32(ebp.wrapping_add(0x10)).wrapping_add(1)); self.m.w32(ebp.wrapping_add(0x10), v); }
                fl_a = self.m.r32(ebp.wrapping_add(0x10)); fl_b = 0;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(0x18);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(1);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edi);
                { let v = self.m.r32(esi.wrapping_add(eax.wrapping_mul(1))); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A37C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E4D55);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5E4D55); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E4A9C, 0x5E4D55);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5E4D63; continue; }
                pc = 0x5E4D59;
                continue;
            }
            0x5E4D59 => {
                let tgt = self.m.r32(0x61A3DC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E4D5F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5E4D5F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E4A9C, 0x5E4D5F);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5E4DA8; continue; }
                pc = 0x5E4D63;
                continue;
            }
            0x5E4D63 => {
                fl_a = self.m.r32(ebp.wrapping_sub(0x18)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5E4DA8; continue; }
                pc = 0x5E4D69;
                continue;
            }
            0x5E4D69 => {
                eax = self.m.r32(edi);
                fl_a = (((self.m.r8(esi.wrapping_add(eax.wrapping_mul(1)).wrapping_add(4)) as u32) & 0x48) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5E4D86; continue; }
                pc = 0x5E4D72;
                continue;
            }
            0x5E4D72 => {
                fl_a = (((self.m.r8(ebp.wrapping_sub(1)) as u32)) & 0xFF); fl_b = ((0xA) & 0xFF);
                if fl_a == fl_b { pc = 0x5E4D31; continue; }
                pc = 0x5E4D78;
                continue;
            }
            0x5E4D78 => {
                self.m.w8(ebx, (0xD) as u8);
                eax = self.m.r32(edi);
                ecx = (ecx & !0xFF) | (((self.m.r8(ebp.wrapping_sub(1)) as u32)) & 0xFF);
                self.m.w8(esi.wrapping_add(eax.wrapping_mul(1)).wrapping_add(5), ((ecx & 0xFF)) as u8);
                pc = 0x5E4DAB;
                continue;
            }
            0x5E4D86 => {
                fl_a = ebx; fl_b = self.m.r32(ebp.wrapping_sub(0xC));
                if fl_a != fl_b { pc = 0x5E4D91; continue; }
                pc = 0x5E4D8B;
                continue;
            }
            0x5E4D8B => {
                fl_a = (((self.m.r8(ebp.wrapping_sub(1)) as u32)) & 0xFF); fl_b = ((0xA) & 0xFF);
                if fl_a == fl_b { pc = 0x5E4D31; continue; }
                pc = 0x5E4D91;
                continue;
            }
            0x5E4D91 => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E4D9F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e53b4(&mut r) { self.gen_bt.push(0x5E4D9F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E4A9C, 0x5E4D9F);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                fl_a = (((self.m.r8(ebp.wrapping_sub(1)) as u32)) & 0xFF); fl_b = ((0xA) & 0xFF);
                if fl_a == fl_b { pc = 0x5E4DAC; continue; }
                pc = 0x5E4DA8;
                continue;
            }
            0x5E4DA8 => {
                self.m.w8(ebx, (0xD) as u8);
                pc = 0x5E4DAB;
                continue;
            }
            0x5E4DAB => {
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = 0;
                pc = 0x5E4DAC;
                continue;
            }
            0x5E4DAC => {
                eax = self.m.r32(ebp.wrapping_sub(0x10));
                fl_a = self.m.r32(ebp.wrapping_add(0x10)); fl_b = eax;
                if fl_a < fl_b { pc = 0x5E4CFF; continue; }
                pc = 0x5E4DB8;
                continue;
            }
            0x5E4DB8 => {
                pc = 0x5E4DCF;
                continue;
            }
            0x5E4DBA => {
                eax = self.m.r32(edi);
                eax = esi.wrapping_add(eax.wrapping_mul(1)).wrapping_add(4);
                fl_a = (((self.m.r8(eax) as u32) & 0x40) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5E4DCA; continue; }
                pc = 0x5E4DC5;
                continue;
            }
            0x5E4DC5 => {
                { let v = ((self.m.r8(eax) as u32) | 2) as u8; self.m.w8(eax, v); }
                fl_a = (((self.m.r8(eax) as u32)) & 0xFF); fl_b = 0;
                pc = 0x5E4DCF;
                continue;
            }
            0x5E4DCA => {
                eax = (eax & !0xFF) | (((self.m.r8(ecx) as u32)) & 0xFF);
                self.m.w8(ebx, ((eax & 0xFF)) as u8);
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = 0;
                pc = 0x5E4DCF;
                continue;
            }
            0x5E4DCF => {
                eax = ebx;
                fl_a = eax; fl_b = self.m.r32(ebp.wrapping_sub(0xC));
                eax = eax.wrapping_sub(self.m.r32(ebp.wrapping_sub(0xC)));
                fl_a = (((self.m.r8(ebp.wrapping_sub(2)) as u32)) & 0xFF); fl_b = ((1) & 0xFF);
                self.m.w32(ebp.wrapping_sub(0x10), (eax));
                if fl_a != fl_b { pc = 0x5E4EB1; continue; }
                pc = 0x5E4DE1;
                continue;
            }
            0x5E4DE1 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5E4EB1; continue; }
                pc = 0x5E4DE9;
                continue;
            }
            0x5E4DE9 => {
                ebx = ebx.wrapping_sub(1);
                fl_a = ebx; fl_b = 0;
                ecx = (ecx & !0xFF) | (((self.m.r8(ebx) as u32)) & 0xFF);
                fl_a = (((ecx & 0xFF) & (ecx & 0xFF)) & 0xFF); fl_b = 0;
                if (fl_a as u8 as i8) < 0 { pc = 0x5E4DF6; continue; }
                pc = 0x5E4DF0;
                continue;
            }
            0x5E4DF0 => {
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = 0;
                pc = 0x5E4E7C;
                continue;
            }
            0x5E4DF6 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                ecx = (ecx & 0xFF);
                pc = 0x5E4E0D;
                continue;
            }
            0x5E4DFE => {
                fl_a = eax; fl_b = 4;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5E4E16; continue; }
                pc = 0x5E4E03;
                continue;
            }
            0x5E4E03 => {
                fl_a = ebx; fl_b = self.m.r32(ebp.wrapping_sub(0xC));
                if fl_a < fl_b { pc = 0x5E4E16; continue; }
                pc = 0x5E4E08;
                continue;
            }
            0x5E4E08 => {
                ebx = ebx.wrapping_sub(1);
                fl_a = ebx; fl_b = 0;
                ecx = (self.m.r8(ebx) as u32);
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                pc = 0x5E4E0D;
                continue;
            }
            0x5E4E0D => {
                fl_a = (((self.m.r8(ecx.wrapping_add(0x696D68)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x5E4DFE; continue; }
                pc = 0x5E4E16;
                continue;
            }
            0x5E4E16 => {
                edx = (edx & !0xFF) | (((self.m.r8(ebx) as u32)) & 0xFF);
                ecx = (edx & 0xFF);
                ecx = (((self.m.r8(ecx.wrapping_add(0x696D68)) as u32) as u8 as i8 as i32) as u32);
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x5E4E33; continue; }
                pc = 0x5E4E26;
                continue;
            }
            0x5E4E26 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E4E2B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5E4E2B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E4A9C, 0x5E4E2B);
                self.m.w32(eax, (0x2A));
                pc = 0x5E4EAD;
                continue;
            }
            0x5E4E33 => {
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = 0;
                fl_a = ecx; fl_b = eax;
                if fl_a != fl_b { pc = 0x5E4E3C; continue; }
                pc = 0x5E4E38;
                continue;
            }
            0x5E4E38 => {
                let addo = eax;
                ebx = ebx.wrapping_add(eax);
                fl_a = ebx; fl_b = addo;
                pc = 0x5E4E7C;
                continue;
            }
            0x5E4E3C => {
                ecx = self.m.r32(edi);
                let addo = esi;
                ecx = ecx.wrapping_add(esi);
                fl_a = ecx; fl_b = addo;
                fl_a = (((self.m.r8(ecx.wrapping_add(4)) as u32) & 0x48) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5E4E6A; continue; }
                pc = 0x5E4E46;
                continue;
            }
            0x5E4E46 => {
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = 0;
                fl_a = eax; fl_b = 2;
                self.m.w8(ecx.wrapping_add(5), ((edx & 0xFF)) as u8);
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5E4E58; continue; }
                pc = 0x5E4E4F;
                continue;
            }
            0x5E4E4F => {
                edx = (edx & !0xFF) | (((self.m.r8(ebx) as u32)) & 0xFF);
                ecx = self.m.r32(edi);
                self.m.w8(esi.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x25), ((edx & 0xFF)) as u8);
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = 0;
                pc = 0x5E4E58;
                continue;
            }
            0x5E4E58 => {
                fl_a = eax; fl_b = 3;
                if fl_a != fl_b { pc = 0x5E4E66; continue; }
                pc = 0x5E4E5D;
                continue;
            }
            0x5E4E5D => {
                edx = (edx & !0xFF) | (((self.m.r8(ebx) as u32)) & 0xFF);
                ecx = self.m.r32(edi);
                self.m.w8(esi.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x26), ((edx & 0xFF)) as u8);
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = 0;
                pc = 0x5E4E66;
                continue;
            }
            0x5E4E66 => {
                fl_a = ebx; fl_b = eax;
                ebx = ebx.wrapping_sub(eax);
                pc = 0x5E4E7C;
                continue;
            }
            0x5E4E6A => {
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E4E79);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e53b4(&mut r) { self.gen_bt.push(0x5E4E79); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E4A9C, 0x5E4E79);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                pc = 0x5E4E7C;
                continue;
            }
            0x5E4E7C => {
                eax = self.m.r32(ebp.wrapping_sub(0x1C));
                fl_a = ebx; fl_b = self.m.r32(ebp.wrapping_sub(0xC));
                ebx = ebx.wrapping_sub(self.m.r32(ebp.wrapping_sub(0xC)));
                fl_c = (eax >> (1 - 1)) & 1;
                eax = (eax >> (1 & 31));
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_sub(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xFDE9; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A3CC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E4E99);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5E4E99); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E4A9C, 0x5E4E99);
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(ebp.wrapping_sub(0x10), (eax));
                if fl_a != 0 { pc = 0x5E4ED4; continue; }
                pc = 0x5E4EA0;
                continue;
            }
            0x5E4EA0 => {
                let tgt = self.m.r32(0x61A3DC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E4EA6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5E4EA6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E4A9C, 0x5E4EA6);
                pc = 0x5E4EA6;
                continue;
            }
            0x5E4EA6 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E4EAC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b45(&mut r) { self.gen_bt.push(0x5E4EAC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E4A9C, 0x5E4EAC);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5E4EAD;
                continue;
            }
            0x5E4EAD => {
                { let v = (self.m.r32(ebp.wrapping_sub(0x14)) | 0xFFFFFFFF); self.m.w32(ebp.wrapping_sub(0x14), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x14)); fl_b = 0;
                pc = 0x5E4EB1;
                continue;
            }
            0x5E4EB1 => {
                eax = self.m.r32(ebp.wrapping_sub(0xC));
                fl_a = eax; fl_b = self.m.r32(ebp.wrapping_add(0xC));
                if fl_a == fl_b { pc = 0x5E4EC0; continue; }
                pc = 0x5E4EB9;
                continue;
            }
            0x5E4EB9 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E4EBF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5E4EBF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E4A9C, 0x5E4EBF);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5E4EC0;
                continue;
            }
            0x5E4EC0 => {
                eax = self.m.r32(ebp.wrapping_sub(0x14));
                fl_a = eax; fl_b = 0xFFFFFFFE;
                if fl_a != fl_b { pc = 0x5E5058; continue; }
                pc = 0x5E4ECC;
                continue;
            }
            0x5E4ECC => {
                eax = self.m.r32(ebp.wrapping_sub(0x10));
                pc = 0x5E5058;
                continue;
            }
            0x5E4ED4 => {
                eax = self.m.r32(ebp.wrapping_sub(0x10));
                edx = self.m.r32(edi);
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = ebx;
                ecx = (ecx & !0xFF) | (((fl_a != fl_b) as u32) & 0xFF);
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                self.m.w32(ebp.wrapping_sub(0x10), (eax));
                self.m.w32(esi.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x30), (ecx));
                pc = 0x5E4EB1;
                continue;
            }
            0x5E4EEB => {
                fl_a = ecx; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5E4EFD; continue; }
                pc = 0x5E4EEF;
                continue;
            }
            0x5E4EEF => {
                ecx = self.m.r32(ebp.wrapping_sub(0xC));
                fl_a = (((self.m.r16(ecx) as u32)) & 0xFFFF); fl_b = ((0xA) & 0xFFFF);
                if fl_a != fl_b { pc = 0x5E4EFD; continue; }
                pc = 0x5E4EF8;
                continue;
            }
            0x5E4EF8 => {
                { let v = ((self.m.r8(eax) as u32) | 4) as u8; self.m.w8(eax, v); }
                fl_a = (((self.m.r8(eax) as u32)) & 0xFF); fl_b = 0;
                pc = 0x5E4F00;
                continue;
            }
            0x5E4EFD => {
                { let v = ((self.m.r8(eax) as u32) & 0xFB) as u8; self.m.w8(eax, v); }
                fl_a = (((self.m.r8(eax) as u32)) & 0xFF); fl_b = 0;
                pc = 0x5E4F00;
                continue;
            }
            0x5E4F00 => {
                ebx = self.m.r32(ebp.wrapping_sub(0xC));
                eax = self.m.r32(ebp.wrapping_sub(0x10));
                let addo = ebx;
                eax = eax.wrapping_add(ebx);
                fl_a = eax; fl_b = addo;
                fl_a = ebx; fl_b = eax;
                self.m.w32(ebp.wrapping_add(0x10), (ebx));
                self.m.w32(ebp.wrapping_sub(0x10), (eax));
                if fl_a >= fl_b { pc = 0x5E5016; continue; }
                pc = 0x5E4F16;
                continue;
            }
            0x5E4F16 => {
                eax = self.m.r32(ebp.wrapping_add(0x10));
                ecx = (self.m.r16(eax) as u32);
                fl_a = (((ecx & 0xFFFF)) & 0xFFFF); fl_b = ((0x1A) & 0xFFFF);
                if fl_a == fl_b { pc = 0x5E4FFE; continue; }
                pc = 0x5E4F26;
                continue;
            }
            0x5E4F26 => {
                fl_a = (((ecx & 0xFFFF)) & 0xFFFF); fl_b = ((0xD) & 0xFFFF);
                if fl_a == fl_b { pc = 0x5E4F3B; continue; }
                pc = 0x5E4F2C;
                continue;
            }
            0x5E4F2C => {
                self.m.w16(ebx, ((ecx & 0xFFFF)) as u16);
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = 0;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = 0;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                self.m.w32(ebp.wrapping_add(0x10), (eax));
                pc = 0x5E4FF0;
                continue;
            }
            0x5E4F3B => {
                ecx = self.m.r32(ebp.wrapping_sub(0x10));
                let addo = 0xFFFFFFFE;
                ecx = ecx.wrapping_add(0xFFFFFFFE);
                fl_a = ecx; fl_b = addo;
                fl_a = eax; fl_b = ecx;
                if fl_a >= fl_b { pc = 0x5E4F66; continue; }
                pc = 0x5E4F45;
                continue;
            }
            0x5E4F45 => {
                ecx = eax.wrapping_add(2);
                fl_a = (((self.m.r16(ecx) as u32)) & 0xFFFF); fl_b = ((0xA) & 0xFFFF);
                if fl_a != fl_b { pc = 0x5E4F5E; continue; }
                pc = 0x5E4F4E;
                continue;
            }
            0x5E4F4E => {
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                self.m.w32(ebp.wrapping_add(0x10), (eax));
                pc = 0x5E4F54;
                continue;
            }
            0x5E4F54 => {
                self.m.w16(ebx, (0xA) as u16);
                pc = 0x5E4FEE;
                continue;
            }
            0x5E4F5E => {
                self.m.w32(ebp.wrapping_add(0x10), (ecx));
                pc = 0x5E4FE9;
                continue;
            }
            0x5E4F66 => {
                let addo = 2;
                { let v = (self.m.r32(ebp.wrapping_add(0x10)).wrapping_add(2)); self.m.w32(ebp.wrapping_add(0x10), v); }
                fl_a = self.m.r32(ebp.wrapping_add(0x10)); fl_b = addo;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(0x18);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(8);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edi);
                { let v = self.m.r32(esi.wrapping_add(eax.wrapping_mul(1))); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A37C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E4F81);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5E4F81); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E4A9C, 0x5E4F81);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5E4F8F; continue; }
                pc = 0x5E4F85;
                continue;
            }
            0x5E4F85 => {
                let tgt = self.m.r32(0x61A3DC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E4F8B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5E4F8B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E4A9C, 0x5E4F8B);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5E4FE9; continue; }
                pc = 0x5E4F8F;
                continue;
            }
            0x5E4F8F => {
                fl_a = self.m.r32(ebp.wrapping_sub(0x18)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5E4FE9; continue; }
                pc = 0x5E4F95;
                continue;
            }
            0x5E4F95 => {
                eax = self.m.r32(edi);
                fl_a = (((self.m.r8(esi.wrapping_add(eax.wrapping_mul(1)).wrapping_add(4)) as u32) & 0x48) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5E4FC5; continue; }
                pc = 0x5E4F9E;
                continue;
            }
            0x5E4F9E => {
                fl_a = (((self.m.r16(ebp.wrapping_sub(8)) as u32)) & 0xFFFF); fl_b = ((0xA) & 0xFFFF);
                if fl_a == fl_b { pc = 0x5E4F54; continue; }
                pc = 0x5E4FA5;
                continue;
            }
            0x5E4FA5 => {
                self.m.w16(ebx, (0xD) as u16);
                eax = self.m.r32(edi);
                ecx = (ecx & !0xFF) | (((self.m.r8(ebp.wrapping_sub(8)) as u32)) & 0xFF);
                self.m.w8(esi.wrapping_add(eax.wrapping_mul(1)).wrapping_add(5), ((ecx & 0xFF)) as u8);
                eax = self.m.r32(edi);
                ecx = (ecx & !0xFF) | (((self.m.r8(ebp.wrapping_sub(7)) as u32)) & 0xFF);
                self.m.w8(esi.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x25), ((ecx & 0xFF)) as u8);
                eax = self.m.r32(edi);
                self.m.w8(esi.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x26), (0xA) as u8);
                pc = 0x5E4FEE;
                continue;
            }
            0x5E4FC5 => {
                fl_a = ebx; fl_b = self.m.r32(ebp.wrapping_sub(0xC));
                if fl_a != fl_b { pc = 0x5E4FD1; continue; }
                pc = 0x5E4FCA;
                continue;
            }
            0x5E4FCA => {
                fl_a = (((self.m.r16(ebp.wrapping_sub(8)) as u32)) & 0xFFFF); fl_b = ((0xA) & 0xFFFF);
                if fl_a == fl_b { pc = 0x5E4F54; continue; }
                pc = 0x5E4FD1;
                continue;
            }
            0x5E4FD1 => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xFFFFFFFE; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E4FDF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e53b4(&mut r) { self.gen_bt.push(0x5E4FDF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E4A9C, 0x5E4FDF);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                fl_a = (((self.m.r16(ebp.wrapping_sub(8)) as u32)) & 0xFFFF); fl_b = ((0xA) & 0xFFFF);
                if fl_a == fl_b { pc = 0x5E4FF0; continue; }
                pc = 0x5E4FE9;
                continue;
            }
            0x5E4FE9 => {
                self.m.w16(ebx, (0xD) as u16);
                pc = 0x5E4FEE;
                continue;
            }
            0x5E4FEE => {
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = 0;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = 0;
                pc = 0x5E4FF0;
                continue;
            }
            0x5E4FF0 => {
                eax = self.m.r32(ebp.wrapping_sub(0x10));
                fl_a = self.m.r32(ebp.wrapping_add(0x10)); fl_b = eax;
                if fl_a < fl_b { pc = 0x5E4F16; continue; }
                pc = 0x5E4FFC;
                continue;
            }
            0x5E4FFC => {
                pc = 0x5E5016;
                continue;
            }
            0x5E4FFE => {
                ecx = self.m.r32(edi);
                esi = esi.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(4);
                fl_a = (((self.m.r8(esi) as u32) & 0x40) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5E500E; continue; }
                pc = 0x5E5009;
                continue;
            }
            0x5E5009 => {
                { let v = ((self.m.r8(esi) as u32) | 2) as u8; self.m.w8(esi, v); }
                fl_a = (((self.m.r8(esi) as u32)) & 0xFF); fl_b = 0;
                pc = 0x5E5016;
                continue;
            }
            0x5E500E => {
                eax = (eax & !0xFFFF) | (((self.m.r16(eax) as u32)) & 0xFFFF);
                self.m.w16(ebx, ((eax & 0xFFFF)) as u16);
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = 0;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = 0;
                pc = 0x5E5016;
                continue;
            }
            0x5E5016 => {
                fl_a = ebx; fl_b = self.m.r32(ebp.wrapping_sub(0xC));
                ebx = ebx.wrapping_sub(self.m.r32(ebp.wrapping_sub(0xC)));
                self.m.w32(ebp.wrapping_sub(0x10), (ebx));
                pc = 0x5E4EB1;
                continue;
            }
            0x5E5021 => {
                let tgt = self.m.r32(0x61A3DC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E5027);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5E5027); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E4A9C, 0x5E5027);
                { let v = 5; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                fl_a = eax; fl_b = esi;
                if fl_a != fl_b { pc = 0x5E5045; continue; }
                pc = 0x5E502E;
                continue;
            }
            0x5E502E => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E5033);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5E5033); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E4A9C, 0x5E5033);
                self.m.w32(eax, (9));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E503E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b32(&mut r) { self.gen_bt.push(0x5E503E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E4A9C, 0x5E503E);
                self.m.w32(eax, (esi));
                pc = 0x5E4EAD;
                continue;
            }
            0x5E5045 => {
                fl_a = eax; fl_b = 0x6D;
                if fl_a != fl_b { pc = 0x5E4EA6; continue; }
                pc = 0x5E504E;
                continue;
            }
            0x5E504E => {
                self.m.w32(ebp.wrapping_sub(0x14), (ebx));
                pc = 0x5E4EB1;
                continue;
            }
            0x5E5056 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5E5058;
                continue;
            }
            0x5E5058 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5E5059;
                continue;
            }
            0x5E5059 => {
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5E505A;
                continue;
            }
            0x5E505A => {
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

    /// WA 0x5e5160 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5e5160(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5E5160, 0);
        let mut pc = 0x5E5160u32;
        loop {
            match pc {
            0x5E5160 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(ebp.wrapping_add(0x10));
                ecx = ecx | ecx;
                fl_a = ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x5E51BA; continue; }
                pc = 0x5E516D;
                continue;
            }
            0x5E516D => {
                esi = self.m.r32(ebp.wrapping_add(8));
                edi = self.m.r32(ebp.wrapping_add(0xC));
                ebx = (ebx & !0xFF00) | (((0x41) & 0xFF) << 8);
                ebx = (ebx & !0xFF) | ((0x5A) & 0xFF);
                edx = (edx & !0xFF00) | (((0x20) & 0xFF) << 8);
                pc = 0x5E517C;
                continue;
            }
            0x5E517C => {
                eax = (eax & !0xFF00) | ((((self.m.r8(esi) as u32)) & 0xFF) << 8);
                eax = (eax & !0xFF00) | (((((eax >> 8) & 0xFF) | ((eax >> 8) & 0xFF)) & 0xFF) << 8);
                fl_a = ((((eax >> 8) & 0xFF)) & 0xFF); fl_b = 0;
                eax = (eax & !0xFF) | (((self.m.r8(edi) as u32)) & 0xFF);
                if fl_a == 0 { pc = 0x5E51AB; continue; }
                pc = 0x5E5184;
                continue;
            }
            0x5E5184 => {
                eax = (eax & !0xFF) | (((eax & 0xFF) | (eax & 0xFF)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5E51AB; continue; }
                pc = 0x5E5188;
                continue;
            }
            0x5E5188 => {
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = ((((eax >> 8) & 0xFF)) & 0xFF); fl_b = ((((ebx >> 8) & 0xFF)) & 0xFF);
                if fl_a < fl_b { pc = 0x5E5198; continue; }
                pc = 0x5E5192;
                continue;
            }
            0x5E5192 => {
                fl_a = ((((eax >> 8) & 0xFF)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a > fl_b { pc = 0x5E5198; continue; }
                pc = 0x5E5196;
                continue;
            }
            0x5E5196 => {
                let addo = ((((edx >> 8) & 0xFF)) & 0xFF);
                eax = (eax & !0xFF00) | (((((eax >> 8) & 0xFF).wrapping_add(((edx >> 8) & 0xFF))) & 0xFF) << 8);
                fl_a = ((((eax >> 8) & 0xFF)) & 0xFF); fl_b = addo;
                pc = 0x5E5198;
                continue;
            }
            0x5E5198 => {
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((((ebx >> 8) & 0xFF)) & 0xFF);
                if fl_a < fl_b { pc = 0x5E51A2; continue; }
                pc = 0x5E519C;
                continue;
            }
            0x5E519C => {
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a > fl_b { pc = 0x5E51A2; continue; }
                pc = 0x5E51A0;
                continue;
            }
            0x5E51A0 => {
                let addo = ((((edx >> 8) & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF).wrapping_add(((edx >> 8) & 0xFF))) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = addo;
                pc = 0x5E51A2;
                continue;
            }
            0x5E51A2 => {
                fl_a = ((((eax >> 8) & 0xFF)) & 0xFF); fl_b = (((eax & 0xFF)) & 0xFF);
                if fl_a != fl_b { pc = 0x5E51B1; continue; }
                pc = 0x5E51A6;
                continue;
            }
            0x5E51A6 => {
                fl_a = ecx; fl_b = 1;
                ecx = ecx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x5E517C; continue; }
                pc = 0x5E51AB;
                continue;
            }
            0x5E51AB => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ((((eax >> 8) & 0xFF)) & 0xFF); fl_b = (((eax & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x5E51BA; continue; }
                pc = 0x5E51B1;
                continue;
            }
            0x5E51B1 => {
                ecx = 0xFFFFFFFF;
                if fl_a < fl_b { pc = 0x5E51BA; continue; }
                pc = 0x5E51B8;
                continue;
            }
            0x5E51B8 => {
                fl_a = 0; fl_b = ecx;
                ecx = 0u32.wrapping_sub(ecx);
                pc = 0x5E51BA;
                continue;
            }
            0x5E51BA => {
                eax = ecx;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                edi = self.m.r32(esp);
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

    /// WA 0x5e53b4 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5e53b4(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5E53B4, 0);
        let mut pc = 0x5E53B4u32;
        loop {
            match pc {
            0x5E53B4 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_add(0xC));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ebp.wrapping_add(8));
                self.m.w32(ebp.wrapping_sub(8), (eax));
                eax = self.m.r32(ebp.wrapping_add(0x10));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_sub(4), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E53D0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d7273(&mut r) { self.gen_bt.push(0x5E53D0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E53B4, 0x5E53D0);
                edi = edi | 0xFFFFFFFF;
                fl_a = edi; fl_b = 0;
                fl_a = eax; fl_b = edi;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a != fl_b { pc = 0x5E53E9; continue; }
                pc = 0x5E53D8;
                continue;
            }
            0x5E53D8 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E53DD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5E53DD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E53B4, 0x5E53DD);
                self.m.w32(eax, (9));
                pc = 0x5E53E3;
                continue;
            }
            0x5E53E3 => {
                eax = edi;
                edx = edi;
                pc = 0x5E5433;
                continue;
            }
            0x5E53E9 => {
                { let v = self.m.r32(ebp.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp.wrapping_sub(4);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_sub(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A360);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E53FA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5E53FA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E53B4, 0x5E53FA);
                fl_a = eax; fl_b = edi;
                self.m.w32(ebp.wrapping_sub(8), (eax));
                if fl_a != fl_b { pc = 0x5E5414; continue; }
                pc = 0x5E5401;
                continue;
            }
            0x5E5401 => {
                let tgt = self.m.r32(0x61A3DC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E5407);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5E5407); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E53B4, 0x5E5407);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5E5414; continue; }
                pc = 0x5E540B;
                continue;
            }
            0x5E540B => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E5411);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b45(&mut r) { self.gen_bt.push(0x5E5411); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E53B4, 0x5E5411);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5E53E3;
                continue;
            }
            0x5E5414 => {
                eax = esi;
                esi = esi & 0x1F;
                fl_a = esi; fl_b = 0;
                esi = esi.wrapping_mul(0x38);
                fl_c = (((eax as i32) >> (5 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (5 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                eax = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x8C3000));
                eax = eax.wrapping_add(esi.wrapping_mul(1)).wrapping_add(4);
                { let v = ((self.m.r8(eax) as u32) & 0xFD) as u8; self.m.w8(eax, v); }
                fl_a = (((self.m.r8(eax) as u32)) & 0xFF); fl_b = 0;
                eax = self.m.r32(ebp.wrapping_sub(8));
                edx = self.m.r32(ebp.wrapping_sub(4));
                pc = 0x5E5433;
                continue;
            }
            0x5E5433 => {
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

    /// WA 0x5e5437 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5e5437(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5E5437, 0);
        let mut pc = 0x5E5437u32;
        loop {
            match pc {
            0x5E5437 => {
                { let v = 0x14; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x681988; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E5443);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d99ac(&mut r) { self.gen_bt.push(0x5E5443); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E5437, 0x5E5443);
                esi = esi | 0xFFFFFFFF;
                fl_a = esi; fl_b = 0;
                self.m.w32(ebp.wrapping_sub(0x24), (esi));
                self.m.w32(ebp.wrapping_sub(0x20), (esi));
                eax = self.m.r32(ebp.wrapping_add(8));
                fl_a = eax; fl_b = 0xFFFFFFFE;
                if fl_a != fl_b { pc = 0x5E5470; continue; }
                pc = 0x5E5454;
                continue;
            }
            0x5E5454 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E5459);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b32(&mut r) { self.gen_bt.push(0x5E5459); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E5437, 0x5E5459);
                { let v = (self.m.r32(eax) & 0); self.m.w32(eax, v); }
                fl_a = self.m.r32(eax); fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E5461);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5E5461); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E5437, 0x5E5461);
                self.m.w32(eax, (9));
                pc = 0x5E5467;
                continue;
            }
            0x5E5467 => {
                eax = esi;
                edx = esi;
                pc = 0x5E5540;
                continue;
            }
            0x5E5470 => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = edi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5E547E; continue; }
                pc = 0x5E5476;
                continue;
            }
            0x5E5476 => {
                fl_a = eax; fl_b = self.m.r32(0x8C2FFC);
                if fl_a < fl_b { pc = 0x5E549F; continue; }
                pc = 0x5E547E;
                continue;
            }
            0x5E547E => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E5483);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b32(&mut r) { self.gen_bt.push(0x5E5483); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E5437, 0x5E5483);
                self.m.w32(eax, (edi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E548A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5E548A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E5437, 0x5E548A);
                self.m.w32(eax, (9));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E549A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1150(&mut r) { self.gen_bt.push(0x5E549A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E5437, 0x5E549A);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                pc = 0x5E5467;
                continue;
            }
            0x5E549F => {
                ecx = eax;
                fl_c = (((ecx as i32) >> (5 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (5 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                ebx = ecx.wrapping_mul(4).wrapping_add(0x8C3000);
                esi = eax;
                esi = esi & 0x1F;
                fl_a = esi; fl_b = 0;
                esi = esi.wrapping_mul(0x38);
                ecx = self.m.r32(ebx);
                ecx = (self.m.r8(ecx.wrapping_add(esi.wrapping_mul(1)).wrapping_add(4)) as u32);
                ecx = ecx & 1;
                fl_a = ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x5E54E5; continue; }
                pc = 0x5E54BF;
                continue;
            }
            0x5E54BF => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E54C4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b32(&mut r) { self.gen_bt.push(0x5E54C4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E5437, 0x5E54C4);
                self.m.w32(eax, (edi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E54CB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5E54CB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E5437, 0x5E54CB);
                self.m.w32(eax, (9));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E54DB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1150(&mut r) { self.gen_bt.push(0x5E54DB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E5437, 0x5E54DB);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                edx = edx | 0xFFFFFFFF;
                fl_a = edx; fl_b = 0;
                eax = edx;
                pc = 0x5E5540;
                continue;
            }
            0x5E54E5 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E54EB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d72e4(&mut r) { self.gen_bt.push(0x5E54EB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E5437, 0x5E54EB);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ebp.wrapping_sub(4), (edi));
                eax = self.m.r32(ebx);
                fl_a = (((self.m.r8(eax.wrapping_add(esi.wrapping_mul(1)).wrapping_add(4)) as u32) & 1) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5E5514; continue; }
                pc = 0x5E54F8;
                continue;
            }
            0x5E54F8 => {
                { let v = self.m.r32(ebp.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E5509);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e53b4(&mut r) { self.gen_bt.push(0x5E5509); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E5437, 0x5E5509);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                self.m.w32(ebp.wrapping_sub(0x24), (eax));
                self.m.w32(ebp.wrapping_sub(0x20), (edx));
                pc = 0x5E552E;
                continue;
            }
            0x5E5514 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E5519);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5E5519); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E5437, 0x5E5519);
                self.m.w32(eax, (9));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E5524);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b32(&mut r) { self.gen_bt.push(0x5E5524); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E5437, 0x5E5524);
                self.m.w32(eax, (edi));
                { let v = (self.m.r32(ebp.wrapping_sub(0x24)) | 0xFFFFFFFF); self.m.w32(ebp.wrapping_sub(0x24), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x24)); fl_b = 0;
                { let v = (self.m.r32(ebp.wrapping_sub(0x20)) | 0xFFFFFFFF); self.m.w32(ebp.wrapping_sub(0x20), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x20)); fl_b = 0;
                pc = 0x5E552E;
                continue;
            }
            0x5E552E => {
                self.m.w32(ebp.wrapping_sub(4), (0xFFFFFFFE));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E553A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e5546(&mut r) { self.gen_bt.push(0x5E553A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E5437, 0x5E553A);
                eax = self.m.r32(ebp.wrapping_sub(0x24));
                edx = self.m.r32(ebp.wrapping_sub(0x20));
                pc = 0x5E5540;
                continue;
            }
            0x5E5540 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E5545);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d99f1(&mut r) { self.gen_bt.push(0x5E5545); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E5437, 0x5E5545);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5e5546 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5e5546(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5E5546, 0);
        let mut pc = 0x5E5546u32;
        loop {
            match pc {
            0x5E5546 => {
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E554E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d7384(&mut r) { self.gen_bt.push(0x5E554E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E5546, 0x5E554E);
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

    /// WA 0x5e5550 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5e5550(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5E5550, 0);
        let mut pc = 0x5E5550u32;
        loop {
            match pc {
            0x5E5550 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esp.wrapping_add(8)); fl_b = eax;
                if fl_a <= fl_b { pc = 0x5E5569; continue; }
                pc = 0x5E5558;
                continue;
            }
            0x5E5558 => {
                ecx = self.m.r32(esp.wrapping_add(4));
                pc = 0x5E555C;
                continue;
            }
            0x5E555C => {
                fl_a = (((self.m.r8(ecx) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x5E5569; continue; }
                pc = 0x5E5561;
                continue;
            }
            0x5E5561 => {
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = 0;
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(8));
                if fl_a < fl_b { pc = 0x5E555C; continue; }
                pc = 0x5E5569;
                continue;
            }
            0x5E5569 => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5e556a (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5e556a(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5E556A, 0);
        let mut pc = 0x5E556Au32;
        loop {
            match pc {
            0x5E556A => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                fl_a = esp; fl_b = 0x10;
                esp = esp.wrapping_sub(0x10);
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp.wrapping_sub(0x10);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E557B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1803(&mut r) { self.gen_bt.push(0x5E557B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E556A, 0x5E557B);
                eax = (self.m.r8(ebp.wrapping_add(8)) as u32);
                ecx = self.m.r32(ebp.wrapping_sub(0x10));
                ecx = self.m.r32(ecx.wrapping_add(0xC8));
                eax = (self.m.r16(ecx.wrapping_add(eax.wrapping_mul(2))) as u32);
                eax = eax & 0x8000;
                fl_a = eax; fl_b = 0;
                fl_a = (((self.m.r8(ebp.wrapping_sub(4)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x5E559E; continue; }
                pc = 0x5E5597;
                continue;
            }
            0x5E5597 => {
                ecx = self.m.r32(ebp.wrapping_sub(8));
                { let v = (self.m.r32(ecx.wrapping_add(0x70)) & 0xFFFFFFFD); self.m.w32(ecx.wrapping_add(0x70), v); }
                fl_a = self.m.r32(ecx.wrapping_add(0x70)); fl_b = 0;
                pc = 0x5E559E;
                continue;
            }
            0x5E559E => {
                esp = ebp; ebp = self.m.r32(esp); esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5e55a0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5e55a0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5E55A0, 0);
        let mut pc = 0x5E55A0u32;
        loop {
            match pc {
            0x5E55A0 => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E55AB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e556a(&mut r) { self.gen_bt.push(0x5E55AB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E55A0, 0x5E55AB);
                ecx = self.m.r32(esp);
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

    /// WA 0x5e5609 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5e5609(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5E5609, 0);
        let mut pc = 0x5E5609u32;
        loop {
            match pc {
            0x5E5609 => {
                { let v = 0xC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x6819A8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E5615);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d99ac(&mut r) { self.gen_bt.push(0x5E5615); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E5609, 0x5E5615);
                { let v = (self.m.r32(ebp.wrapping_sub(4)) & 0); self.m.w32(ebp.wrapping_sub(4), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                eax = self.m.r32(ebp.wrapping_add(8));
                eax = self.m.r32(eax);
                self.m.w32(ebp.wrapping_sub(0x1C), (1));
                pc = 0x5E5642;
                continue;
            }
            0x5E5642 => {
                self.m.w32(ebp.wrapping_sub(4), (0xFFFFFFFE));
                eax = self.m.r32(ebp.wrapping_sub(0x1C));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E5651);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d99f1(&mut r) { self.gen_bt.push(0x5E5651); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E5609, 0x5E5651);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5e5725 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5e5725(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5E5725, 0);
        let mut pc = 0x5E5725u32;
        loop {
            match pc {
            0x5E5725 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                fl_a = esp; fl_b = 0x34;
                esp = esp.wrapping_sub(0x34);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((self.m.r8(ebp.wrapping_add(0x10)) as u32) & 0x80) & 0xFF); fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                self.m.w32(ebp.wrapping_sub(0x24), (ebx));
                self.m.w32(ebp.wrapping_sub(0x28), (ebx));
                self.m.w8(ebp.wrapping_sub(2), ((ebx & 0xFF)) as u8);
                self.m.w32(ebp.wrapping_sub(0x34), (0xC));
                self.m.w32(ebp.wrapping_sub(0x30), (ebx));
                if fl_a == 0 { pc = 0x5E5754; continue; }
                pc = 0x5E574B;
                continue;
            }
            0x5E574B => {
                self.m.w32(ebp.wrapping_sub(0x2C), (ebx));
                self.m.w8(ebp.wrapping_sub(1), (0x10) as u8);
                pc = 0x5E575E;
                continue;
            }
            0x5E5754 => {
                self.m.w32(ebp.wrapping_sub(0x2C), (1));
                self.m.w8(ebp.wrapping_sub(1), ((ebx & 0xFF)) as u8);
                pc = 0x5E575E;
                continue;
            }
            0x5E575E => {
                eax = ebp.wrapping_sub(0x24);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E5767);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5edcd1(&mut r) { self.gen_bt.push(0x5E5767); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E5725, 0x5E5767);
                fl_a = eax & eax; fl_b = 0;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a == 0 { pc = 0x5E5779; continue; }
                pc = 0x5E576C;
                continue;
            }
            0x5E576C => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E5776);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1032(&mut r) { self.gen_bt.push(0x5E5776); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E5725, 0x5E5776);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                pc = 0x5E5779;
                continue;
            }
            0x5E5779 => {
                eax = ebp.wrapping_sub(0x28);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E5782);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d23a6(&mut r) { self.gen_bt.push(0x5E5782); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E5725, 0x5E5782);
                fl_a = eax & eax; fl_b = 0;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a == 0 { pc = 0x5E5794; continue; }
                pc = 0x5E5787;
                continue;
            }
            0x5E5787 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E5791);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1032(&mut r) { self.gen_bt.push(0x5E5791); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E5725, 0x5E5791);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                pc = 0x5E5794;
                continue;
            }
            0x5E5794 => {
                ecx = self.m.r32(ebp.wrapping_add(0x10));
                eax = 0x8000;
                fl_a = eax & ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x5E57B1; continue; }
                pc = 0x5E57A0;
                continue;
            }
            0x5E57A0 => {
                fl_a = ecx & 0x74000; fl_b = 0;
                if fl_a != 0 { pc = 0x5E57AD; continue; }
                pc = 0x5E57A8;
                continue;
            }
            0x5E57A8 => {
                fl_a = self.m.r32(ebp.wrapping_sub(0x24)); fl_b = eax;
                if fl_a == fl_b { pc = 0x5E57B1; continue; }
                pc = 0x5E57AD;
                continue;
            }
            0x5E57AD => {
                { let v = ((self.m.r8(ebp.wrapping_sub(1)) as u32) | 0x80) as u8; self.m.w8(ebp.wrapping_sub(1), v); }
                fl_a = (((self.m.r8(ebp.wrapping_sub(1)) as u32)) & 0xFF); fl_b = 0;
                pc = 0x5E57B1;
                continue;
            }
            0x5E57B1 => {
                eax = ecx;
                eax = eax & 3;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = ebx;
                eax = eax.wrapping_sub(ebx);
                edx = 0xC0000000;
                edi = 0x80000000;
                if fl_a == fl_b { pc = 0x5E580B; continue; }
                pc = 0x5E57C4;
                continue;
            }
            0x5E57C4 => {
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5E57F5; continue; }
                pc = 0x5E57C7;
                continue;
            }
            0x5E57C7 => {
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5E57F0; continue; }
                pc = 0x5E57CA;
                continue;
            }
            0x5E57CA => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E57CF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b32(&mut r) { self.gen_bt.push(0x5E57CF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E5725, 0x5E57CF);
                self.m.w32(eax, (ebx));
                { let v = (self.m.r32(esi) | 0xFFFFFFFF); self.m.w32(esi, v); }
                fl_a = self.m.r32(esi); fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E57D9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5E57D9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E5725, 0x5E57D9);
                { let v = 0x16; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(eax, (esi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E57E8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1150(&mut r) { self.gen_bt.push(0x5E57E8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E5725, 0x5E57E8);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                pc = 0x5E5DBD;
                continue;
            }
            0x5E57F0 => {
                self.m.w32(ebp.wrapping_sub(8), (edx));
                pc = 0x5E580E;
                continue;
            }
            0x5E57F5 => {
                fl_a = (((ecx & 0xFF) & 8) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5E5802; continue; }
                pc = 0x5E57FA;
                continue;
            }
            0x5E57FA => {
                fl_a = ecx & 0x70000; fl_b = 0;
                if fl_a != 0 { pc = 0x5E57F0; continue; }
                pc = 0x5E5802;
                continue;
            }
            0x5E5802 => {
                self.m.w32(ebp.wrapping_sub(8), (0x40000000));
                pc = 0x5E580E;
                continue;
            }
            0x5E580B => {
                self.m.w32(ebp.wrapping_sub(8), (edi));
                pc = 0x5E580E;
                continue;
            }
            0x5E580E => {
                eax = self.m.r32(ebp.wrapping_add(0x14));
                { let v = 0x10; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                if fl_a == fl_b { pc = 0x5E584F; continue; }
                pc = 0x5E5818;
                continue;
            }
            0x5E5818 => {
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                if fl_a == fl_b { pc = 0x5E5846; continue; }
                pc = 0x5E581C;
                continue;
            }
            0x5E581C => {
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                if fl_a == fl_b { pc = 0x5E583D; continue; }
                pc = 0x5E5820;
                continue;
            }
            0x5E5820 => {
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                if fl_a == fl_b { pc = 0x5E5834; continue; }
                pc = 0x5E5824;
                continue;
            }
            0x5E5824 => {
                fl_a = eax; fl_b = 0x40;
                eax = eax.wrapping_sub(0x40);
                if fl_a != fl_b { pc = 0x5E57CA; continue; }
                pc = 0x5E5829;
                continue;
            }
            0x5E5829 => {
                fl_a = self.m.r32(ebp.wrapping_sub(8)); fl_b = edi;
                eax = (eax & !0xFF) | (((fl_a == fl_b) as u32) & 0xFF);
                self.m.w32(ebp.wrapping_sub(0x10), (eax));
                pc = 0x5E5852;
                continue;
            }
            0x5E5834 => {
                self.m.w32(ebp.wrapping_sub(0x10), (3));
                pc = 0x5E5852;
                continue;
            }
            0x5E583D => {
                self.m.w32(ebp.wrapping_sub(0x10), (2));
                pc = 0x5E5852;
                continue;
            }
            0x5E5846 => {
                self.m.w32(ebp.wrapping_sub(0x10), (1));
                pc = 0x5E5852;
                continue;
            }
            0x5E584F => {
                self.m.w32(ebp.wrapping_sub(0x10), (ebx));
                pc = 0x5E5852;
                continue;
            }
            0x5E5852 => {
                eax = self.m.r32(ebp.wrapping_add(0x10));
                edx = 0x700;
                eax = eax & edx;
                fl_a = eax; fl_b = 0;
                ecx = 0x400;
                fl_a = eax; fl_b = ecx;
                edi = 0x100;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5E58A5; continue; }
                pc = 0x5E586A;
                continue;
            }
            0x5E586A => {
                if fl_a == fl_b { pc = 0x5E589C; continue; }
                pc = 0x5E586C;
                continue;
            }
            0x5E586C => {
                fl_a = eax; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5E589C; continue; }
                pc = 0x5E5870;
                continue;
            }
            0x5E5870 => {
                fl_a = eax; fl_b = edi;
                if fl_a == fl_b { pc = 0x5E5893; continue; }
                pc = 0x5E5874;
                continue;
            }
            0x5E5874 => {
                fl_a = eax; fl_b = 0x200;
                if fl_a == fl_b { pc = 0x5E5918; continue; }
                pc = 0x5E587F;
                continue;
            }
            0x5E587F => {
                fl_a = eax; fl_b = 0x300;
                if fl_a != fl_b { pc = 0x5E57CA; continue; }
                pc = 0x5E588A;
                continue;
            }
            0x5E588A => {
                self.m.w32(ebp.wrapping_sub(0x14), (2));
                pc = 0x5E58C2;
                continue;
            }
            0x5E5893 => {
                self.m.w32(ebp.wrapping_sub(0x14), (4));
                pc = 0x5E58C2;
                continue;
            }
            0x5E589C => {
                self.m.w32(ebp.wrapping_sub(0x14), (3));
                pc = 0x5E58C2;
                continue;
            }
            0x5E58A5 => {
                fl_a = eax; fl_b = 0x500;
                if fl_a == fl_b { pc = 0x5E58BB; continue; }
                pc = 0x5E58AC;
                continue;
            }
            0x5E58AC => {
                fl_a = eax; fl_b = 0x600;
                if fl_a == fl_b { pc = 0x5E5918; continue; }
                pc = 0x5E58B3;
                continue;
            }
            0x5E58B3 => {
                fl_a = eax; fl_b = edx;
                if fl_a != fl_b { pc = 0x5E57CA; continue; }
                pc = 0x5E58BB;
                continue;
            }
            0x5E58BB => {
                self.m.w32(ebp.wrapping_sub(0x14), (1));
                pc = 0x5E58C2;
                continue;
            }
            0x5E58C2 => {
                eax = self.m.r32(ebp.wrapping_add(0x10));
                fl_a = edi & eax; fl_b = 0;
                self.m.w32(ebp.wrapping_sub(0xC), (0x80));
                if fl_a == 0 { pc = 0x5E58E6; continue; }
                pc = 0x5E58D0;
                continue;
            }
            0x5E58D0 => {
                ecx = self.m.r32(0x6B1FD4);
                ecx = !ecx;
                ecx = ecx & self.m.r32(ebp.wrapping_add(0x18));
                fl_a = ecx; fl_b = 0;
                fl_a = (((ecx & 0xFF) & (ecx & 0xFF)) & 0xFF); fl_b = 0;
                if (fl_a as u8 as i8) < 0 { pc = 0x5E58E6; continue; }
                pc = 0x5E58DF;
                continue;
            }
            0x5E58DF => {
                self.m.w32(ebp.wrapping_sub(0xC), (1));
                pc = 0x5E58E6;
                continue;
            }
            0x5E58E6 => {
                fl_a = (((eax & 0xFF) & 0x40) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5E5902; continue; }
                pc = 0x5E58EA;
                continue;
            }
            0x5E58EA => {
                { let v = (self.m.r32(ebp.wrapping_sub(0xC)) | 0x4000000); self.m.w32(ebp.wrapping_sub(0xC), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0xC)); fl_b = 0;
                { let v = (self.m.r32(ebp.wrapping_sub(8)) | 0x10000); self.m.w32(ebp.wrapping_sub(8), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(8)); fl_b = 0;
                fl_a = self.m.r32(ebp.wrapping_sub(0x28)); fl_b = 2;
                if fl_a != fl_b { pc = 0x5E5902; continue; }
                pc = 0x5E58FE;
                continue;
            }
            0x5E58FE => {
                { let v = (self.m.r32(ebp.wrapping_sub(0x10)) | 4); self.m.w32(ebp.wrapping_sub(0x10), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x10)); fl_b = 0;
                pc = 0x5E5902;
                continue;
            }
            0x5E5902 => {
                fl_a = (((eax & 0xFFFF) & 0x1000) & 0xFFFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5E590B; continue; }
                pc = 0x5E5908;
                continue;
            }
            0x5E5908 => {
                { let v = (self.m.r32(ebp.wrapping_sub(0xC)) | edi); self.m.w32(ebp.wrapping_sub(0xC), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0xC)); fl_b = 0;
                pc = 0x5E590B;
                continue;
            }
            0x5E590B => {
                fl_a = (((eax & 0xFF) & 0x20) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5E5921; continue; }
                pc = 0x5E590F;
                continue;
            }
            0x5E590F => {
                { let v = (self.m.r32(ebp.wrapping_sub(0xC)) | 0x8000000); self.m.w32(ebp.wrapping_sub(0xC), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0xC)); fl_b = 0;
                pc = 0x5E592C;
                continue;
            }
            0x5E5918 => {
                self.m.w32(ebp.wrapping_sub(0x14), (5));
                pc = 0x5E58C2;
                continue;
            }
            0x5E5921 => {
                fl_a = (((eax & 0xFF) & 0x10) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5E592C; continue; }
                pc = 0x5E5925;
                continue;
            }
            0x5E5925 => {
                { let v = (self.m.r32(ebp.wrapping_sub(0xC)) | 0x10000000); self.m.w32(ebp.wrapping_sub(0xC), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0xC)); fl_b = 0;
                pc = 0x5E592C;
                continue;
            }
            0x5E592C => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E5931);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d73a6(&mut r) { self.gen_bt.push(0x5E5931); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E5725, 0x5E5931);
                fl_a = eax; fl_b = 0xFFFFFFFF;
                self.m.w32(esi, (eax));
                if fl_a != fl_b { pc = 0x5E5952; continue; }
                pc = 0x5E5938;
                continue;
            }
            0x5E5938 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E593D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b32(&mut r) { self.gen_bt.push(0x5E593D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E5725, 0x5E593D);
                self.m.w32(eax, (ebx));
                { let v = (self.m.r32(esi) | 0xFFFFFFFF); self.m.w32(esi, v); }
                fl_a = self.m.r32(esi); fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E5947);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5E5947); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E5725, 0x5E5947);
                self.m.w32(eax, (0x18));
                pc = 0x5E59E0;
                continue;
            }
            0x5E5952 => {
                eax = self.m.r32(ebp.wrapping_add(8));
                edi = self.m.r32(0x61A388);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_sub(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(eax, (1));
                { let v = self.m.r32(ebp.wrapping_sub(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(0x34);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_sub(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_sub(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E5977);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5E5977); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E5725, 0x5E5977);
                fl_a = eax; fl_b = 0xFFFFFFFF;
                self.m.w32(ebp.wrapping_sub(0x1C), (eax));
                if fl_a != fl_b { pc = 0x5E59EC; continue; }
                pc = 0x5E597F;
                continue;
            }
            0x5E597F => {
                ecx = self.m.r32(ebp.wrapping_sub(8));
                eax = 0xC0000000;
                ecx = ecx & eax;
                fl_a = ecx; fl_b = 0;
                fl_a = ecx; fl_b = eax;
                if fl_a != fl_b { pc = 0x5E59B8; continue; }
                pc = 0x5E598D;
                continue;
            }
            0x5E598D => {
                fl_a = (((self.m.r8(ebp.wrapping_add(0x10)) as u32) & 1) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5E59B8; continue; }
                pc = 0x5E5993;
                continue;
            }
            0x5E5993 => {
                { let v = (self.m.r32(ebp.wrapping_sub(8)) & 0x7FFFFFFF); self.m.w32(ebp.wrapping_sub(8), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(8)); fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_sub(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(0x34);
                { let v = self.m.r32(ebp.wrapping_sub(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_sub(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_sub(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E59B0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5E59B0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E5725, 0x5E59B0);
                fl_a = eax; fl_b = 0xFFFFFFFF;
                self.m.w32(ebp.wrapping_sub(0x1C), (eax));
                if fl_a != fl_b { pc = 0x5E59EC; continue; }
                pc = 0x5E59B8;
                continue;
            }
            0x5E59B8 => {
                esi = self.m.r32(esi);
                eax = esi;
                esi = esi & 0x1F;
                fl_a = esi; fl_b = 0;
                esi = esi.wrapping_mul(0x38);
                fl_c = (((eax as i32) >> (5 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (5 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                eax = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x8C3000));
                eax = eax.wrapping_add(esi.wrapping_mul(1)).wrapping_add(4);
                { let v = ((self.m.r8(eax) as u32) & 0xFE) as u8; self.m.w8(eax, v); }
                fl_a = (((self.m.r8(eax) as u32)) & 0xFF); fl_b = 0;
                let tgt = self.m.r32(0x61A3DC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E59D9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5E59D9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E5725, 0x5E59D9);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E59DF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b45(&mut r) { self.gen_bt.push(0x5E59DF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E5725, 0x5E59DF);
                pc = 0x5E59DF;
                continue;
            }
            0x5E59DF => {
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5E59E0;
                continue;
            }
            0x5E59E0 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E59E5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5E59E5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E5725, 0x5E59E5);
                eax = self.m.r32(eax);
                pc = 0x5E5E79;
                continue;
            }
            0x5E59EC => {
                { let v = self.m.r32(ebp.wrapping_sub(0x1C)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A2D0);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E59F5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5E59F5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E5725, 0x5E59F5);
                fl_a = eax; fl_b = ebx;
                if fl_a != fl_b { pc = 0x5E5A3D; continue; }
                pc = 0x5E59F9;
                continue;
            }
            0x5E59F9 => {
                esi = self.m.r32(esi);
                eax = esi;
                esi = esi & 0x1F;
                fl_a = esi; fl_b = 0;
                esi = esi.wrapping_mul(0x38);
                fl_c = (((eax as i32) >> (5 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (5 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                eax = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x8C3000));
                eax = eax.wrapping_add(esi.wrapping_mul(1)).wrapping_add(4);
                { let v = ((self.m.r8(eax) as u32) & 0xFE) as u8; self.m.w8(eax, v); }
                fl_a = (((self.m.r8(eax) as u32)) & 0xFF); fl_b = 0;
                let tgt = self.m.r32(0x61A3DC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E5A1A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5E5A1A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E5725, 0x5E5A1A);
                esi = eax;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E5A22);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b45(&mut r) { self.gen_bt.push(0x5E5A22); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E5725, 0x5E5A22);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                { let v = self.m.r32(ebp.wrapping_sub(0x1C)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A378);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E5A2C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5E5A2C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E5725, 0x5E5A2C);
                fl_a = esi; fl_b = ebx;
                if fl_a != fl_b { pc = 0x5E59E0; continue; }
                pc = 0x5E5A30;
                continue;
            }
            0x5E5A30 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E5A35);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5E5A35); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E5725, 0x5E5A35);
                self.m.w32(eax, (0xD));
                pc = 0x5E59E0;
                continue;
            }
            0x5E5A3D => {
                fl_a = eax; fl_b = 2;
                if fl_a != fl_b { pc = 0x5E5A48; continue; }
                pc = 0x5E5A42;
                continue;
            }
            0x5E5A42 => {
                { let v = ((self.m.r8(ebp.wrapping_sub(1)) as u32) | 0x40) as u8; self.m.w8(ebp.wrapping_sub(1), v); }
                fl_a = (((self.m.r8(ebp.wrapping_sub(1)) as u32)) & 0xFF); fl_b = 0;
                pc = 0x5E5A51;
                continue;
            }
            0x5E5A48 => {
                fl_a = eax; fl_b = 3;
                if fl_a != fl_b { pc = 0x5E5A51; continue; }
                pc = 0x5E5A4D;
                continue;
            }
            0x5E5A4D => {
                { let v = ((self.m.r8(ebp.wrapping_sub(1)) as u32) | 8) as u8; self.m.w8(ebp.wrapping_sub(1), v); }
                fl_a = (((self.m.r8(ebp.wrapping_sub(1)) as u32)) & 0xFF); fl_b = 0;
                pc = 0x5E5A51;
                continue;
            }
            0x5E5A51 => {
                { let v = self.m.r32(ebp.wrapping_sub(0x1C)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esi); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E5A5B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d7175(&mut r) { self.gen_bt.push(0x5E5A5B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E5725, 0x5E5A5B);
                eax = self.m.r32(esi);
                edx = eax;
                eax = eax & 0x1F;
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_mul(0x38);
                fl_c = (((edx as i32) >> (5 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (5 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = self.m.r32(edx.wrapping_mul(4).wrapping_add(0x8C3000));
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = (ecx & !0xFF) | (((self.m.r8(ebp.wrapping_sub(1)) as u32)) & 0xFF);
                ecx = (ecx & !0xFF) | (((ecx & 0xFF) | 1) & 0xFF);
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(4), ((ecx & 0xFF)) as u8);
                eax = self.m.r32(esi);
                edx = eax;
                eax = eax & 0x1F;
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_mul(0x38);
                fl_c = (((edx as i32) >> (5 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (5 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = self.m.r32(edx.wrapping_mul(4).wrapping_add(0x8C3000));
                eax = edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x24);
                { let v = ((self.m.r8(eax) as u32) & 0x80) as u8; self.m.w8(eax, v); }
                fl_a = (((self.m.r8(eax) as u32)) & 0xFF); fl_b = 0;
                self.m.w8(ebp.wrapping_sub(3), ((ecx & 0xFF)) as u8);
                { let v = ((self.m.r8(ebp.wrapping_sub(3)) as u32) & 0x48) as u8; self.m.w8(ebp.wrapping_sub(3), v); }
                fl_a = (((self.m.r8(ebp.wrapping_sub(3)) as u32)) & 0xFF); fl_b = 0;
                self.m.w8(ebp.wrapping_sub(1), ((ecx & 0xFF)) as u8);
                if fl_a != 0 { pc = 0x5E5B26; continue; }
                pc = 0x5E5AA6;
                continue;
            }
            0x5E5AA6 => {
                fl_a = (((ecx & 0xFF) & 0x80) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5E5BF6; continue; }
                pc = 0x5E5AAF;
                continue;
            }
            0x5E5AAF => {
                fl_a = (((self.m.r8(ebp.wrapping_add(0x10)) as u32) & 2) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5E5B26; continue; }
                pc = 0x5E5AB5;
                continue;
            }
            0x5E5AB5 => {
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = edi | 0xFFFFFFFF;
                fl_a = edi; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esi); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E5AC2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e3f62(&mut r) { self.gen_bt.push(0x5E5AC2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E5725, 0x5E5AC2);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = eax; fl_b = edi;
                self.m.w32(ebp.wrapping_sub(0x18), (eax));
                if fl_a != fl_b { pc = 0x5E5AE5; continue; }
                pc = 0x5E5ACC;
                continue;
            }
            0x5E5ACC => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E5AD1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b32(&mut r) { self.gen_bt.push(0x5E5AD1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E5725, 0x5E5AD1);
                fl_a = self.m.r32(eax); fl_b = 0x83;
                if fl_a == fl_b { pc = 0x5E5B26; continue; }
                pc = 0x5E5AD9;
                continue;
            }
            0x5E5AD9 => {
                { let v = self.m.r32(esi); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E5AE0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e40b0(&mut r) { self.gen_bt.push(0x5E5AE0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E5725, 0x5E5AE0);
                pc = 0x5E59DF;
                continue;
            }
            0x5E5AE5 => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(4);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esi); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w8(ebp.wrapping_sub(4), ((ebx & 0xFF)) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E5AF5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e4a9c(&mut r) { self.gen_bt.push(0x5E5AF5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E5725, 0x5E5AF5);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5E5B16; continue; }
                pc = 0x5E5AFC;
                continue;
            }
            0x5E5AFC => {
                fl_a = (((self.m.r8(ebp.wrapping_sub(4)) as u32)) & 0xFF); fl_b = ((0x1A) & 0xFF);
                if fl_a != fl_b { pc = 0x5E5B16; continue; }
                pc = 0x5E5B02;
                continue;
            }
            0x5E5B02 => {
                eax = self.m.r32(ebp.wrapping_sub(0x18));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esi); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E5B0F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5eda61(&mut r) { self.gen_bt.push(0x5E5B0F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E5725, 0x5E5B0F);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = eax; fl_b = edi;
                if fl_a == fl_b { pc = 0x5E5AD9; continue; }
                pc = 0x5E5B16;
                continue;
            }
            0x5E5B16 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esi); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E5B1F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e3f62(&mut r) { self.gen_bt.push(0x5E5B1F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E5725, 0x5E5B1F);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = eax; fl_b = edi;
                if fl_a == fl_b { pc = 0x5E5AD9; continue; }
                pc = 0x5E5B26;
                continue;
            }
            0x5E5B26 => {
                fl_a = (((self.m.r8(ebp.wrapping_sub(1)) as u32) & 0x80) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5E5BF6; continue; }
                pc = 0x5E5B30;
                continue;
            }
            0x5E5B30 => {
                ecx = 0x74000;
                fl_a = self.m.r32(ebp.wrapping_add(0x10)) & ecx; fl_b = 0;
                edi = 0x4000;
                if fl_a != 0 { pc = 0x5E5B4E; continue; }
                pc = 0x5E5B3F;
                continue;
            }
            0x5E5B3F => {
                eax = self.m.r32(ebp.wrapping_sub(0x24));
                eax = eax & ecx;
                fl_a = eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5E5B4B; continue; }
                pc = 0x5E5B46;
                continue;
            }
            0x5E5B46 => {
                { let v = (self.m.r32(ebp.wrapping_add(0x10)) | edi); self.m.w32(ebp.wrapping_add(0x10), v); }
                fl_a = self.m.r32(ebp.wrapping_add(0x10)); fl_b = 0;
                pc = 0x5E5B4E;
                continue;
            }
            0x5E5B4B => {
                { let v = (self.m.r32(ebp.wrapping_add(0x10)) | eax); self.m.w32(ebp.wrapping_add(0x10), v); }
                fl_a = self.m.r32(ebp.wrapping_add(0x10)); fl_b = 0;
                pc = 0x5E5B4E;
                continue;
            }
            0x5E5B4E => {
                eax = self.m.r32(ebp.wrapping_add(0x10));
                eax = eax & ecx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edi;
                if fl_a == fl_b { pc = 0x5E5B9B; continue; }
                pc = 0x5E5B57;
                continue;
            }
            0x5E5B57 => {
                fl_a = eax; fl_b = 0x10000;
                if fl_a == fl_b { pc = 0x5E5B87; continue; }
                pc = 0x5E5B5E;
                continue;
            }
            0x5E5B5E => {
                fl_a = eax; fl_b = 0x14000;
                if fl_a == fl_b { pc = 0x5E5B87; continue; }
                pc = 0x5E5B65;
                continue;
            }
            0x5E5B65 => {
                fl_a = eax; fl_b = 0x20000;
                if fl_a == fl_b { pc = 0x5E5B95; continue; }
                pc = 0x5E5B6C;
                continue;
            }
            0x5E5B6C => {
                fl_a = eax; fl_b = 0x24000;
                if fl_a == fl_b { pc = 0x5E5B95; continue; }
                pc = 0x5E5B73;
                continue;
            }
            0x5E5B73 => {
                fl_a = eax; fl_b = 0x40000;
                if fl_a == fl_b { pc = 0x5E5B81; continue; }
                pc = 0x5E5B7A;
                continue;
            }
            0x5E5B7A => {
                fl_a = eax; fl_b = 0x44000;
                if fl_a != fl_b { pc = 0x5E5B9E; continue; }
                pc = 0x5E5B81;
                continue;
            }
            0x5E5B81 => {
                self.m.w8(ebp.wrapping_sub(2), (1) as u8);
                pc = 0x5E5B9E;
                continue;
            }
            0x5E5B87 => {
                ecx = self.m.r32(ebp.wrapping_add(0x10));
                eax = 0x301;
                ecx = ecx & eax;
                fl_a = ecx; fl_b = 0;
                fl_a = ecx; fl_b = eax;
                if fl_a != fl_b { pc = 0x5E5B9E; continue; }
                pc = 0x5E5B95;
                continue;
            }
            0x5E5B95 => {
                self.m.w8(ebp.wrapping_sub(2), (2) as u8);
                pc = 0x5E5B9E;
                continue;
            }
            0x5E5B9B => {
                self.m.w8(ebp.wrapping_sub(2), ((ebx & 0xFF)) as u8);
                pc = 0x5E5B9E;
                continue;
            }
            0x5E5B9E => {
                fl_a = self.m.r32(ebp.wrapping_add(0x10)) & 0x70000; fl_b = 0;
                if fl_a == 0 { pc = 0x5E5BF6; continue; }
                pc = 0x5E5BA7;
                continue;
            }
            0x5E5BA7 => {
                fl_a = (((self.m.r8(ebp.wrapping_sub(1)) as u32) & 0x40) & 0xFF); fl_b = 0;
                self.m.w32(ebp.wrapping_sub(0x18), (ebx));
                if fl_a != 0 { pc = 0x5E5BF6; continue; }
                pc = 0x5E5BB0;
                continue;
            }
            0x5E5BB0 => {
                eax = self.m.r32(ebp.wrapping_sub(8));
                ecx = 0xC0000000;
                eax = eax & ecx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = 0x40000000;
                if fl_a == fl_b { pc = 0x5E5D50; continue; }
                pc = 0x5E5BC5;
                continue;
            }
            0x5E5BC5 => {
                fl_a = eax; fl_b = 0x80000000;
                if fl_a == fl_b { pc = 0x5E5D17; continue; }
                pc = 0x5E5BD0;
                continue;
            }
            0x5E5BD0 => {
                fl_a = eax; fl_b = ecx;
                if fl_a != fl_b { pc = 0x5E5BF6; continue; }
                pc = 0x5E5BD4;
                continue;
            }
            0x5E5BD4 => {
                eax = self.m.r32(ebp.wrapping_sub(0x14));
                fl_a = eax; fl_b = ebx;
                if fl_a <= fl_b { pc = 0x5E5BF6; continue; }
                pc = 0x5E5BDB;
                continue;
            }
            0x5E5BDB => {
                fl_a = eax; fl_b = 2;
                if fl_a <= fl_b { pc = 0x5E5DF8; continue; }
                pc = 0x5E5BE4;
                continue;
            }
            0x5E5BE4 => {
                fl_a = eax; fl_b = 4;
                if fl_a <= fl_b { pc = 0x5E5CE9; continue; }
                pc = 0x5E5BED;
                continue;
            }
            0x5E5BED => {
                fl_a = eax; fl_b = 5;
                if fl_a == fl_b { pc = 0x5E5DF8; continue; }
                pc = 0x5E5BF6;
                continue;
            }
            0x5E5BF6 => {
                eax = self.m.r32(esi);
                ecx = eax;
                eax = eax & 0x1F;
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_mul(0x38);
                fl_c = (((ecx as i32) >> (5 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (5 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                ecx = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x8C3000));
                eax = ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x24);
                ecx = (ecx & !0xFF) | (((self.m.r8(eax) as u32)) & 0xFF);
                ecx = (ecx & !0xFF) | (((ecx & 0xFF) ^ (self.m.r8(ebp.wrapping_sub(2)) as u32)) & 0xFF);
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = 0;
                ecx = (ecx & !0xFF) | (((ecx & 0xFF) & 0x7F) & 0xFF);
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = 0;
                { let v = ((self.m.r8(eax) as u32) ^ (ecx & 0xFF)) as u8; self.m.w8(eax, v); }
                fl_a = (((self.m.r8(eax) as u32)) & 0xFF); fl_b = 0;
                eax = self.m.r32(esi);
                ecx = eax;
                eax = eax & 0x1F;
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_mul(0x38);
                fl_c = (((ecx as i32) >> (5 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (5 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                ecx = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x8C3000));
                eax = ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x24);
                ecx = self.m.r32(ebp.wrapping_add(0x10));
                edx = (edx & !0xFF) | (((self.m.r8(eax) as u32)) & 0xFF);
                fl_c = (ecx >> (16 - 1)) & 1;
                ecx = (ecx >> (0x10 & 31));
                fl_a = ecx; fl_b = 0;
                fl_c = (((((ecx & 0xFF)) & 0xFF) as u64) >> (8 - 7)) as u32 & 1;
                ecx = (ecx & !0xFF) | (((ecx & 0xFF).wrapping_shl(7 & 31)) & 0xFF);
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = 0;
                edx = (edx & !0xFF) | (((edx & 0xFF) & 0x7F) & 0xFF);
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = 0;
                ecx = (ecx & !0xFF) | (((ecx & 0xFF) | (edx & 0xFF)) & 0xFF);
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = (((self.m.r8(ebp.wrapping_sub(3)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                self.m.w8(eax, ((ecx & 0xFF)) as u8);
                if fl_a != fl_b { pc = 0x5E5C68; continue; }
                pc = 0x5E5C47;
                continue;
            }
            0x5E5C47 => {
                fl_a = (((self.m.r8(ebp.wrapping_add(0x10)) as u32) & 8) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5E5C68; continue; }
                pc = 0x5E5C4D;
                continue;
            }
            0x5E5C4D => {
                eax = self.m.r32(esi);
                ecx = eax;
                eax = eax & 0x1F;
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_mul(0x38);
                fl_c = (((ecx as i32) >> (5 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (5 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                ecx = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x8C3000));
                eax = ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(4);
                { let v = ((self.m.r8(eax) as u32) | 0x20) as u8; self.m.w8(eax, v); }
                fl_a = (((self.m.r8(eax) as u32)) & 0xFF); fl_b = 0;
                pc = 0x5E5C68;
                continue;
            }
            0x5E5C68 => {
                edi = self.m.r32(ebp.wrapping_sub(8));
                eax = 0xC0000000;
                ecx = edi;
                ecx = ecx & eax;
                fl_a = ecx; fl_b = 0;
                fl_a = ecx; fl_b = eax;
                if fl_a != fl_b { pc = 0x5E5E77; continue; }
                pc = 0x5E5C7C;
                continue;
            }
            0x5E5C7C => {
                fl_a = (((self.m.r8(ebp.wrapping_add(0x10)) as u32) & 1) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5E5E77; continue; }
                pc = 0x5E5C86;
                continue;
            }
            0x5E5C86 => {
                { let v = self.m.r32(ebp.wrapping_sub(0x1C)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A378);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E5C8F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5E5C8F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E5725, 0x5E5C8F);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_sub(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(0x34);
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_sub(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = edi & 0x7FFFFFFF;
                fl_a = edi; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A388);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E5CAC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5E5CAC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E5725, 0x5E5CAC);
                fl_a = eax; fl_b = 0xFFFFFFFF;
                if fl_a != fl_b { pc = 0x5E5E60; continue; }
                pc = 0x5E5CB5;
                continue;
            }
            0x5E5CB5 => {
                let tgt = self.m.r32(0x61A3DC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E5CBB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5E5CBB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E5725, 0x5E5CBB);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E5CC1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b45(&mut r) { self.gen_bt.push(0x5E5CC1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E5725, 0x5E5CC1);
                eax = self.m.r32(esi);
                ecx = eax;
                eax = eax & 0x1F;
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_mul(0x38);
                fl_c = (((ecx as i32) >> (5 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (5 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                ecx = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x8C3000));
                eax = ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(4);
                { let v = ((self.m.r8(eax) as u32) & 0xFE) as u8; self.m.w8(eax, v); }
                fl_a = (((self.m.r8(eax) as u32)) & 0xFF); fl_b = 0;
                { let v = self.m.r32(esi); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E5CE3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d71f2(&mut r) { self.gen_bt.push(0x5E5CE3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E5725, 0x5E5CE3);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5E59DF;
                continue;
            }
            0x5E5CE9 => {
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esi); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E5CF4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e53b4(&mut r) { self.gen_bt.push(0x5E5CF4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E5725, 0x5E5CF4);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                eax = eax | edx;
                fl_a = eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5E5DF8; continue; }
                pc = 0x5E5CFF;
                continue;
            }
            0x5E5CFF => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esi); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E5D09);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e53b4(&mut r) { self.gen_bt.push(0x5E5D09); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E5725, 0x5E5D09);
                eax = eax & edx;
                fl_a = eax; fl_b = 0;
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                fl_a = eax; fl_b = 0xFFFFFFFF;
                if fl_a == fl_b { pc = 0x5E5AD9; continue; }
                pc = 0x5E5D17;
                continue;
            }
            0x5E5D17 => {
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(0x18);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esi); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E5D24);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e4a9c(&mut r) { self.gen_bt.push(0x5E5D24); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E5725, 0x5E5D24);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = eax; fl_b = 0xFFFFFFFF;
                if fl_a == fl_b { pc = 0x5E5AD9; continue; }
                pc = 0x5E5D30;
                continue;
            }
            0x5E5D30 => {
                fl_a = eax; fl_b = 2;
                if fl_a == fl_b { pc = 0x5E5D9C; continue; }
                pc = 0x5E5D35;
                continue;
            }
            0x5E5D35 => {
                fl_a = eax; fl_b = 3;
                if fl_a != fl_b { pc = 0x5E5DEA; continue; }
                pc = 0x5E5D3E;
                continue;
            }
            0x5E5D3E => {
                fl_a = self.m.r32(ebp.wrapping_sub(0x18)); fl_b = 0xBFBBEF;
                if fl_a != fl_b { pc = 0x5E5D9C; continue; }
                pc = 0x5E5D47;
                continue;
            }
            0x5E5D47 => {
                self.m.w8(ebp.wrapping_sub(2), (1) as u8);
                pc = 0x5E5BF6;
                continue;
            }
            0x5E5D50 => {
                eax = self.m.r32(ebp.wrapping_sub(0x14));
                fl_a = eax; fl_b = ebx;
                if fl_a <= fl_b { pc = 0x5E5BF6; continue; }
                pc = 0x5E5D5B;
                continue;
            }
            0x5E5D5B => {
                fl_a = eax; fl_b = 2;
                if fl_a <= fl_b { pc = 0x5E5DF8; continue; }
                pc = 0x5E5D64;
                continue;
            }
            0x5E5D64 => {
                fl_a = eax; fl_b = 4;
                if fl_a > fl_b { pc = 0x5E5BED; continue; }
                pc = 0x5E5D6D;
                continue;
            }
            0x5E5D6D => {
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esi); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E5D78);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e53b4(&mut r) { self.gen_bt.push(0x5E5D78); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E5725, 0x5E5D78);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                eax = eax | edx;
                fl_a = eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5E5DF8; continue; }
                pc = 0x5E5D7F;
                continue;
            }
            0x5E5D7F => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esi); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E5D89);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e53b4(&mut r) { self.gen_bt.push(0x5E5D89); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E5725, 0x5E5D89);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                eax = eax & edx;
                fl_a = eax; fl_b = 0;
                pc = 0x5E5D8E;
                continue;
            }
            0x5E5D8E => {
                fl_a = eax; fl_b = 0xFFFFFFFF;
                if fl_a != fl_b { pc = 0x5E5BF6; continue; }
                pc = 0x5E5D97;
                continue;
            }
            0x5E5D97 => {
                pc = 0x5E5AD9;
                continue;
            }
            0x5E5D9C => {
                eax = self.m.r32(ebp.wrapping_sub(0x18));
                eax = eax & 0xFFFF;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = 0xFFFE;
                if fl_a != fl_b { pc = 0x5E5DC4; continue; }
                pc = 0x5E5DAB;
                continue;
            }
            0x5E5DAB => {
                { let v = self.m.r32(esi); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E5DB2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e40b0(&mut r) { self.gen_bt.push(0x5E5DB2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E5725, 0x5E5DB2);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E5DB8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5E5DB8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E5725, 0x5E5DB8);
                { let v = 0x16; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(eax, (esi));
                pc = 0x5E5DBD;
                continue;
            }
            0x5E5DBD => {
                eax = esi;
                pc = 0x5E5E79;
                continue;
            }
            0x5E5DC4 => {
                fl_a = eax; fl_b = 0xFEFF;
                if fl_a != fl_b { pc = 0x5E5DEA; continue; }
                pc = 0x5E5DCB;
                continue;
            }
            0x5E5DCB => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esi); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E5DD5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e3f62(&mut r) { self.gen_bt.push(0x5E5DD5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E5725, 0x5E5DD5);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = eax; fl_b = 0xFFFFFFFF;
                if fl_a == fl_b { pc = 0x5E5AD9; continue; }
                pc = 0x5E5DE1;
                continue;
            }
            0x5E5DE1 => {
                self.m.w8(ebp.wrapping_sub(2), (2) as u8);
                pc = 0x5E5BF6;
                continue;
            }
            0x5E5DEA => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esi); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E5DF3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e3f62(&mut r) { self.gen_bt.push(0x5E5DF3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E5725, 0x5E5DF3);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x5E5D8E;
                continue;
            }
            0x5E5DF8 => {
                eax = (((self.m.r8(ebp.wrapping_sub(2)) as u32) as u8 as i8 as i32) as u32);
                edi = 0;
                fl_a = 0; fl_b = 0;
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5E5E18; continue; }
                pc = 0x5E5E01;
                continue;
            }
            0x5E5E01 => {
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5E5BF6; continue; }
                pc = 0x5E5E08;
                continue;
            }
            0x5E5E08 => {
                self.m.w32(ebp.wrapping_sub(0x18), (0xFEFF));
                self.m.w32(ebp.wrapping_sub(0x14), (2));
                pc = 0x5E5E26;
                continue;
            }
            0x5E5E18 => {
                self.m.w32(ebp.wrapping_sub(0x18), (0xBFBBEF));
                self.m.w32(ebp.wrapping_sub(0x14), (3));
                pc = 0x5E5E26;
                continue;
            }
            0x5E5E26 => {
                eax = self.m.r32(ebp.wrapping_sub(0x14));
                fl_a = eax; fl_b = edi;
                eax = eax.wrapping_sub(edi);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_add(edi.wrapping_mul(1)).wrapping_sub(0x18);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esi); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E5E38);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e3da5(&mut r) { self.gen_bt.push(0x5E5E38); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E5725, 0x5E5E38);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = eax; fl_b = 0xFFFFFFFF;
                if fl_a == fl_b { pc = 0x5E5E4C; continue; }
                pc = 0x5E5E40;
                continue;
            }
            0x5E5E40 => {
                let addo = eax;
                edi = edi.wrapping_add(eax);
                fl_a = edi; fl_b = addo;
                fl_a = self.m.r32(ebp.wrapping_sub(0x14)); fl_b = edi;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5E5E26; continue; }
                pc = 0x5E5E47;
                continue;
            }
            0x5E5E47 => {
                pc = 0x5E5BF6;
                continue;
            }
            0x5E5E4C => {
                { let v = self.m.r32(esi); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E5E53);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e40b0(&mut r) { self.gen_bt.push(0x5E5E53); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E5725, 0x5E5E53);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E5E59);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5E5E59); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E5725, 0x5E5E59);
                eax = self.m.r32(eax);
                self.m.w32(ebp.wrapping_sub(0x20), (eax));
                pc = 0x5E5E79;
                continue;
            }
            0x5E5E60 => {
                esi = self.m.r32(esi);
                ecx = esi;
                fl_c = (((ecx as i32) >> (5 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (5 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                ecx = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x8C3000));
                esi = esi & 0x1F;
                fl_a = esi; fl_b = 0;
                esi = esi.wrapping_mul(0x38);
                self.m.w32(esi.wrapping_add(ecx.wrapping_mul(1)), (eax));
                pc = 0x5E5E77;
                continue;
            }
            0x5E5E77 => {
                eax = ebx;
                pc = 0x5E5E79;
                continue;
            }
            0x5E5E79 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

    /// WA 0x5e5e7e (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5e5e7e(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5E5E7E, 0);
        let mut pc = 0x5E5E7Eu32;
        loop {
            match pc {
            0x5E5E7E => {
                { let v = 0x14; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x6819C8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E5E8A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d99ac(&mut r) { self.gen_bt.push(0x5E5E8A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E5E7E, 0x5E5E8A);
                esi = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(ebp.wrapping_sub(0x1C), (esi));
                eax = 0;
                fl_a = 0; fl_b = 0;
                edi = self.m.r32(ebp.wrapping_add(0x18));
                fl_a = edi; fl_b = esi;
                eax = (eax & !0xFF) | (((fl_a != fl_b) as u32) & 0xFF);
                fl_a = eax; fl_b = esi;
                if fl_a != fl_b { pc = 0x5E5EB8; continue; }
                pc = 0x5E5E9D;
                continue;
            }
            0x5E5E9D => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E5EA2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5E5EA2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E5E7E, 0x5E5EA2);
                { let v = 0x16; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(eax, (edi));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E5EB1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1150(&mut r) { self.gen_bt.push(0x5E5EB1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E5E7E, 0x5E5EB1);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                eax = edi;
                pc = 0x5E5F11;
                continue;
            }
            0x5E5EB8 => {
                { let v = (self.m.r32(edi) | 0xFFFFFFFF); self.m.w32(edi, v); }
                fl_a = self.m.r32(edi); fl_b = 0;
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ebp.wrapping_add(8)); fl_b = esi;
                eax = (eax & !0xFF) | (((fl_a != fl_b) as u32) & 0xFF);
                fl_a = eax; fl_b = esi;
                if fl_a == fl_b { pc = 0x5E5E9D; continue; }
                pc = 0x5E5EC7;
                continue;
            }
            0x5E5EC7 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x1C)); fl_b = esi;
                if fl_a == fl_b { pc = 0x5E5EDB; continue; }
                pc = 0x5E5ECC;
                continue;
            }
            0x5E5ECC => {
                eax = self.m.r32(ebp.wrapping_add(0x14));
                eax = eax & 0xFFFFFE7F;
                fl_a = eax; fl_b = 0;
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                eax = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5E5E9D; continue; }
                pc = 0x5E5EDB;
                continue;
            }
            0x5E5EDB => {
                self.m.w32(ebp.wrapping_sub(4), (esi));
                { let v = self.m.r32(ebp.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(0x1C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E5EF5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e5725(&mut r) { self.gen_bt.push(0x5E5EF5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E5E7E, 0x5E5EF5);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                self.m.w32(ebp.wrapping_sub(0x20), (eax));
                self.m.w32(ebp.wrapping_sub(4), (0xFFFFFFFE));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E5F07);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e5f1c(&mut r) { self.gen_bt.push(0x5E5F07); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E5E7E, 0x5E5F07);
                eax = self.m.r32(ebp.wrapping_sub(0x20));
                fl_a = eax; fl_b = esi;
                if fl_a == fl_b { pc = 0x5E5F11; continue; }
                pc = 0x5E5F0E;
                continue;
            }
            0x5E5F0E => {
                { let v = (self.m.r32(edi) | 0xFFFFFFFF); self.m.w32(edi, v); }
                fl_a = self.m.r32(edi); fl_b = 0;
                pc = 0x5E5F11;
                continue;
            }
            0x5E5F11 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E5F16);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d99f1(&mut r) { self.gen_bt.push(0x5E5F16); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E5E7E, 0x5E5F16);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5e5f1c (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5e5f1c(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5E5F1C, 0);
        let mut pc = 0x5E5F1Cu32;
        loop {
            match pc {
            0x5E5F1C => {
                fl_a = self.m.r32(ebp.wrapping_sub(0x1C)); fl_b = esi;
                if fl_a == fl_b { pc = 0x5E5F49; continue; }
                pc = 0x5E5F21;
                continue;
            }
            0x5E5F21 => {
                fl_a = self.m.r32(ebp.wrapping_sub(0x20)); fl_b = esi;
                if fl_a == fl_b { pc = 0x5E5F41; continue; }
                pc = 0x5E5F26;
                continue;
            }
            0x5E5F26 => {
                eax = self.m.r32(edi);
                ecx = eax;
                fl_c = (((ecx as i32) >> (5 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (5 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                eax = eax & 0x1F;
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_mul(0x38);
                ecx = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x8C3000));
                eax = ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(4);
                { let v = ((self.m.r8(eax) as u32) & 0xFE) as u8; self.m.w8(eax, v); }
                fl_a = (((self.m.r8(eax) as u32)) & 0xFF); fl_b = 0;
                pc = 0x5E5F41;
                continue;
            }
            0x5E5F41 => {
                { let v = self.m.r32(edi); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E5F48);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d7384(&mut r) { self.gen_bt.push(0x5E5F48); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E5F1C, 0x5E5F48);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5E5F49;
                continue;
            }
            0x5E5F49 => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5e5f4a (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5e5f4a(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5E5F4A, 0);
        let mut pc = 0x5E5F4Au32;
        loop {
            match pc {
            0x5E5F4A => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x18)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E5F63);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e5e7e(&mut r) { self.gen_bt.push(0x5E5F63); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E5F4A, 0x5E5F63);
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

    /// WA 0x5e67ac (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5e67ac(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5E67AC, 0);
        let mut pc = 0x5E67ACu32;
        loop {
            match pc {
            0x5E67AC => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = 0xFFFF;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x133F; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E67C2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e72ac(&mut r) { self.gen_bt.push(0x5E67C2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E67AC, 0x5E67C2);
                edi = eax;
                eax = self.m.r32(ebp.wrapping_add(0xE));
                eax = (eax & !0xFFFF) | (((eax & 0xFFFF) & 0x7FF0) & 0xFFFF);
                fl_a = (((eax & 0xFFFF)) & 0xFFFF); fl_b = 0;
                fl_a = (((eax & 0xFFFF)) & 0xFFFF); fl_b = ((0x7FF0) & 0xFFFF);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a != fl_b { pc = 0x5E684D; continue; }
                pc = 0x5E67D3;
                continue;
            }
            0x5E67D3 => {
                { let v = ({ let a = ebp.wrapping_add(8); f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); self.fpu.push(v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = (self.fpu[self.fpu.len() - 1 - 0]).to_bits(); let a = esp; self.m.w32(a, v as u32); self.m.w32(a.wrapping_add(4), (v >> 32) as u32); }
                self.fpu.pop();
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E67E0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e6984(&mut r) { self.gen_bt.push(0x5E67E0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E67AC, 0x5E67E0);
                fl_a = eax & eax; fl_b = 0;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if (fl_a as i32) <= 0 { pc = 0x5E681E; continue; }
                pc = 0x5E67E6;
                continue;
            }
            0x5E67E6 => {
                fl_a = eax; fl_b = 2;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5E6810; continue; }
                pc = 0x5E67EB;
                continue;
            }
            0x5E67EB => {
                fl_a = eax; fl_b = 3;
                if fl_a != fl_b { pc = 0x5E681E; continue; }
                pc = 0x5E67F0;
                continue;
            }
            0x5E67F0 => {
                { let v = (self.m.r32(ebp.wrapping_add(0x10)) as i32 as f64); self.fpu.push(v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esp; fl_b = 0x10;
                esp = esp.wrapping_sub(0x10);
                { let v = (self.fpu[self.fpu.len() - 1 - 0]).to_bits(); let a = esp.wrapping_add(8); self.m.w32(a, v as u32); self.m.w32(a.wrapping_add(4), (v >> 32) as u32); }
                self.fpu.pop();
                { let v = ({ let a = ebp.wrapping_add(8); f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); self.fpu.push(v); }
                { let v = (self.fpu[self.fpu.len() - 1 - 0]).to_bits(); let a = esp; self.m.w32(a, v as u32); self.m.w32(a.wrapping_add(4), (v >> 32) as u32); }
                self.fpu.pop();
                { let v = 0x19; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E6808);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e70b0(&mut r) { self.gen_bt.push(0x5E6808); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E67AC, 0x5E6808);
                let addo = 0x18;
                esp = esp.wrapping_add(0x18);
                fl_a = esp; fl_b = addo;
                pc = 0x5E6956;
                continue;
            }
            0x5E6810 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E6817);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e72ac(&mut r) { self.gen_bt.push(0x5E6817); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E67AC, 0x5E6817);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5E6953;
                continue;
            }
            0x5E681E => {
                { let v = ({ let a = ebp.wrapping_add(8); f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); self.fpu.push(v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.fpu[self.fpu.len() - 1 - 0] + ({ let a = 0x6796D0; f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); let n = self.fpu.len(); self.fpu[n - 1] = v; }
                fl_a = esp; fl_b = 0x18;
                esp = esp.wrapping_sub(0x18);
                { let v = (self.fpu[self.fpu.len() - 1 - 0]).to_bits(); let a = esp.wrapping_add(0x10); self.m.w32(a, v as u32); self.m.w32(a.wrapping_add(4), (v >> 32) as u32); }
                self.fpu.pop();
                { let v = (self.m.r32(ebp.wrapping_add(0x10)) as i32 as f64); self.fpu.push(v); }
                { let v = (self.fpu[self.fpu.len() - 1 - 0]).to_bits(); let a = esp.wrapping_add(8); self.m.w32(a, v as u32); self.m.w32(a.wrapping_add(4), (v >> 32) as u32); }
                self.fpu.pop();
                { let v = ({ let a = ebp.wrapping_add(8); f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); self.fpu.push(v); }
                { let v = (self.fpu[self.fpu.len() - 1 - 0]).to_bits(); let a = esp; self.m.w32(a, v as u32); self.m.w32(a.wrapping_add(4), (v >> 32) as u32); }
                self.fpu.pop();
                { let v = 0x19; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5E6840;
                continue;
            }
            0x5E6840 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E6845);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e71c9(&mut r) { self.gen_bt.push(0x5E6845); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E67AC, 0x5E6845);
                let addo = 0x24;
                esp = esp.wrapping_add(0x24);
                fl_a = esp; fl_b = addo;
                pc = 0x5E6956;
                continue;
            }
            0x5E684D => {
                self.fpu.push(0.0);
                { let a = self.fpu[self.fpu.len() - 1 - 0]; let b = ({ let a = ebp.wrapping_add(8); f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); self.fpu_sw = if a > b { 0 } else if a < b { 0x100 } else if a == b { 0x4000 } else { 0x4500 }; }
                self.fpu.pop();
                eax = (eax & !0xFFFF) | ((self.fpu_sw) & 0xFFFF);
                fl_a = ((((eax >> 8) & 0xFF) & 0x44) & 0xFF); fl_b = 0;
                if ((fl_a as u8).count_ones() % 2 == 0) == false { pc = 0x5E6810; continue; }
                pc = 0x5E6859;
                continue;
            }
            0x5E6859 => {
                { let v = ({ let a = ebp.wrapping_add(8); f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); self.fpu.push(v); }
                eax = ebp.wrapping_sub(4);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = (self.fpu[self.fpu.len() - 1 - 0]).to_bits(); let a = esp; self.m.w32(a, v as u32); self.m.w32(a.wrapping_add(4), (v >> 32) as u32); }
                self.fpu.pop();
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E686A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e69df(&mut r) { self.gen_bt.push(0x5E686A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E67AC, 0x5E686A);
                eax = self.m.r32(ebp.wrapping_add(0x10));
                ecx = self.m.r32(ebp.wrapping_sub(4));
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x5E6884; continue; }
                pc = 0x5E6877;
                continue;
            }
            0x5E6877 => {
                edx = 0x80000000;
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                fl_a = ecx; fl_b = edx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5E68FB; continue; }
                pc = 0x5E6882;
                continue;
            }
            0x5E6882 => {
                pc = 0x5E688F;
                continue;
            }
            0x5E6884 => {
                edx = 0x7FFFFFFF;
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                fl_a = ecx; fl_b = edx;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5E6898; continue; }
                pc = 0x5E688F;
                continue;
            }
            0x5E688F => {
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0xA00;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5E68C9; continue; }
                pc = 0x5E6898;
                continue;
            }
            0x5E6898 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esp; fl_b = 0x10;
                esp = esp.wrapping_sub(0x10);
                { let v = (self.fpu[self.fpu.len() - 1 - 0]).to_bits(); let a = esp.wrapping_add(8); self.m.w32(a, v as u32); self.m.w32(a.wrapping_add(4), (v >> 32) as u32); }
                self.fpu.pop();
                { let v = ({ let a = 0x696F38; f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); self.fpu.push(v); }
                { let v = (self.fpu[self.fpu.len() - 1 - 0]).to_bits(); let a = esp; self.m.w32(a, v as u32); self.m.w32(a.wrapping_add(4), (v >> 32) as u32); }
                self.fpu.pop();
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E68AE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d7b37(&mut r) { self.gen_bt.push(0x5E68AE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E67AC, 0x5E68AE);
                { let v = (self.fpu[self.fpu.len() - 1 - 0]).to_bits(); let a = esp.wrapping_add(8); self.m.w32(a, v as u32); self.m.w32(a.wrapping_add(4), (v >> 32) as u32); }
                self.fpu.pop();
                { let v = (self.m.r32(ebp.wrapping_add(0x10)) as i32 as f64); self.fpu.push(v); }
                { let v = (self.fpu[self.fpu.len() - 1 - 0]).to_bits(); let a = esp; self.m.w32(a, v as u32); self.m.w32(a.wrapping_add(4), (v >> 32) as u32); }
                self.fpu.pop();
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5E68BA;
                continue;
            }
            0x5E68BA => {
                { let v = ({ let a = ebp.wrapping_add(8); f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); self.fpu.push(v); }
                { let v = (self.fpu[self.fpu.len() - 1 - 0]).to_bits(); let a = esp; self.m.w32(a, v as u32); self.m.w32(a.wrapping_add(4), (v >> 32) as u32); }
                self.fpu.pop();
                { let v = 0x19; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x11; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5E6840;
                continue;
            }
            0x5E68C9 => {
                fl_a = eax; fl_b = 0x400;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5E68F4; continue; }
                pc = 0x5E68D0;
                continue;
            }
            0x5E68D0 => {
                let addo = 0xFFFFFA00;
                eax = eax.wrapping_add(0xFFFFFA00);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = (self.fpu[self.fpu.len() - 1 - 0]).to_bits(); let a = esp; self.m.w32(a, v as u32); self.m.w32(a.wrapping_add(4), (v >> 32) as u32); }
                self.fpu.pop();
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E68E0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e695a(&mut r) { self.gen_bt.push(0x5E68E0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E67AC, 0x5E68E0);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esp; fl_b = 0x18;
                esp = esp.wrapping_sub(0x18);
                { let v = (self.fpu[self.fpu.len() - 1 - 0]).to_bits(); let a = esp.wrapping_add(0x10); self.m.w32(a, v as u32); self.m.w32(a.wrapping_add(4), (v >> 32) as u32); }
                self.fpu.pop();
                { let v = (self.m.r32(ebp.wrapping_add(0x10)) as i32 as f64); self.fpu.push(v); }
                { let v = (self.fpu[self.fpu.len() - 1 - 0]).to_bits(); let a = esp.wrapping_add(8); self.m.w32(a, v as u32); self.m.w32(a.wrapping_add(4), (v >> 32) as u32); }
                self.fpu.pop();
                pc = 0x5E68BA;
                continue;
            }
            0x5E68F4 => {
                fl_a = eax; fl_b = 0xFFFFF603;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5E691F; continue; }
                pc = 0x5E68FB;
                continue;
            }
            0x5E68FB => {
                { let v = self.fpu[self.fpu.len() - 1 - 0] * ({ let a = 0x6796B8; f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); let n = self.fpu.len(); self.fpu[n - 1] = v; }
                pc = 0x5E6901;
                continue;
            }
            0x5E6901 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esp; fl_b = 0x18;
                esp = esp.wrapping_sub(0x18);
                { let v = (self.fpu[self.fpu.len() - 1 - 0]).to_bits(); let a = esp.wrapping_add(0x10); self.m.w32(a, v as u32); self.m.w32(a.wrapping_add(4), (v >> 32) as u32); }
                self.fpu.pop();
                { let v = (self.m.r32(ebp.wrapping_add(0x10)) as i32 as f64); self.fpu.push(v); }
                { let v = (self.fpu[self.fpu.len() - 1 - 0]).to_bits(); let a = esp.wrapping_add(8); self.m.w32(a, v as u32); self.m.w32(a.wrapping_add(4), (v >> 32) as u32); }
                self.fpu.pop();
                { let v = ({ let a = ebp.wrapping_add(8); f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); self.fpu.push(v); }
                { let v = (self.fpu[self.fpu.len() - 1 - 0]).to_bits(); let a = esp; self.m.w32(a, v as u32); self.m.w32(a.wrapping_add(4), (v >> 32) as u32); }
                self.fpu.pop();
                { let v = 0x19; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x12; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5E6840;
                continue;
            }
            0x5E691F => {
                fl_a = eax; fl_b = 0xFFFFFC03;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5E693B; continue; }
                pc = 0x5E6926;
                continue;
            }
            0x5E6926 => {
                let addo = 0x600;
                eax = eax.wrapping_add(0x600);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = (self.fpu[self.fpu.len() - 1 - 0]).to_bits(); let a = esp; self.m.w32(a, v as u32); self.m.w32(a.wrapping_add(4), (v >> 32) as u32); }
                self.fpu.pop();
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E6936);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e695a(&mut r) { self.gen_bt.push(0x5E6936); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E67AC, 0x5E6936);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x5E6901;
                continue;
            }
            0x5E693B => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = (self.fpu[self.fpu.len() - 1 - 0]).to_bits(); let a = esp; self.m.w32(a, v as u32); self.m.w32(a.wrapping_add(4), (v >> 32) as u32); }
                self.fpu.pop();
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E6946);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e695a(&mut r) { self.gen_bt.push(0x5E6946); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E67AC, 0x5E6946);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = (self.fpu[self.fpu.len() - 1 - 0]).to_bits(); let a = ebp.wrapping_add(8); self.m.w32(a, v as u32); self.m.w32(a.wrapping_add(4), (v >> 32) as u32); }
                self.fpu.pop();
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E6950);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e72ac(&mut r) { self.gen_bt.push(0x5E6950); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E67AC, 0x5E6950);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                pc = 0x5E6953;
                continue;
            }
            0x5E6953 => {
                { let v = ({ let a = ebp.wrapping_add(8); f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); self.fpu.push(v); }
                pc = 0x5E6956;
                continue;
            }
            0x5E6956 => {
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

    /// WA 0x5e695a (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5e695a(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5E695A, 0);
        let mut pc = 0x5E695Au32;
        loop {
            match pc {
            0x5E695A => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_add(0x10));
                { let v = ({ let a = ebp.wrapping_add(8); f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); self.fpu.push(v); }
                ecx = self.m.r32(ebp.wrapping_add(0xE));
                { let v = (self.fpu[self.fpu.len() - 1 - 0]).to_bits(); let a = ebp.wrapping_sub(8); self.m.w32(a, v as u32); self.m.w32(a.wrapping_add(4), (v >> 32) as u32); }
                self.fpu.pop();
                let addo = 0x3FE;
                eax = eax.wrapping_add(0x3FE);
                fl_a = eax; fl_b = addo;
                fl_c = ((eax as u64) >> (32 - 4)) as u32 & 1;
                eax = eax.wrapping_shl(4 & 31);
                fl_a = eax; fl_b = 0;
                ecx = ecx & 0xFFFF800F;
                fl_a = ecx; fl_b = 0;
                eax = eax | ecx;
                fl_a = eax; fl_b = 0;
                self.m.w16(ebp.wrapping_sub(2), ((eax & 0xFFFF)) as u16);
                { let v = ({ let a = ebp.wrapping_sub(8); f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); self.fpu.push(v); }
                esp = ebp; ebp = self.m.r32(esp); esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5e6984 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5e6984(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5E6984, 0);
        let mut pc = 0x5E6984u32;
        loop {
            match pc {
            0x5E6984 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ebp.wrapping_add(0xC)); fl_b = 0x7FF00000;
                if fl_a != fl_b { pc = 0x5E699C; continue; }
                pc = 0x5E6992;
                continue;
            }
            0x5E6992 => {
                fl_a = self.m.r32(ebp.wrapping_add(8)); fl_b = edx;
                if fl_a != fl_b { pc = 0x5E69AF; continue; }
                pc = 0x5E6997;
                continue;
            }
            0x5E6997 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5E699C => {
                fl_a = self.m.r32(ebp.wrapping_add(0xC)); fl_b = 0xFFF00000;
                if fl_a != fl_b { pc = 0x5E69AF; continue; }
                pc = 0x5E69A5;
                continue;
            }
            0x5E69A5 => {
                fl_a = self.m.r32(ebp.wrapping_add(8)); fl_b = edx;
                if fl_a != fl_b { pc = 0x5E69AF; continue; }
                pc = 0x5E69AA;
                continue;
            }
            0x5E69AA => {
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5E69AC;
                continue;
            }
            0x5E69AC => {
                eax = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5E69AF => {
                ecx = self.m.r32(ebp.wrapping_add(0xE));
                eax = 0x7FF8;
                ecx = ecx & eax;
                fl_a = ecx; fl_b = 0;
                fl_a = (((ecx & 0xFFFF)) & 0xFFFF); fl_b = (((eax & 0xFFFF)) & 0xFFFF);
                if fl_a != fl_b { pc = 0x5E69C2; continue; }
                pc = 0x5E69BE;
                continue;
            }
            0x5E69BE => {
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5E69AC;
                continue;
            }
            0x5E69C2 => {
                fl_a = (((ecx & 0xFFFF)) & 0xFFFF); fl_b = ((0x7FF0) & 0xFFFF);
                if fl_a != fl_b { pc = 0x5E69DB; continue; }
                pc = 0x5E69C9;
                continue;
            }
            0x5E69C9 => {
                fl_a = self.m.r32(ebp.wrapping_add(0xC)) & 0x7FFFF; fl_b = 0;
                if fl_a != 0 { pc = 0x5E69D7; continue; }
                pc = 0x5E69D2;
                continue;
            }
            0x5E69D2 => {
                fl_a = self.m.r32(ebp.wrapping_add(8)); fl_b = edx;
                if fl_a == fl_b { pc = 0x5E69DB; continue; }
                pc = 0x5E69D7;
                continue;
            }
            0x5E69D7 => {
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5E69AC;
                continue;
            }
            0x5E69DB => {
                eax = 0;
                fl_a = 0; fl_b = 0;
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

    /// WA 0x5e69df (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5e69df(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5E69DF, 0);
        let mut pc = 0x5E69DFu32;
        loop {
            match pc {
            0x5E69DF => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                self.fpu.push(0.0);
                { let a = self.fpu[self.fpu.len() - 1 - 0]; let b = ({ let a = ebp.wrapping_add(8); f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); self.fpu_sw = if a > b { 0 } else if a < b { 0x100 } else if a == b { 0x4000 } else { 0x4500 }; }
                eax = (eax & !0xFFFF) | ((self.fpu_sw) & 0xFFFF);
                fl_a = ((((eax >> 8) & 0xFF) & 0x44) & 0xFF); fl_b = 0;
                if ((fl_a as u8).count_ones() % 2 == 0) == true { pc = 0x5E69F5; continue; }
                pc = 0x5E69EE;
                continue;
            }
            0x5E69EE => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5E6A87;
                continue;
            }
            0x5E69F5 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((self.m.r16(ebp.wrapping_add(0xE)) as u32) & 0x7FF0) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5E6A62; continue; }
                pc = 0x5E69FF;
                continue;
            }
            0x5E69FF => {
                fl_a = self.m.r32(ebp.wrapping_add(0xC)) & 0xFFFFF; fl_b = 0;
                if fl_a != 0 { pc = 0x5E6A0D; continue; }
                pc = 0x5E6A08;
                continue;
            }
            0x5E6A08 => {
                fl_a = self.m.r32(ebp.wrapping_add(8)); fl_b = ecx;
                if fl_a == fl_b { pc = 0x5E6A62; continue; }
                pc = 0x5E6A0D;
                continue;
            }
            0x5E6A0D => {
                { let a = self.fpu[self.fpu.len() - 1 - 0]; let b = ({ let a = ebp.wrapping_add(8); f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); self.fpu_sw = if a > b { 0 } else if a < b { 0x100 } else if a == b { 0x4000 } else { 0x4500 }; }
                self.fpu.pop();
                edx = 0xFFFFFC03;
                eax = (eax & !0xFFFF) | ((self.fpu_sw) & 0xFFFF);
                fl_a = ((((eax >> 8) & 0xFF) & 0x41) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5E6A21; continue; }
                pc = 0x5E6A1C;
                continue;
            }
            0x5E6A1C => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                pc = 0x5E6A39;
                continue;
            }
            0x5E6A21 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5E6A39;
                continue;
            }
            0x5E6A25 => {
                fl_c = ((self.m.r32(ebp.wrapping_add(0xC)) as u64) >> (32 - 1)) as u32 & 1;
                { let v = (self.m.r32(ebp.wrapping_add(0xC)).wrapping_shl(1 & 31)); self.m.w32(ebp.wrapping_add(0xC), v); }
                fl_a = self.m.r32(ebp.wrapping_add(0xC)); fl_b = 0;
                fl_a = self.m.r32(ebp.wrapping_add(8)) & 0x80000000; fl_b = 0;
                if fl_a == 0 { pc = 0x5E6A35; continue; }
                pc = 0x5E6A31;
                continue;
            }
            0x5E6A31 => {
                { let v = (self.m.r32(ebp.wrapping_add(0xC)) | 1); self.m.w32(ebp.wrapping_add(0xC), v); }
                fl_a = self.m.r32(ebp.wrapping_add(0xC)); fl_b = 0;
                pc = 0x5E6A35;
                continue;
            }
            0x5E6A35 => {
                fl_c = ((self.m.r32(ebp.wrapping_add(8)) as u64) >> (32 - 1)) as u32 & 1;
                { let v = (self.m.r32(ebp.wrapping_add(8)).wrapping_shl(1 & 31)); self.m.w32(ebp.wrapping_add(8), v); }
                fl_a = self.m.r32(ebp.wrapping_add(8)); fl_b = 0;
                edx = edx.wrapping_sub(1);
                fl_a = edx; fl_b = 0;
                pc = 0x5E6A39;
                continue;
            }
            0x5E6A39 => {
                fl_a = (((self.m.r8(ebp.wrapping_add(0xE)) as u32) & 0x10) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5E6A25; continue; }
                pc = 0x5E6A3F;
                continue;
            }
            0x5E6A3F => {
                { let v = ((self.m.r16(ebp.wrapping_add(0xE)) as u32) & 0xFFEF) as u16; self.m.w16(ebp.wrapping_add(0xE), v); }
                fl_a = (((self.m.r16(ebp.wrapping_add(0xE)) as u32)) & 0xFFFF); fl_b = 0;
                fl_a = eax; fl_b = ecx;
                if fl_a == fl_b { pc = 0x5E6A4F; continue; }
                pc = 0x5E6A49;
                continue;
            }
            0x5E6A49 => {
                { let v = ((self.m.r16(ebp.wrapping_add(0xE)) as u32) | 0x8000) as u16; self.m.w16(ebp.wrapping_add(0xE), v); }
                fl_a = (((self.m.r16(ebp.wrapping_add(0xE)) as u32)) & 0xFFFF); fl_b = 0;
                pc = 0x5E6A4F;
                continue;
            }
            0x5E6A4F => {
                { let v = ({ let a = ebp.wrapping_add(8); f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); self.fpu.push(v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = (self.fpu[self.fpu.len() - 1 - 0]).to_bits(); let a = esp; self.m.w32(a, v as u32); self.m.w32(a.wrapping_add(4), (v >> 32) as u32); }
                self.fpu.pop();
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E6A5D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e695a(&mut r) { self.gen_bt.push(0x5E6A5D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E69DF, 0x5E6A5D);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x5E6A87;
                continue;
            }
            0x5E6A62 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 0] = v; }
                self.fpu.pop();
                { let v = ({ let a = ebp.wrapping_add(8); f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); self.fpu.push(v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = (self.fpu[self.fpu.len() - 1 - 0]).to_bits(); let a = esp; self.m.w32(a, v as u32); self.m.w32(a.wrapping_add(4), (v >> 32) as u32); }
                self.fpu.pop();
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E6A72);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e695a(&mut r) { self.gen_bt.push(0x5E6A72); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E69DF, 0x5E6A72);
                edx = self.m.r32(ebp.wrapping_add(0xE));
                fl_c = (edx >> (4 - 1)) & 1;
                edx = (edx >> (4 & 31));
                fl_a = edx; fl_b = 0;
                edx = edx & 0x7FF;
                fl_a = edx; fl_b = 0;
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = edx; fl_b = 0x3FE;
                edx = edx.wrapping_sub(0x3FE);
                pc = 0x5E6A87;
                continue;
            }
            0x5E6A87 => {
                eax = self.m.r32(ebp.wrapping_add(0x10));
                self.m.w32(eax, (edx));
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

    /// WA 0x5e6a8e (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5e6a8e(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5E6A8E, 0);
        let mut pc = 0x5E6A8Eu32;
        loop {
            match pc {
            0x5E6A8E => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                eax = self.m.r32(ebp.wrapping_add(8));
                ecx = (ecx & !0xFF) | (((self.m.r8(ebp.wrapping_add(0x10)) as u32)) & 0xFF);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(eax.wrapping_add(4), (edi));
                eax = self.m.r32(ebp.wrapping_add(8));
                ebx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(eax.wrapping_add(8), (edi));
                eax = self.m.r32(ebp.wrapping_add(8));
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = 0;
                fl_a = (((ecx & 0xFF) & 0x10) & 0xFF); fl_b = 0;
                self.m.w32(eax.wrapping_add(0xC), (edi));
                if fl_a == 0 { pc = 0x5E6AC0; continue; }
                pc = 0x5E6AB3;
                continue;
            }
            0x5E6AB3 => {
                eax = self.m.r32(ebp.wrapping_add(8));
                { let v = (self.m.r32(eax.wrapping_add(4)) | ebx); self.m.w32(eax.wrapping_add(4), v); }
                fl_a = self.m.r32(eax.wrapping_add(4)); fl_b = 0;
                self.m.w32(ebp.wrapping_add(0x10), (0xC000008F));
                pc = 0x5E6AC0;
                continue;
            }
            0x5E6AC0 => {
                fl_a = (((ecx & 0xFF) & 2) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5E6AD3; continue; }
                pc = 0x5E6AC5;
                continue;
            }
            0x5E6AC5 => {
                eax = self.m.r32(ebp.wrapping_add(8));
                { let v = (self.m.r32(eax.wrapping_add(4)) | 2); self.m.w32(eax.wrapping_add(4), v); }
                fl_a = self.m.r32(eax.wrapping_add(4)); fl_b = 0;
                self.m.w32(ebp.wrapping_add(0x10), (0xC0000093));
                pc = 0x5E6AD3;
                continue;
            }
            0x5E6AD3 => {
                fl_a = (((ebx & 0xFF) & (ecx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5E6AE5; continue; }
                pc = 0x5E6AD7;
                continue;
            }
            0x5E6AD7 => {
                eax = self.m.r32(ebp.wrapping_add(8));
                { let v = (self.m.r32(eax.wrapping_add(4)) | 4); self.m.w32(eax.wrapping_add(4), v); }
                fl_a = self.m.r32(eax.wrapping_add(4)); fl_b = 0;
                self.m.w32(ebp.wrapping_add(0x10), (0xC0000091));
                pc = 0x5E6AE5;
                continue;
            }
            0x5E6AE5 => {
                fl_a = (((ecx & 0xFF) & 4) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5E6AF8; continue; }
                pc = 0x5E6AEA;
                continue;
            }
            0x5E6AEA => {
                eax = self.m.r32(ebp.wrapping_add(8));
                { let v = (self.m.r32(eax.wrapping_add(4)) | 8); self.m.w32(eax.wrapping_add(4), v); }
                fl_a = self.m.r32(eax.wrapping_add(4)); fl_b = 0;
                self.m.w32(ebp.wrapping_add(0x10), (0xC000008E));
                pc = 0x5E6AF8;
                continue;
            }
            0x5E6AF8 => {
                fl_a = (((ecx & 0xFF) & 8) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5E6B0B; continue; }
                pc = 0x5E6AFD;
                continue;
            }
            0x5E6AFD => {
                eax = self.m.r32(ebp.wrapping_add(8));
                { let v = (self.m.r32(eax.wrapping_add(4)) | 0x10); self.m.w32(eax.wrapping_add(4), v); }
                fl_a = self.m.r32(eax.wrapping_add(4)); fl_b = 0;
                self.m.w32(ebp.wrapping_add(0x10), (0xC0000090));
                pc = 0x5E6B0B;
                continue;
            }
            0x5E6B0B => {
                esi = self.m.r32(ebp.wrapping_add(0xC));
                ecx = self.m.r32(esi);
                eax = self.m.r32(ebp.wrapping_add(8));
                fl_c = ((ecx as u64) >> (32 - 4)) as u32 & 1;
                ecx = ecx.wrapping_shl(4 & 31);
                fl_a = ecx; fl_b = 0;
                ecx = !ecx;
                ecx = ecx ^ self.m.r32(eax.wrapping_add(8));
                fl_a = ecx; fl_b = 0;
                ecx = ecx & 0x10;
                fl_a = ecx; fl_b = 0;
                { let v = (self.m.r32(eax.wrapping_add(8)) ^ ecx); self.m.w32(eax.wrapping_add(8), v); }
                fl_a = self.m.r32(eax.wrapping_add(8)); fl_b = 0;
                ecx = self.m.r32(esi);
                eax = self.m.r32(ebp.wrapping_add(8));
                let addo = ecx;
                ecx = ecx.wrapping_add(ecx);
                fl_a = ecx; fl_b = addo;
                ecx = !ecx;
                ecx = ecx ^ self.m.r32(eax.wrapping_add(8));
                fl_a = ecx; fl_b = 0;
                ecx = ecx & 8;
                fl_a = ecx; fl_b = 0;
                { let v = (self.m.r32(eax.wrapping_add(8)) ^ ecx); self.m.w32(eax.wrapping_add(8), v); }
                fl_a = self.m.r32(eax.wrapping_add(8)); fl_b = 0;
                ecx = self.m.r32(esi);
                eax = self.m.r32(ebp.wrapping_add(8));
                fl_c = (ecx >> (1 - 1)) & 1;
                ecx = (ecx >> (1 & 31));
                fl_a = ecx; fl_b = 0;
                ecx = !ecx;
                ecx = ecx ^ self.m.r32(eax.wrapping_add(8));
                fl_a = ecx; fl_b = 0;
                ecx = ecx & 4;
                fl_a = ecx; fl_b = 0;
                { let v = (self.m.r32(eax.wrapping_add(8)) ^ ecx); self.m.w32(eax.wrapping_add(8), v); }
                fl_a = self.m.r32(eax.wrapping_add(8)); fl_b = 0;
                ecx = self.m.r32(esi);
                eax = self.m.r32(ebp.wrapping_add(8));
                fl_c = (ecx >> (3 - 1)) & 1;
                ecx = (ecx >> (3 & 31));
                fl_a = ecx; fl_b = 0;
                ecx = !ecx;
                ecx = ecx ^ self.m.r32(eax.wrapping_add(8));
                fl_a = ecx; fl_b = 0;
                ecx = ecx & 2;
                fl_a = ecx; fl_b = 0;
                { let v = (self.m.r32(eax.wrapping_add(8)) ^ ecx); self.m.w32(eax.wrapping_add(8), v); }
                fl_a = self.m.r32(eax.wrapping_add(8)); fl_b = 0;
                ecx = self.m.r32(esi);
                eax = self.m.r32(ebp.wrapping_add(8));
                fl_c = (ecx >> (5 - 1)) & 1;
                ecx = (ecx >> (5 & 31));
                fl_a = ecx; fl_b = 0;
                ecx = !ecx;
                ecx = ecx ^ self.m.r32(eax.wrapping_add(8));
                fl_a = ecx; fl_b = 0;
                ecx = ecx & ebx;
                fl_a = ecx; fl_b = 0;
                { let v = (self.m.r32(eax.wrapping_add(8)) ^ ecx); self.m.w32(eax.wrapping_add(8), v); }
                fl_a = self.m.r32(eax.wrapping_add(8)); fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E6B6F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e7295(&mut r) { self.gen_bt.push(0x5E6B6F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E6A8E, 0x5E6B6F);
                fl_a = (((ebx & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5E6B7A; continue; }
                pc = 0x5E6B73;
                continue;
            }
            0x5E6B73 => {
                ecx = self.m.r32(ebp.wrapping_add(8));
                { let v = (self.m.r32(ecx.wrapping_add(0xC)) | 0x10); self.m.w32(ecx.wrapping_add(0xC), v); }
                fl_a = self.m.r32(ecx.wrapping_add(0xC)); fl_b = 0;
                pc = 0x5E6B7A;
                continue;
            }
            0x5E6B7A => {
                fl_a = (((eax & 0xFF) & 4) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5E6B85; continue; }
                pc = 0x5E6B7E;
                continue;
            }
            0x5E6B7E => {
                ecx = self.m.r32(ebp.wrapping_add(8));
                { let v = (self.m.r32(ecx.wrapping_add(0xC)) | 8); self.m.w32(ecx.wrapping_add(0xC), v); }
                fl_a = self.m.r32(ecx.wrapping_add(0xC)); fl_b = 0;
                pc = 0x5E6B85;
                continue;
            }
            0x5E6B85 => {
                fl_a = (((eax & 0xFF) & 8) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5E6B90; continue; }
                pc = 0x5E6B89;
                continue;
            }
            0x5E6B89 => {
                ecx = self.m.r32(ebp.wrapping_add(8));
                { let v = (self.m.r32(ecx.wrapping_add(0xC)) | 4); self.m.w32(ecx.wrapping_add(0xC), v); }
                fl_a = self.m.r32(ecx.wrapping_add(0xC)); fl_b = 0;
                pc = 0x5E6B90;
                continue;
            }
            0x5E6B90 => {
                fl_a = (((eax & 0xFF) & 0x10) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5E6B9B; continue; }
                pc = 0x5E6B94;
                continue;
            }
            0x5E6B94 => {
                ecx = self.m.r32(ebp.wrapping_add(8));
                { let v = (self.m.r32(ecx.wrapping_add(0xC)) | 2); self.m.w32(ecx.wrapping_add(0xC), v); }
                fl_a = self.m.r32(ecx.wrapping_add(0xC)); fl_b = 0;
                pc = 0x5E6B9B;
                continue;
            }
            0x5E6B9B => {
                fl_a = (((eax & 0xFF) & 0x20) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5E6BA5; continue; }
                pc = 0x5E6B9F;
                continue;
            }
            0x5E6B9F => {
                eax = self.m.r32(ebp.wrapping_add(8));
                { let v = (self.m.r32(eax.wrapping_add(0xC)) | ebx); self.m.w32(eax.wrapping_add(0xC), v); }
                fl_a = self.m.r32(eax.wrapping_add(0xC)); fl_b = 0;
                pc = 0x5E6BA5;
                continue;
            }
            0x5E6BA5 => {
                eax = self.m.r32(esi);
                ecx = 0xC00;
                eax = eax & ecx;
                fl_a = eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5E6BE5; continue; }
                pc = 0x5E6BB0;
                continue;
            }
            0x5E6BB0 => {
                fl_a = eax; fl_b = 0x400;
                if fl_a == fl_b { pc = 0x5E6BD9; continue; }
                pc = 0x5E6BB7;
                continue;
            }
            0x5E6BB7 => {
                fl_a = eax; fl_b = 0x800;
                if fl_a == fl_b { pc = 0x5E6BCA; continue; }
                pc = 0x5E6BBE;
                continue;
            }
            0x5E6BBE => {
                fl_a = eax; fl_b = ecx;
                if fl_a != fl_b { pc = 0x5E6BEB; continue; }
                pc = 0x5E6BC2;
                continue;
            }
            0x5E6BC2 => {
                eax = self.m.r32(ebp.wrapping_add(8));
                { let v = (self.m.r32(eax) | 3); self.m.w32(eax, v); }
                fl_a = self.m.r32(eax); fl_b = 0;
                pc = 0x5E6BEB;
                continue;
            }
            0x5E6BCA => {
                eax = self.m.r32(ebp.wrapping_add(8));
                ecx = self.m.r32(eax);
                ecx = ecx & 0xFFFFFFFE;
                fl_a = ecx; fl_b = 0;
                ecx = ecx | 2;
                fl_a = ecx; fl_b = 0;
                pc = 0x5E6BD5;
                continue;
            }
            0x5E6BD5 => {
                self.m.w32(eax, (ecx));
                pc = 0x5E6BEB;
                continue;
            }
            0x5E6BD9 => {
                eax = self.m.r32(ebp.wrapping_add(8));
                ecx = self.m.r32(eax);
                ecx = ecx & 0xFFFFFFFD;
                fl_a = ecx; fl_b = 0;
                ecx = ecx | ebx;
                fl_a = ecx; fl_b = 0;
                pc = 0x5E6BD5;
                continue;
            }
            0x5E6BE5 => {
                eax = self.m.r32(ebp.wrapping_add(8));
                { let v = (self.m.r32(eax) & 0xFFFFFFFC); self.m.w32(eax, v); }
                fl_a = self.m.r32(eax); fl_b = 0;
                pc = 0x5E6BEB;
                continue;
            }
            0x5E6BEB => {
                eax = self.m.r32(esi);
                ecx = 0x300;
                eax = eax & ecx;
                fl_a = eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5E6C16; continue; }
                pc = 0x5E6BF6;
                continue;
            }
            0x5E6BF6 => {
                fl_a = eax; fl_b = 0x200;
                if fl_a == fl_b { pc = 0x5E6C09; continue; }
                pc = 0x5E6BFD;
                continue;
            }
            0x5E6BFD => {
                fl_a = eax; fl_b = ecx;
                if fl_a != fl_b { pc = 0x5E6C23; continue; }
                pc = 0x5E6C01;
                continue;
            }
            0x5E6C01 => {
                eax = self.m.r32(ebp.wrapping_add(8));
                { let v = (self.m.r32(eax) & 0xFFFFFFE3); self.m.w32(eax, v); }
                fl_a = self.m.r32(eax); fl_b = 0;
                pc = 0x5E6C23;
                continue;
            }
            0x5E6C09 => {
                eax = self.m.r32(ebp.wrapping_add(8));
                ecx = self.m.r32(eax);
                ecx = ecx & 0xFFFFFFE7;
                fl_a = ecx; fl_b = 0;
                ecx = ecx | 4;
                fl_a = ecx; fl_b = 0;
                pc = 0x5E6C21;
                continue;
            }
            0x5E6C16 => {
                eax = self.m.r32(ebp.wrapping_add(8));
                ecx = self.m.r32(eax);
                ecx = ecx & 0xFFFFFFEB;
                fl_a = ecx; fl_b = 0;
                ecx = ecx | 8;
                fl_a = ecx; fl_b = 0;
                pc = 0x5E6C21;
                continue;
            }
            0x5E6C21 => {
                self.m.w32(eax, (ecx));
                pc = 0x5E6C23;
                continue;
            }
            0x5E6C23 => {
                eax = self.m.r32(ebp.wrapping_add(8));
                ecx = self.m.r32(ebp.wrapping_add(0x14));
                fl_c = ((ecx as u64) >> (32 - 5)) as u32 & 1;
                ecx = ecx.wrapping_shl(5 & 31);
                fl_a = ecx; fl_b = 0;
                ecx = ecx ^ self.m.r32(eax);
                fl_a = ecx; fl_b = 0;
                ecx = ecx & 0x1FFE0;
                fl_a = ecx; fl_b = 0;
                { let v = (self.m.r32(eax) ^ ecx); self.m.w32(eax, v); }
                fl_a = self.m.r32(eax); fl_b = 0;
                eax = self.m.r32(ebp.wrapping_add(8));
                { let v = (self.m.r32(eax.wrapping_add(0x20)) | ebx); self.m.w32(eax.wrapping_add(0x20), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x20)); fl_b = 0;
                fl_a = self.m.r32(ebp.wrapping_add(0x20)); fl_b = edi;
                eax = self.m.r32(ebp.wrapping_add(8));
                edi = self.m.r32(ebp.wrapping_add(0x1C));
                if fl_a == fl_b { pc = 0x5E6C6D; continue; }
                pc = 0x5E6C47;
                continue;
            }
            0x5E6C47 => {
                { let v = (self.m.r32(eax.wrapping_add(0x20)) & 0xFFFFFFE1); self.m.w32(eax.wrapping_add(0x20), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x20)); fl_b = 0;
                eax = self.m.r32(ebp.wrapping_add(0x18));
                { let v = (f32::from_bits(self.m.r32(eax)) as f64); self.fpu.push(v); }
                eax = self.m.r32(ebp.wrapping_add(8));
                { let v = ((self.fpu[self.fpu.len() - 1 - 0]) as f32).to_bits(); self.m.w32(eax.wrapping_add(0x10), v); }
                self.fpu.pop();
                eax = self.m.r32(ebp.wrapping_add(8));
                { let v = (self.m.r32(eax.wrapping_add(0x60)) | ebx); self.m.w32(eax.wrapping_add(0x60), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x60)); fl_b = 0;
                eax = self.m.r32(ebp.wrapping_add(8));
                { let v = (self.m.r32(eax.wrapping_add(0x60)) & 0xFFFFFFE1); self.m.w32(eax.wrapping_add(0x60), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x60)); fl_b = 0;
                { let v = (f32::from_bits(self.m.r32(edi)) as f64); self.fpu.push(v); }
                eax = self.m.r32(ebp.wrapping_add(8));
                { let v = ((self.fpu[self.fpu.len() - 1 - 0]) as f32).to_bits(); self.m.w32(eax.wrapping_add(0x50), v); }
                self.fpu.pop();
                pc = 0x5E6CA1;
                continue;
            }
            0x5E6C6D => {
                ecx = self.m.r32(eax.wrapping_add(0x20));
                ecx = ecx & 0xFFFFFFE3;
                fl_a = ecx; fl_b = 0;
                ecx = ecx | 2;
                fl_a = ecx; fl_b = 0;
                self.m.w32(eax.wrapping_add(0x20), (ecx));
                eax = self.m.r32(ebp.wrapping_add(0x18));
                { let v = ({ let a = eax; f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); self.fpu.push(v); }
                eax = self.m.r32(ebp.wrapping_add(8));
                { let v = (self.fpu[self.fpu.len() - 1 - 0]).to_bits(); let a = eax.wrapping_add(0x10); self.m.w32(a, v as u32); self.m.w32(a.wrapping_add(4), (v >> 32) as u32); }
                self.fpu.pop();
                eax = self.m.r32(ebp.wrapping_add(8));
                { let v = (self.m.r32(eax.wrapping_add(0x60)) | ebx); self.m.w32(eax.wrapping_add(0x60), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x60)); fl_b = 0;
                eax = self.m.r32(ebp.wrapping_add(8));
                ecx = self.m.r32(eax.wrapping_add(0x60));
                ecx = ecx & 0xFFFFFFE3;
                fl_a = ecx; fl_b = 0;
                ecx = ecx | 2;
                fl_a = ecx; fl_b = 0;
                self.m.w32(eax.wrapping_add(0x60), (ecx));
                { let v = ({ let a = edi; f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); self.fpu.push(v); }
                eax = self.m.r32(ebp.wrapping_add(8));
                { let v = (self.fpu[self.fpu.len() - 1 - 0]).to_bits(); let a = eax.wrapping_add(0x50); self.m.w32(a, v as u32); self.m.w32(a.wrapping_add(4), (v >> 32) as u32); }
                self.fpu.pop();
                pc = 0x5E6CA1;
                continue;
            }
            0x5E6CA1 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E6CA6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e72a0(&mut r) { self.gen_bt.push(0x5E6CA6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E6A8E, 0x5E6CA6);
                eax = ebp.wrapping_add(8);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A154);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E6CB6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5E6CB6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E6A8E, 0x5E6CB6);
                ecx = self.m.r32(ebp.wrapping_add(8));
                fl_a = (((self.m.r8(ecx.wrapping_add(8)) as u32) & 0x10) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5E6CC2; continue; }
                pc = 0x5E6CBF;
                continue;
            }
            0x5E6CBF => {
                { let v = (self.m.r32(esi) & 0xFFFFFFFE); self.m.w32(esi, v); }
                fl_a = self.m.r32(esi); fl_b = 0;
                pc = 0x5E6CC2;
                continue;
            }
            0x5E6CC2 => {
                fl_a = (((self.m.r8(ecx.wrapping_add(8)) as u32) & 8) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5E6CCB; continue; }
                pc = 0x5E6CC8;
                continue;
            }
            0x5E6CC8 => {
                { let v = (self.m.r32(esi) & 0xFFFFFFFB); self.m.w32(esi, v); }
                fl_a = self.m.r32(esi); fl_b = 0;
                pc = 0x5E6CCB;
                continue;
            }
            0x5E6CCB => {
                fl_a = (((self.m.r8(ecx.wrapping_add(8)) as u32) & 4) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5E6CD4; continue; }
                pc = 0x5E6CD1;
                continue;
            }
            0x5E6CD1 => {
                { let v = (self.m.r32(esi) & 0xFFFFFFF7); self.m.w32(esi, v); }
                fl_a = self.m.r32(esi); fl_b = 0;
                pc = 0x5E6CD4;
                continue;
            }
            0x5E6CD4 => {
                fl_a = (((self.m.r8(ecx.wrapping_add(8)) as u32) & 2) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5E6CDD; continue; }
                pc = 0x5E6CDA;
                continue;
            }
            0x5E6CDA => {
                { let v = (self.m.r32(esi) & 0xFFFFFFEF); self.m.w32(esi, v); }
                fl_a = self.m.r32(esi); fl_b = 0;
                pc = 0x5E6CDD;
                continue;
            }
            0x5E6CDD => {
                fl_a = (((self.m.r8(ecx.wrapping_add(8)) as u32) & (ebx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5E6CE5; continue; }
                pc = 0x5E6CE2;
                continue;
            }
            0x5E6CE2 => {
                { let v = (self.m.r32(esi) & 0xFFFFFFDF); self.m.w32(esi, v); }
                fl_a = self.m.r32(esi); fl_b = 0;
                pc = 0x5E6CE5;
                continue;
            }
            0x5E6CE5 => {
                eax = self.m.r32(ecx);
                eax = eax & 3;
                fl_a = eax; fl_b = 0;
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = ebx;
                eax = eax.wrapping_sub(ebx);
                edx = 0xFFFFF3FF;
                if fl_a == fl_b { pc = 0x5E6D24; continue; }
                pc = 0x5E6CF5;
                continue;
            }
            0x5E6CF5 => {
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5E6D16; continue; }
                pc = 0x5E6CF8;
                continue;
            }
            0x5E6CF8 => {
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5E6D06; continue; }
                pc = 0x5E6CFB;
                continue;
            }
            0x5E6CFB => {
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5E6D26; continue; }
                pc = 0x5E6CFE;
                continue;
            }
            0x5E6CFE => {
                { let v = (self.m.r32(esi) | 0xC00); self.m.w32(esi, v); }
                fl_a = self.m.r32(esi); fl_b = 0;
                pc = 0x5E6D26;
                continue;
            }
            0x5E6D06 => {
                eax = self.m.r32(esi);
                eax = eax & 0xFFFFFBFF;
                fl_a = eax; fl_b = 0;
                eax = eax | 0x800;
                fl_a = eax; fl_b = 0;
                pc = 0x5E6D12;
                continue;
            }
            0x5E6D12 => {
                self.m.w32(esi, (eax));
                pc = 0x5E6D26;
                continue;
            }
            0x5E6D16 => {
                eax = self.m.r32(esi);
                eax = eax & 0xFFFFF7FF;
                fl_a = eax; fl_b = 0;
                eax = eax | 0x400;
                fl_a = eax; fl_b = 0;
                pc = 0x5E6D12;
                continue;
            }
            0x5E6D24 => {
                { let v = (self.m.r32(esi) & edx); self.m.w32(esi, v); }
                fl_a = self.m.r32(esi); fl_b = 0;
                pc = 0x5E6D26;
                continue;
            }
            0x5E6D26 => {
                eax = self.m.r32(ecx);
                fl_c = (eax >> (2 - 1)) & 1;
                eax = (eax >> (2 & 31));
                fl_a = eax; fl_b = 0;
                eax = eax & 7;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = ebx;
                eax = eax.wrapping_sub(ebx);
                if fl_a == fl_b { pc = 0x5E6D47; continue; }
                pc = 0x5E6D32;
                continue;
            }
            0x5E6D32 => {
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5E6D3C; continue; }
                pc = 0x5E6D35;
                continue;
            }
            0x5E6D35 => {
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5E6D52; continue; }
                pc = 0x5E6D38;
                continue;
            }
            0x5E6D38 => {
                { let v = (self.m.r32(esi) & edx); self.m.w32(esi, v); }
                fl_a = self.m.r32(esi); fl_b = 0;
                pc = 0x5E6D52;
                continue;
            }
            0x5E6D3C => {
                eax = self.m.r32(esi);
                eax = eax & edx;
                fl_a = eax; fl_b = 0;
                eax = eax | 0x200;
                fl_a = eax; fl_b = 0;
                pc = 0x5E6D50;
                continue;
            }
            0x5E6D47 => {
                eax = self.m.r32(esi);
                eax = eax & edx;
                fl_a = eax; fl_b = 0;
                eax = eax | 0x300;
                fl_a = eax; fl_b = 0;
                pc = 0x5E6D50;
                continue;
            }
            0x5E6D50 => {
                self.m.w32(esi, (eax));
                pc = 0x5E6D52;
                continue;
            }
            0x5E6D52 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x20)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x5E6D5E; continue; }
                pc = 0x5E6D57;
                continue;
            }
            0x5E6D57 => {
                { let v = (f32::from_bits(self.m.r32(ecx.wrapping_add(0x50))) as f64); self.fpu.push(v); }
                { let v = ((self.fpu[self.fpu.len() - 1 - 0]) as f32).to_bits(); self.m.w32(edi, v); }
                self.fpu.pop();
                pc = 0x5E6D63;
                continue;
            }
            0x5E6D5E => {
                { let v = ({ let a = ecx.wrapping_add(0x50); f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); self.fpu.push(v); }
                { let v = (self.fpu[self.fpu.len() - 1 - 0]).to_bits(); let a = edi; self.m.w32(a, v as u32); self.m.w32(a.wrapping_add(4), (v >> 32) as u32); }
                self.fpu.pop();
                pc = 0x5E6D63;
                continue;
            }
            0x5E6D63 => {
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
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5e6d89 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5e6d89(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5E6D89, 0);
        let mut pc = 0x5E6D89u32;
        loop {
            match pc {
            0x5E6D89 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                fl_a = esp; fl_b = 0x10;
                esp = esp.wrapping_sub(0x10);
                eax = self.m.r32(ebp.wrapping_add(8));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = 0;
                fl_a = 0; fl_b = 0;
                esi = eax;
                esi = esi & 0x1F;
                fl_a = esi; fl_b = 0;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = 0;
                fl_a = (((eax & 0xFF) & 8) & 0xFF); fl_b = 0;
                self.m.w32(ebp.wrapping_sub(4), (esi));
                if fl_a == 0 { pc = 0x5E6DB7; continue; }
                pc = 0x5E6DA3;
                continue;
            }
            0x5E6DA3 => {
                fl_a = (((self.m.r8(ebp.wrapping_add(0x10)) as u32) & (ebx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5E6DB7; continue; }
                pc = 0x5E6DA8;
                continue;
            }
            0x5E6DA8 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E6DAE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e72d3(&mut r) { self.gen_bt.push(0x5E6DAE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E6D89, 0x5E6DAE);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = esi & 0xFFFFFFF7;
                fl_a = esi; fl_b = 0;
                pc = 0x5E6F48;
                continue;
            }
            0x5E6DB7 => {
                fl_a = (((eax & 0xFF) & 4) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5E6DD1; continue; }
                pc = 0x5E6DBB;
                continue;
            }
            0x5E6DBB => {
                fl_a = (((self.m.r8(ebp.wrapping_add(0x10)) as u32) & 4) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5E6DD1; continue; }
                pc = 0x5E6DC1;
                continue;
            }
            0x5E6DC1 => {
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E6DC8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e72d3(&mut r) { self.gen_bt.push(0x5E6DC8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E6D89, 0x5E6DC8);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = esi & 0xFFFFFFFB;
                fl_a = esi; fl_b = 0;
                pc = 0x5E6F48;
                continue;
            }
            0x5E6DD1 => {
                fl_a = (((ebx & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5E6E73; continue; }
                pc = 0x5E6DD9;
                continue;
            }
            0x5E6DD9 => {
                fl_a = (((self.m.r8(ebp.wrapping_add(0x10)) as u32) & 8) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5E6E73; continue; }
                pc = 0x5E6DE3;
                continue;
            }
            0x5E6DE3 => {
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E6DEA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e72d3(&mut r) { self.gen_bt.push(0x5E6DEA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E6D89, 0x5E6DEA);
                eax = self.m.r32(ebp.wrapping_add(0x10));
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = 0xC00;
                eax = eax & ecx;
                fl_a = eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5E6E4B; continue; }
                pc = 0x5E6DF7;
                continue;
            }
            0x5E6DF7 => {
                fl_a = eax; fl_b = 0x400;
                if fl_a == fl_b { pc = 0x5E6E35; continue; }
                pc = 0x5E6DFE;
                continue;
            }
            0x5E6DFE => {
                fl_a = eax; fl_b = 0x800;
                if fl_a == fl_b { pc = 0x5E6E1F; continue; }
                pc = 0x5E6E05;
                continue;
            }
            0x5E6E05 => {
                fl_a = eax; fl_b = ecx;
                if fl_a != fl_b { pc = 0x5E6E6B; continue; }
                pc = 0x5E6E09;
                continue;
            }
            0x5E6E09 => {
                self.fpu.push(0.0);
                ecx = self.m.r32(ebp.wrapping_add(0xC));
                { let a = self.fpu[self.fpu.len() - 1 - 0]; let b = ({ let a = ecx; f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); self.fpu_sw = if a > b { 0 } else if a < b { 0x100 } else if a == b { 0x4000 } else { 0x4500 }; }
                self.fpu.pop();
                eax = (eax & !0xFFFF) | ((self.fpu_sw) & 0xFFFF);
                { let v = ({ let a = 0x696F48; f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); self.fpu.push(v); }
                fl_a = ((((eax >> 8) & 0xFF) & 5) & 0xFF); fl_b = 0;
                if ((fl_a as u8).count_ones() % 2 == 0) == false { pc = 0x5E6E69; continue; }
                pc = 0x5E6E1D;
                continue;
            }
            0x5E6E1D => {
                pc = 0x5E6E67;
                continue;
            }
            0x5E6E1F => {
                self.fpu.push(0.0);
                ecx = self.m.r32(ebp.wrapping_add(0xC));
                { let a = self.fpu[self.fpu.len() - 1 - 0]; let b = ({ let a = ecx; f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); self.fpu_sw = if a > b { 0 } else if a < b { 0x100 } else if a == b { 0x4000 } else { 0x4500 }; }
                self.fpu.pop();
                eax = (eax & !0xFFFF) | ((self.fpu_sw) & 0xFFFF);
                fl_a = ((((eax >> 8) & 0xFF) & 5) & 0xFF); fl_b = 0;
                if ((fl_a as u8).count_ones() % 2 == 0) == false { pc = 0x5E6E59; continue; }
                pc = 0x5E6E2D;
                continue;
            }
            0x5E6E2D => {
                { let v = ({ let a = 0x696F48; f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); self.fpu.push(v); }
                pc = 0x5E6E67;
                continue;
            }
            0x5E6E35 => {
                self.fpu.push(0.0);
                ecx = self.m.r32(ebp.wrapping_add(0xC));
                { let a = self.fpu[self.fpu.len() - 1 - 0]; let b = ({ let a = ecx; f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); self.fpu_sw = if a > b { 0 } else if a < b { 0x100 } else if a == b { 0x4000 } else { 0x4500 }; }
                self.fpu.pop();
                eax = (eax & !0xFFFF) | ((self.fpu_sw) & 0xFFFF);
                fl_a = ((((eax >> 8) & 0xFF) & 5) & 0xFF); fl_b = 0;
                if ((fl_a as u8).count_ones() % 2 == 0) == true { pc = 0x5E6E61; continue; }
                pc = 0x5E6E43;
                continue;
            }
            0x5E6E43 => {
                { let v = ({ let a = 0x696F48; f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); self.fpu.push(v); }
                pc = 0x5E6E69;
                continue;
            }
            0x5E6E4B => {
                self.fpu.push(0.0);
                ecx = self.m.r32(ebp.wrapping_add(0xC));
                { let a = self.fpu[self.fpu.len() - 1 - 0]; let b = ({ let a = ecx; f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); self.fpu_sw = if a > b { 0 } else if a < b { 0x100 } else if a == b { 0x4000 } else { 0x4500 }; }
                self.fpu.pop();
                eax = (eax & !0xFFFF) | ((self.fpu_sw) & 0xFFFF);
                fl_a = ((((eax >> 8) & 0xFF) & 5) & 0xFF); fl_b = 0;
                if ((fl_a as u8).count_ones() % 2 == 0) == true { pc = 0x5E6E61; continue; }
                pc = 0x5E6E59;
                continue;
            }
            0x5E6E59 => {
                { let v = ({ let a = 0x696F38; f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); self.fpu.push(v); }
                pc = 0x5E6E69;
                continue;
            }
            0x5E6E61 => {
                { let v = ({ let a = 0x696F38; f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); self.fpu.push(v); }
                pc = 0x5E6E67;
                continue;
            }
            0x5E6E67 => {
                { let n = self.fpu.len(); let v = self.fpu[n - 1]; self.fpu[n - 1] = -v; }
                pc = 0x5E6E69;
                continue;
            }
            0x5E6E69 => {
                { let v = (self.fpu[self.fpu.len() - 1 - 0]).to_bits(); let a = ecx; self.m.w32(a, v as u32); self.m.w32(a.wrapping_add(4), (v >> 32) as u32); }
                self.fpu.pop();
                pc = 0x5E6E6B;
                continue;
            }
            0x5E6E6B => {
                esi = esi & 0xFFFFFFFE;
                fl_a = esi; fl_b = 0;
                pc = 0x5E6F48;
                continue;
            }
            0x5E6E73 => {
                fl_a = (((eax & 0xFF) & 2) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5E6F48; continue; }
                pc = 0x5E6E7B;
                continue;
            }
            0x5E6E7B => {
                fl_a = (((self.m.r8(ebp.wrapping_add(0x10)) as u32) & 0x10) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5E6F48; continue; }
                pc = 0x5E6E85;
                continue;
            }
            0x5E6E85 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((eax & 0xFF) & 0x10) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5E6E8D; continue; }
                pc = 0x5E6E8B;
                continue;
            }
            0x5E6E8B => {
                esi = ebx;
                pc = 0x5E6E8D;
                continue;
            }
            0x5E6E8D => {
                self.fpu.push(0.0);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(ebp.wrapping_add(0xC));
                { let a = self.fpu[self.fpu.len() - 1 - 0]; let b = ({ let a = edi; f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); self.fpu_sw = if a > b { 0 } else if a < b { 0x100 } else if a == b { 0x4000 } else { 0x4500 }; }
                self.fpu.pop();
                eax = (eax & !0xFFFF) | ((self.fpu_sw) & 0xFFFF);
                fl_a = ((((eax >> 8) & 0xFF) & 0x44) & 0xFF); fl_b = 0;
                if ((fl_a as u8).count_ones() % 2 == 0) == false { pc = 0x5E6F32; continue; }
                pc = 0x5E6EA0;
                continue;
            }
            0x5E6EA0 => {
                { let v = ({ let a = edi; f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); self.fpu.push(v); }
                eax = ebp.wrapping_sub(8);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = (self.fpu[self.fpu.len() - 1 - 0]).to_bits(); let a = esp; self.m.w32(a, v as u32); self.m.w32(a.wrapping_add(4), (v >> 32) as u32); }
                self.fpu.pop();
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E6EB0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e69df(&mut r) { self.gen_bt.push(0x5E6EB0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E6D89, 0x5E6EB0);
                ecx = self.m.r32(ebp.wrapping_sub(8));
                { let v = (self.fpu[self.fpu.len() - 1 - 0]).to_bits(); let a = ebp.wrapping_sub(0x10); self.m.w32(a, v as u32); self.m.w32(a.wrapping_add(4), (v >> 32) as u32); }
                self.fpu.pop();
                let addo = 0xFFFFFA00;
                ecx = ecx.wrapping_add(0xFFFFFA00);
                fl_a = ecx; fl_b = addo;
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = ecx; fl_b = 0xFFFFFBCE;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5E6ED4; continue; }
                pc = 0x5E6EC7;
                continue;
            }
            0x5E6EC7 => {
                { let v = ({ let a = ebp.wrapping_sub(0x10); f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); self.fpu.push(v); }
                esi = ebx;
                { let v = self.fpu[self.fpu.len() - 1 - 0] * ({ let a = 0x6796B8; f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); let n = self.fpu.len(); self.fpu[n - 1] = v; }
                pc = 0x5E6F28;
                continue;
            }
            0x5E6ED4 => {
                self.fpu.push(0.0);
                { let a = self.fpu[self.fpu.len() - 1 - 0]; let b = ({ let a = ebp.wrapping_sub(0x10); f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); self.fpu_sw = if a > b { 0 } else if a < b { 0x100 } else if a == b { 0x4000 } else { 0x4500 }; }
                self.fpu.pop();
                eax = (eax & !0xFFFF) | ((self.fpu_sw) & 0xFFFF);
                fl_a = ((((eax >> 8) & 0xFF) & 0x41) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5E6EE4; continue; }
                pc = 0x5E6EE0;
                continue;
            }
            0x5E6EE0 => {
                edx = ebx;
                pc = 0x5E6EE6;
                continue;
            }
            0x5E6EE4 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5E6EE6;
                continue;
            }
            0x5E6EE6 => {
                eax = (self.m.r8(ebp.wrapping_sub(0xA)) as u32);
                eax = eax & 0xF;
                fl_a = eax; fl_b = 0;
                eax = eax | 0x10;
                fl_a = eax; fl_b = 0;
                self.m.w16(ebp.wrapping_sub(0xA), ((eax & 0xFFFF)) as u16);
                eax = 0xFFFFFC03;
                fl_a = ecx; fl_b = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5E6F1F; continue; }
                pc = 0x5E6EFD;
                continue;
            }
            0x5E6EFD => {
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                pc = 0x5E6EFF;
                continue;
            }
            0x5E6EFF => {
                fl_a = (((self.m.r8(ebp.wrapping_sub(0x10)) as u32) & (ebx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5E6F0A; continue; }
                pc = 0x5E6F04;
                continue;
            }
            0x5E6F04 => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5E6F0A; continue; }
                pc = 0x5E6F08;
                continue;
            }
            0x5E6F08 => {
                esi = ebx;
                pc = 0x5E6F0A;
                continue;
            }
            0x5E6F0A => {
                fl_c = (self.m.r32(ebp.wrapping_sub(0x10)) >> (1 - 1)) & 1;
                { let v = ((self.m.r32(ebp.wrapping_sub(0x10)) >> (1 & 31))); self.m.w32(ebp.wrapping_sub(0x10), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x10)); fl_b = 0;
                fl_a = (((self.m.r8(ebp.wrapping_sub(0xC)) as u32) & (ebx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5E6F19; continue; }
                pc = 0x5E6F12;
                continue;
            }
            0x5E6F12 => {
                { let v = (self.m.r32(ebp.wrapping_sub(0x10)) | 0x80000000); self.m.w32(ebp.wrapping_sub(0x10), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x10)); fl_b = 0;
                pc = 0x5E6F19;
                continue;
            }
            0x5E6F19 => {
                fl_c = (self.m.r32(ebp.wrapping_sub(0xC)) >> (1 - 1)) & 1;
                { let v = ((self.m.r32(ebp.wrapping_sub(0xC)) >> (1 & 31))); self.m.w32(ebp.wrapping_sub(0xC), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0xC)); fl_b = 0;
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5E6EFF; continue; }
                pc = 0x5E6F1F;
                continue;
            }
            0x5E6F1F => {
                fl_a = edx & edx; fl_b = 0;
                if fl_a == 0 { pc = 0x5E6F2B; continue; }
                pc = 0x5E6F23;
                continue;
            }
            0x5E6F23 => {
                { let v = ({ let a = ebp.wrapping_sub(0x10); f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); self.fpu.push(v); }
                { let n = self.fpu.len(); let v = self.fpu[n - 1]; self.fpu[n - 1] = -v; }
                pc = 0x5E6F28;
                continue;
            }
            0x5E6F28 => {
                { let v = (self.fpu[self.fpu.len() - 1 - 0]).to_bits(); let a = ebp.wrapping_sub(0x10); self.m.w32(a, v as u32); self.m.w32(a.wrapping_add(4), (v >> 32) as u32); }
                self.fpu.pop();
                pc = 0x5E6F2B;
                continue;
            }
            0x5E6F2B => {
                { let v = ({ let a = ebp.wrapping_sub(0x10); f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); self.fpu.push(v); }
                { let v = (self.fpu[self.fpu.len() - 1 - 0]).to_bits(); let a = edi; self.m.w32(a, v as u32); self.m.w32(a.wrapping_add(4), (v >> 32) as u32); }
                self.fpu.pop();
                pc = 0x5E6F34;
                continue;
            }
            0x5E6F32 => {
                esi = ebx;
                pc = 0x5E6F34;
                continue;
            }
            0x5E6F34 => {
                fl_a = esi & esi; fl_b = 0;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a == 0 { pc = 0x5E6F41; continue; }
                pc = 0x5E6F39;
                continue;
            }
            0x5E6F39 => {
                { let v = 0x10; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E6F40);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e72d3(&mut r) { self.gen_bt.push(0x5E6F40); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E6D89, 0x5E6F40);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5E6F41;
                continue;
            }
            0x5E6F41 => {
                { let v = (self.m.r32(ebp.wrapping_sub(4)) & 0xFFFFFFFD); self.m.w32(ebp.wrapping_sub(4), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                esi = self.m.r32(ebp.wrapping_sub(4));
                pc = 0x5E6F48;
                continue;
            }
            0x5E6F48 => {
                fl_a = (((self.m.r8(ebp.wrapping_add(8)) as u32) & 0x10) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5E6F5F; continue; }
                pc = 0x5E6F4E;
                continue;
            }
            0x5E6F4E => {
                fl_a = (((self.m.r8(ebp.wrapping_add(0x10)) as u32) & 0x20) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5E6F5F; continue; }
                pc = 0x5E6F54;
                continue;
            }
            0x5E6F54 => {
                { let v = 0x20; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E6F5B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e72d3(&mut r) { self.gen_bt.push(0x5E6F5B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E6D89, 0x5E6F5B);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = esi & 0xFFFFFFEF;
                fl_a = esi; fl_b = 0;
                pc = 0x5E6F5F;
                continue;
            }
            0x5E6F5F => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = (eax & !0xFF) | (((fl_a == 0) as u32) & 0xFF);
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

    /// WA 0x5e6f6a (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5e6f6a(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5E6F6A, 0);
        let mut pc = 0x5E6F6Au32;
        loop {
            match pc {
            0x5E6F6A => {
                eax = self.m.r32(esp.wrapping_add(4));
                fl_a = eax; fl_b = 1;
                if fl_a == fl_b { pc = 0x5E6F86; continue; }
                pc = 0x5E6F73;
                continue;
            }
            0x5E6F73 => {
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5E6F91; continue; }
                pc = 0x5E6F75;
                continue;
            }
            0x5E6F75 => {
                fl_a = eax; fl_b = 3;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5E6F91; continue; }
                pc = 0x5E6F7A;
                continue;
            }
            0x5E6F7A => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E6F7F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5E6F7F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E6F6A, 0x5E6F7F);
                self.m.w32(eax, (0x22));
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5E6F86 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E6F8B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5E6F8B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E6F6A, 0x5E6F8B);
                self.m.w32(eax, (0x21));
                pc = 0x5E6F91;
                continue;
            }
            0x5E6F91 => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5e6f92 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5e6f92(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5E6F92, 0);
        let mut pc = 0x5E6F92u32;
        loop {
            match pc {
            0x5E6F92 => {
                eax = (eax & !0xFF) | (((self.m.r8(esp.wrapping_add(4)) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF) & 0x20) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5E6F9E; continue; }
                pc = 0x5E6F9A;
                continue;
            }
            0x5E6F9A => {
                { let v = 5; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5E6FB4;
                continue;
            }
            0x5E6F9E => {
                fl_a = (((eax & 0xFF) & 8) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5E6FA6; continue; }
                pc = 0x5E6FA2;
                continue;
            }
            0x5E6FA2 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5E6FA6 => {
                fl_a = (((eax & 0xFF) & 4) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5E6FAE; continue; }
                pc = 0x5E6FAA;
                continue;
            }
            0x5E6FAA => {
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5E6FB4;
                continue;
            }
            0x5E6FAE => {
                fl_a = (((eax & 0xFF) & 1) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5E6FB6; continue; }
                pc = 0x5E6FB2;
                continue;
            }
            0x5E6FB2 => {
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5E6FB4;
                continue;
            }
            0x5E6FB4 => {
                eax = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5E6FB6 => {
                eax = (eax & 0xFF);
                eax = eax & 2;
                fl_a = eax; fl_b = 0;
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5e6fbf (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5e6fbf(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5E6FBF, 0);
        let mut pc = 0x5E6FBFu32;
        loop {
            match pc {
            0x5E6FBF => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                fl_a = esp; fl_b = 0x20;
                esp = esp.wrapping_sub(0x20);
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5E6FC7;
                continue;
            }
            0x5E6FC7 => {
                ecx = self.m.r32(eax.wrapping_mul(8).wrapping_add(0x696F60));
                fl_a = ecx; fl_b = self.m.r32(ebp.wrapping_add(0xC));
                if fl_a == fl_b { pc = 0x5E7037; continue; }
                pc = 0x5E6FD3;
                continue;
            }
            0x5E6FD3 => {
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = 0x1D;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5E6FC7; continue; }
                pc = 0x5E6FD9;
                continue;
            }
            0x5E6FD9 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5E6FDB;
                continue;
            }
            0x5E6FDB => {
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(ebp.wrapping_sub(0x1C), (eax));
                if fl_a == 0 { pc = 0x5E7040; continue; }
                pc = 0x5E6FE2;
                continue;
            }
            0x5E6FE2 => {
                eax = self.m.r32(ebp.wrapping_add(0x10));
                self.m.w32(ebp.wrapping_sub(0x18), (eax));
                eax = self.m.r32(ebp.wrapping_add(0x14));
                self.m.w32(ebp.wrapping_sub(0x14), (eax));
                eax = self.m.r32(ebp.wrapping_add(0x18));
                self.m.w32(ebp.wrapping_sub(0x10), (eax));
                eax = self.m.r32(ebp.wrapping_add(0x1C));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ebp.wrapping_add(8));
                self.m.w32(ebp.wrapping_sub(0xC), (eax));
                eax = self.m.r32(ebp.wrapping_add(0x20));
                self.m.w32(ebp.wrapping_sub(8), (eax));
                eax = self.m.r32(ebp.wrapping_add(0x24));
                { let v = 0xFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x28)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_sub(0x20), (esi));
                self.m.w32(ebp.wrapping_sub(4), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E701A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e72ac(&mut r) { self.gen_bt.push(0x5E701A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E6FBF, 0x5E701A);
                eax = ebp.wrapping_sub(0x20);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E7023);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5bc3c4(&mut r) { self.gen_bt.push(0x5E7023); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E6FBF, 0x5E7023);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5E7031; continue; }
                pc = 0x5E702A;
                continue;
            }
            0x5E702A => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E7030);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e6f6a(&mut r) { self.gen_bt.push(0x5E7030); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E6FBF, 0x5E7030);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5E7031;
                continue;
            }
            0x5E7031 => {
                { let v = ({ let a = ebp.wrapping_sub(8); f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); self.fpu.push(v); }
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp; ebp = self.m.r32(esp); esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5E7037 => {
                eax = self.m.r32(eax.wrapping_mul(8).wrapping_add(0x696F64));
                pc = 0x5E6FDB;
                continue;
            }
            0x5E7040 => {
                { let v = 0xFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x28)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E704D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e72ac(&mut r) { self.gen_bt.push(0x5E704D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E6FBF, 0x5E704D);
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E7055);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e6f6a(&mut r) { self.gen_bt.push(0x5E7055); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E6FBF, 0x5E7055);
                { let v = ({ let a = ebp.wrapping_add(0x20); f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); self.fpu.push(v); }
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                esp = ebp; ebp = self.m.r32(esp); esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5e70b0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5e70b0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5E70B0, 0);
        let mut pc = 0x5E70B0u32;
        loop {
            match pc {
            0x5E70B0 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = self.m.r32(0x6970E8); fl_b = 0;
                { let v = ({ let a = ebp.wrapping_add(0xC); f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); self.fpu.push(v); }
                { let v = self.fpu[self.fpu.len() - 1 - 0] + ({ let a = ebp.wrapping_add(0x14); f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); let n = self.fpu.len(); self.fpu[n - 1] = v; }
                { let v = (self.fpu[self.fpu.len() - 1 - 0]).to_bits(); let a = ebp.wrapping_sub(8); self.m.w32(a, v as u32); self.m.w32(a.wrapping_add(4), (v >> 32) as u32); }
                self.fpu.pop();
                if fl_a != fl_b { pc = 0x5E70F0; continue; }
                pc = 0x5E70C7;
                continue;
            }
            0x5E70C7 => {
                { let v = self.m.r32(ebp.wrapping_add(0x1C)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ({ let a = ebp.wrapping_sub(8); f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); self.fpu.push(v); }
                fl_a = esp; fl_b = 0x18;
                esp = esp.wrapping_sub(0x18);
                { let v = (self.fpu[self.fpu.len() - 1 - 0]).to_bits(); let a = esp.wrapping_add(0x10); self.m.w32(a, v as u32); self.m.w32(a.wrapping_add(4), (v >> 32) as u32); }
                self.fpu.pop();
                { let v = ({ let a = ebp.wrapping_add(0x14); f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); self.fpu.push(v); }
                { let v = (self.fpu[self.fpu.len() - 1 - 0]).to_bits(); let a = esp.wrapping_add(8); self.m.w32(a, v as u32); self.m.w32(a.wrapping_add(4), (v >> 32) as u32); }
                self.fpu.pop();
                { let v = ({ let a = ebp.wrapping_add(0xC); f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); self.fpu.push(v); }
                { let v = (self.fpu[self.fpu.len() - 1 - 0]).to_bits(); let a = esp; self.m.w32(a, v as u32); self.m.w32(a.wrapping_add(4), (v >> 32) as u32); }
                self.fpu.pop();
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E70EB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e6fbf(&mut r) { self.gen_bt.push(0x5E70EB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E70B0, 0x5E70EB);
                let addo = 0x24;
                esp = esp.wrapping_add(0x24);
                fl_a = esp; fl_b = addo;
                esp = ebp; ebp = self.m.r32(esp); esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5E70F0 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E70F5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5E70F5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E70B0, 0x5E70F5);
                { let v = 0xFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x1C)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(eax, (0x21));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E7108);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e72ac(&mut r) { self.gen_bt.push(0x5E7108); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E70B0, 0x5E7108);
                { let v = ({ let a = ebp.wrapping_sub(8); f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); self.fpu.push(v); }
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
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

    /// WA 0x5e71c9 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5e71c9(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5E71C9, 0);
        let mut pc = 0x5E71C9u32;
        loop {
            match pc {
            0x5E71C9 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF0;
                fl_a = esp; fl_b = 0;
                fl_a = esp; fl_b = 0x80;
                esp = esp.wrapping_sub(0x80);
                eax = self.m.r32(0x696330);
                eax = eax ^ esp;
                fl_a = eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x7C), (eax));
                { let v = self.m.r32(ebp.wrapping_add(0x28)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_add(0x20);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E71EF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e6d89(&mut r) { self.gen_bt.push(0x5E71EF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E71C9, 0x5E71EF);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5E722C; continue; }
                pc = 0x5E71F6;
                continue;
            }
            0x5E71F6 => {
                eax = self.m.r32(esp.wrapping_add(0x40));
                { let v = ({ let a = ebp.wrapping_add(0x18); f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); self.fpu.push(v); }
                eax = eax & 0xFFFFFFE3;
                fl_a = eax; fl_b = 0;
                { let v = (self.fpu[self.fpu.len() - 1 - 0]).to_bits(); let a = esp.wrapping_add(0x30); self.m.w32(a, v as u32); self.m.w32(a.wrapping_add(4), (v >> 32) as u32); }
                self.fpu.pop();
                eax = eax | 3;
                fl_a = eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x40), (eax));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_add(0x20);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_add(0x10);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_add(0x28);
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x18);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E7229);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e6a8e(&mut r) { self.gen_bt.push(0x5E7229); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E71C9, 0x5E7229);
                let addo = 0x1C;
                esp = esp.wrapping_add(0x1C);
                fl_a = esp; fl_b = addo;
                pc = 0x5E722C;
                continue;
            }
            0x5E722C => {
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E7234);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e6f92(&mut r) { self.gen_bt.push(0x5E7234); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E71C9, 0x5E7234);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                fl_a = self.m.r32(0x6970E8); fl_b = 0;
                if fl_a != fl_b { pc = 0x5E726C; continue; }
                pc = 0x5E7240;
                continue;
            }
            0x5E7240 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5E726C; continue; }
                pc = 0x5E7244;
                continue;
            }
            0x5E7244 => {
                { let v = self.m.r32(ebp.wrapping_add(0x28)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ({ let a = ebp.wrapping_add(0x20); f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); self.fpu.push(v); }
                fl_a = esp; fl_b = 0x18;
                esp = esp.wrapping_sub(0x18);
                { let v = (self.fpu[self.fpu.len() - 1 - 0]).to_bits(); let a = esp.wrapping_add(0x10); self.m.w32(a, v as u32); self.m.w32(a.wrapping_add(4), (v >> 32) as u32); }
                self.fpu.pop();
                { let v = ({ let a = ebp.wrapping_add(0x18); f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); self.fpu.push(v); }
                { let v = (self.fpu[self.fpu.len() - 1 - 0]).to_bits(); let a = esp.wrapping_add(8); self.m.w32(a, v as u32); self.m.w32(a.wrapping_add(4), (v >> 32) as u32); }
                self.fpu.pop();
                { let v = ({ let a = ebp.wrapping_add(0x10); f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); self.fpu.push(v); }
                { let v = (self.fpu[self.fpu.len() - 1 - 0]).to_bits(); let a = esp; self.m.w32(a, v as u32); self.m.w32(a.wrapping_add(4), (v >> 32) as u32); }
                self.fpu.pop();
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E7267);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e6fbf(&mut r) { self.gen_bt.push(0x5E7267); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E71C9, 0x5E7267);
                let addo = 0x24;
                esp = esp.wrapping_add(0x24);
                fl_a = esp; fl_b = addo;
                pc = 0x5E7286;
                continue;
            }
            0x5E726C => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E7272);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e6f6a(&mut r) { self.gen_bt.push(0x5E7272); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E71C9, 0x5E7272);
                self.m.w32(esp, (0xFFFF));
                { let v = self.m.r32(ebp.wrapping_add(0x28)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E7281);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e72ac(&mut r) { self.gen_bt.push(0x5E7281); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E71C9, 0x5E7281);
                { let v = ({ let a = ebp.wrapping_add(0x20); f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); self.fpu.push(v); }
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5E7286;
                continue;
            }
            0x5E7286 => {
                ecx = self.m.r32(esp.wrapping_add(0x7C));
                ecx = ecx ^ esp;
                fl_a = ecx; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E7291);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d956b(&mut r) { self.gen_bt.push(0x5E7291); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E71C9, 0x5E7291);
                esp = ebp;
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

    /// WA 0x5e7295 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5e7295(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5E7295, 0);
        let mut pc = 0x5E7295u32;
        loop {
            match pc {
            0x5E7295 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w16(esp, (self.fpu_sw) as u16);
                eax = (((self.m.r16(esp) as u32) as u16 as i16 as i32) as u32);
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

    /// WA 0x5e72a0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5e72a0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5E72A0, 0);
        let mut pc = 0x5E72A0u32;
        loop {
            match pc {
            0x5E72A0 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w16(esp, (self.fpu_sw) as u16);
                eax = (((self.m.r16(esp) as u32) as u16 as i16 as i32) as u32);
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

    /// WA 0x5e72ac (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5e72ac(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5E72AC, 0);
        let mut pc = 0x5E72ACu32;
        loop {
            match pc {
            0x5E72AC => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w16(ebp.wrapping_sub(4), 0x27F);
                eax = self.m.r32(ebp.wrapping_add(0xC));
                ecx = self.m.r32(ebp.wrapping_add(8));
                ecx = ecx & self.m.r32(ebp.wrapping_add(0xC));
                fl_a = ecx; fl_b = 0;
                eax = !eax;
                eax = eax & self.m.r32(ebp.wrapping_sub(4));
                fl_a = eax; fl_b = 0;
                eax = eax | ecx;
                fl_a = eax; fl_b = 0;
                eax = (eax & 0xFFFF);
                self.m.w32(ebp.wrapping_add(0xC), (eax));
                eax = (((self.m.r16(ebp.wrapping_sub(4)) as u32) as u16 as i16 as i32) as u32);
                esp = ebp; ebp = self.m.r32(esp); esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5e7638 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5e7638(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5E7638, 0);
        let mut pc = 0x5E7638u32;
        loop {
            match pc {
            0x5E7638 => {
                { let v = (self.m.r32(0x6B2020).wrapping_add(1)); self.m.w32(0x6B2020, v); }
                fl_a = self.m.r32(0x6B2020); fl_b = 0;
                { let v = 0x1000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E7648);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e032d(&mut r) { self.gen_bt.push(0x5E7648); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E7638, 0x5E7648);
                fl_a = eax & eax; fl_b = 0;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp.wrapping_add(4));
                self.m.w32(ecx.wrapping_add(8), (eax));
                if fl_a == 0 { pc = 0x5E7661; continue; }
                pc = 0x5E7654;
                continue;
            }
            0x5E7654 => {
                { let v = (self.m.r32(ecx.wrapping_add(0xC)) | 8); self.m.w32(ecx.wrapping_add(0xC), v); }
                fl_a = self.m.r32(ecx.wrapping_add(0xC)); fl_b = 0;
                self.m.w32(ecx.wrapping_add(0x18), (0x1000));
                pc = 0x5E7672;
                continue;
            }
            0x5E7661 => {
                { let v = (self.m.r32(ecx.wrapping_add(0xC)) | 4); self.m.w32(ecx.wrapping_add(0xC), v); }
                fl_a = self.m.r32(ecx.wrapping_add(0xC)); fl_b = 0;
                eax = ecx.wrapping_add(0x14);
                self.m.w32(ecx.wrapping_add(8), (eax));
                self.m.w32(ecx.wrapping_add(0x18), (2));
                pc = 0x5E7672;
                continue;
            }
            0x5E7672 => {
                eax = self.m.r32(ecx.wrapping_add(8));
                { let v = (self.m.r32(ecx.wrapping_add(4)) & 0); self.m.w32(ecx.wrapping_add(4), v); }
                fl_a = self.m.r32(ecx.wrapping_add(4)); fl_b = 0;
                self.m.w32(ecx, (eax));
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5e7f6c (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5e7f6c(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5E7F6C, 0);
        let mut pc = 0x5E7F6Cu32;
        loop {
            match pc {
            0x5E7F6C => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0xC));
                eax = self.m.r32(edi.wrapping_add(4));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5E7FC2; continue; }
                pc = 0x5E7F79;
                continue;
            }
            0x5E7F79 => {
                edx = eax.wrapping_add(8);
                fl_a = (((self.m.r8(edx) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x5E7FC2; continue; }
                pc = 0x5E7F81;
                continue;
            }
            0x5E7F81 => {
                esi = self.m.r32(esp.wrapping_add(0x10));
                ecx = self.m.r32(esi.wrapping_add(4));
                fl_a = eax; fl_b = ecx;
                if fl_a == fl_b { pc = 0x5E7FA0; continue; }
                pc = 0x5E7F8C;
                continue;
            }
            0x5E7F8C => {
                let addo = 8;
                ecx = ecx.wrapping_add(8);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E7F96);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ddbf0(&mut r) { self.gen_bt.push(0x5E7F96); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E7F6C, 0x5E7F96);
                fl_a = eax & eax; fl_b = 0;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a == 0 { pc = 0x5E7FA0; continue; }
                pc = 0x5E7F9C;
                continue;
            }
            0x5E7F9C => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5E7FC5;
                continue;
            }
            0x5E7FA0 => {
                fl_a = (((self.m.r8(esi) as u32) & 2) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5E7FAA; continue; }
                pc = 0x5E7FA5;
                continue;
            }
            0x5E7FA5 => {
                fl_a = (((self.m.r8(edi) as u32) & 8) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5E7F9C; continue; }
                pc = 0x5E7FAA;
                continue;
            }
            0x5E7FAA => {
                eax = self.m.r32(esp.wrapping_add(0x14));
                eax = self.m.r32(eax);
                fl_a = (((eax & 0xFF) & 1) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5E7FB9; continue; }
                pc = 0x5E7FB4;
                continue;
            }
            0x5E7FB4 => {
                fl_a = (((self.m.r8(edi) as u32) & 1) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5E7F9C; continue; }
                pc = 0x5E7FB9;
                continue;
            }
            0x5E7FB9 => {
                fl_a = (((eax & 0xFF) & 2) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5E7FC2; continue; }
                pc = 0x5E7FBD;
                continue;
            }
            0x5E7FBD => {
                fl_a = (((self.m.r8(edi) as u32) & 2) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5E7F9C; continue; }
                pc = 0x5E7FC2;
                continue;
            }
            0x5E7FC2 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                pc = 0x5E7FC5;
                continue;
            }
            0x5E7FC5 => {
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

    /// WA 0x5e5280: the hand-written shim `sh_aulldvrm`, below the caller's stack (it may enter
    /// transliterated code again)
    pub(in crate::wa) fn f_5e5280(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let sp_save = self.gen_sp;
        self.gen_sp = r.esp;
        let res = self.sh_aulldvrm(r);
        self.gen_sp = sp_save;
        res
    }

}
