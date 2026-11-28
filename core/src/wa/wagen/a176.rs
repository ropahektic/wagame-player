//! Part of wagen.rs (generated: do not edit).

use crate::wa::call::Regs;
use crate::wa::{Gap, Wa};

impl Wa {
    /// WA 0x5d8129 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d8129(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D8129, 0);
        let mut pc = 0x5D8129u32;
        loop {
            match pc {
            0x5D8129 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                fl_a = esp; fl_b = 0x18;
                esp = esp.wrapping_sub(0x18);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp.wrapping_sub(0x18);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D813C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1803(&mut r) { self.gen_bt.push(0x5D813C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D8129, 0x5D813C);
                ebx = self.m.r32(ebp.wrapping_add(8));
                esi = 0x100;
                fl_a = ebx; fl_b = esi;
                if fl_a >= fl_b { pc = 0x5D819C; continue; }
                pc = 0x5D8148;
                continue;
            }
            0x5D8148 => {
                ecx = self.m.r32(ebp.wrapping_sub(0x18));
                fl_a = self.m.r32(ecx.wrapping_add(0xAC)); fl_b = 1;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5D8168; continue; }
                pc = 0x5D8154;
                continue;
            }
            0x5D8154 => {
                eax = ebp.wrapping_sub(0x18);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D8160);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e007f(&mut r) { self.gen_bt.push(0x5D8160); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D8129, 0x5D8160);
                ecx = self.m.r32(ebp.wrapping_sub(0x18));
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x5D8175;
                continue;
            }
            0x5D8168 => {
                eax = self.m.r32(ecx.wrapping_add(0xC8));
                eax = (self.m.r8(eax.wrapping_add(ebx.wrapping_mul(2))) as u32);
                eax = eax & 1;
                fl_a = eax; fl_b = 0;
                pc = 0x5D8175;
                continue;
            }
            0x5D8175 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5D8188; continue; }
                pc = 0x5D8179;
                continue;
            }
            0x5D8179 => {
                eax = self.m.r32(ecx.wrapping_add(0xCC));
                eax = (self.m.r8(eax.wrapping_add(ebx.wrapping_mul(1))) as u32);
                pc = 0x5D822F;
                continue;
            }
            0x5D8188 => {
                fl_a = (((self.m.r8(ebp.wrapping_sub(0xC)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x5D8195; continue; }
                pc = 0x5D818E;
                continue;
            }
            0x5D818E => {
                eax = self.m.r32(ebp.wrapping_sub(0x10));
                { let v = (self.m.r32(eax.wrapping_add(0x70)) & 0xFFFFFFFD); self.m.w32(eax.wrapping_add(0x70), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x70)); fl_b = 0;
                pc = 0x5D8195;
                continue;
            }
            0x5D8195 => {
                eax = ebx;
                pc = 0x5D823C;
                continue;
            }
            0x5D819C => {
                eax = self.m.r32(ebp.wrapping_sub(0x18));
                fl_a = self.m.r32(eax.wrapping_add(0xAC)); fl_b = 1;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5D81D9; continue; }
                pc = 0x5D81A8;
                continue;
            }
            0x5D81A8 => {
                self.m.w32(ebp.wrapping_add(8), (ebx));
                fl_c = (((self.m.r32(ebp.wrapping_add(8)) as i32) >> (8 - 1)) as u32) & 1;
                { let v = ((((self.m.r32(ebp.wrapping_add(8)) as i32) >> (8 & 31)) as u32)); self.m.w32(ebp.wrapping_add(8), v); }
                fl_a = self.m.r32(ebp.wrapping_add(8)); fl_b = 0;
                eax = ebp.wrapping_sub(0x18);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_add(8));
                eax = eax & 0xFF;
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D81C1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e556a(&mut r) { self.gen_bt.push(0x5D81C1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D8129, 0x5D81C1);
                fl_a = eax & eax; fl_b = 0;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a == 0 { pc = 0x5D81D9; continue; }
                pc = 0x5D81C7;
                continue;
            }
            0x5D81C7 => {
                eax = (eax & !0xFF) | (((self.m.r8(ebp.wrapping_add(8)) as u32)) & 0xFF);
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w8(ebp.wrapping_sub(4), ((eax & 0xFF)) as u8);
                self.m.w8(ebp.wrapping_sub(3), ((ebx & 0xFF)) as u8);
                self.m.w8(ebp.wrapping_sub(2), (0) as u8);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5D81EE;
                continue;
            }
            0x5D81D9 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D81DE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5D81DE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D8129, 0x5D81DE);
                self.m.w32(eax, (0x2A));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w8(ebp.wrapping_sub(4), ((ebx & 0xFF)) as u8);
                self.m.w8(ebp.wrapping_sub(3), (0) as u8);
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = 0;
                pc = 0x5D81EE;
                continue;
            }
            0x5D81EE => {
                eax = self.m.r32(ebp.wrapping_sub(0x18));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(eax.wrapping_add(4)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ebp.wrapping_sub(8);
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp.wrapping_sub(4);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(eax.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(0x18);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D820E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e003c(&mut r) { self.gen_bt.push(0x5D820E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D8129, 0x5D820E);
                let addo = 0x24;
                esp = esp.wrapping_add(0x24);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5D8188; continue; }
                pc = 0x5D8219;
                continue;
            }
            0x5D8219 => {
                fl_a = eax; fl_b = 1;
                if fl_a != fl_b { pc = 0x5D8224; continue; }
                pc = 0x5D821E;
                continue;
            }
            0x5D821E => {
                eax = (self.m.r8(ebp.wrapping_sub(8)) as u32);
                pc = 0x5D822F;
                continue;
            }
            0x5D8224 => {
                ecx = (self.m.r8(ebp.wrapping_sub(7)) as u32);
                eax = 0;
                fl_a = 0; fl_b = 0;
                eax = (eax & !0xFF00) | ((((self.m.r8(ebp.wrapping_sub(8)) as u32)) & 0xFF) << 8);
                eax = eax | ecx;
                fl_a = eax; fl_b = 0;
                pc = 0x5D822F;
                continue;
            }
            0x5D822F => {
                fl_a = (((self.m.r8(ebp.wrapping_sub(0xC)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x5D823C; continue; }
                pc = 0x5D8235;
                continue;
            }
            0x5D8235 => {
                ecx = self.m.r32(ebp.wrapping_sub(0x10));
                { let v = (self.m.r32(ecx.wrapping_add(0x70)) & 0xFFFFFFFD); self.m.w32(ecx.wrapping_add(0x70), v); }
                fl_a = self.m.r32(ecx.wrapping_add(0x70)); fl_b = 0;
                pc = 0x5D823C;
                continue;
            }
            0x5D823C => {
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

    /// WA 0x5d85a2 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d85a2(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D85A2, 0);
        let mut pc = 0x5D85A2u32;
        loop {
            match pc {
            0x5D85A2 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                fl_a = esp; fl_b = 0x20;
                esp = esp.wrapping_sub(0x20);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ebp.wrapping_add(0x10)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x5D85CD; continue; }
                pc = 0x5D85B0;
                continue;
            }
            0x5D85B0 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D85B5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5D85B5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D85A2, 0x5D85B5);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(eax, (0x16));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D85C5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1150(&mut r) { self.gen_bt.push(0x5D85C5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D85A2, 0x5D85C5);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x5D864C;
                continue;
            }
            0x5D85CD => {
                ecx = self.m.r32(ebp.wrapping_add(0xC));
                fl_a = ecx; fl_b = ebx;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ebp.wrapping_add(8));
                if fl_a == fl_b { pc = 0x5D85F9; continue; }
                pc = 0x5D85D8;
                continue;
            }
            0x5D85D8 => {
                fl_a = esi; fl_b = ebx;
                if fl_a != fl_b { pc = 0x5D85F9; continue; }
                pc = 0x5D85DC;
                continue;
            }
            0x5D85DC => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D85E1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5D85E1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D85A2, 0x5D85E1);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(eax, (0x16));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D85F1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1150(&mut r) { self.gen_bt.push(0x5D85F1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D85A2, 0x5D85F1);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x5D864B;
                continue;
            }
            0x5D85F9 => {
                eax = 0x7FFFFFFF;
                fl_a = ecx; fl_b = eax;
                self.m.w32(ebp.wrapping_sub(0x1C), (eax));
                if fl_a > fl_b { pc = 0x5D8608; continue; }
                pc = 0x5D8605;
                continue;
            }
            0x5D8605 => {
                self.m.w32(ebp.wrapping_sub(0x1C), (ecx));
                pc = 0x5D8608;
                continue;
            }
            0x5D8608 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_add(0x14);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(0x20);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_sub(0x14), (0x42));
                self.m.w32(ebp.wrapping_sub(0x18), (esi));
                self.m.w32(ebp.wrapping_sub(0x20), (esi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D8627);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dd1df(&mut r) { self.gen_bt.push(0x5D8627); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D85A2, 0x5D8627);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                fl_a = esi; fl_b = ebx;
                edi = eax;
                if fl_a == fl_b { pc = 0x5D864A; continue; }
                pc = 0x5D8630;
                continue;
            }
            0x5D8630 => {
                { let v = (self.m.r32(ebp.wrapping_sub(0x1C)).wrapping_sub(1)); self.m.w32(ebp.wrapping_sub(0x1C), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x1C)); fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x5D863C; continue; }
                pc = 0x5D8635;
                continue;
            }
            0x5D8635 => {
                eax = self.m.r32(ebp.wrapping_sub(0x20));
                self.m.w8(eax, ((ebx & 0xFF)) as u8);
                pc = 0x5D8648;
                continue;
            }
            0x5D863C => {
                eax = ebp.wrapping_sub(0x20);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D8646);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dd035(&mut r) { self.gen_bt.push(0x5D8646); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D85A2, 0x5D8646);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5D8648;
                continue;
            }
            0x5D8648 => {
                eax = edi;
                pc = 0x5D864A;
                continue;
            }
            0x5D864A => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5D864B;
                continue;
            }
            0x5D864B => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5D864C;
                continue;
            }
            0x5D864C => {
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

    /// WA 0x5d8786 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d8786(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D8786, 0);
        let mut pc = 0x5D8786u32;
        loop {
            match pc {
            0x5D8786 => {
                eax = self.m.r32(esp.wrapping_add(4));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = self.m.r32(esp.wrapping_add(8)) as i32 as i64; if d == 0 { return Err(Gap::Insn(0x5D878B)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                fl_a = self.m.r32(esp.wrapping_add(4)); fl_b = 0;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5D879F; continue; }
                pc = 0x5D8796;
                continue;
            }
            0x5D8796 => {
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x5D879F; continue; }
                pc = 0x5D879A;
                continue;
            }
            0x5D879A => {
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                fl_a = edx; fl_b = self.m.r32(esp.wrapping_add(8));
                edx = edx.wrapping_sub(self.m.r32(esp.wrapping_add(8)));
                pc = 0x5D879F;
                continue;
            }
            0x5D879F => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5d8c87 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d8c87(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D8C87, 0);
        let mut pc = 0x5D8C87u32;
        loop {
            match pc {
            0x5D8C87 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                fl_a = esp; fl_b = 0x20;
                esp = esp.wrapping_sub(0x20);
                eax = self.m.r32(ebp.wrapping_add(8));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = 0x61ECE0;
                edi = ebp.wrapping_sub(0x20);
                { let n = ecx.wrapping_mul(4); if edi != esi && edi.wrapping_sub(esi) < n { while ecx != 0 { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); ecx -= 1; } } else { self.m.copy(edi, esi, n); esi = esi.wrapping_add(n); edi = edi.wrapping_add(n); ecx = 0; } }
                self.m.w32(ebp.wrapping_sub(8), (eax));
                eax = self.m.r32(ebp.wrapping_add(0xC));
                fl_a = eax & eax; fl_b = 0;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ebp.wrapping_sub(4), (eax));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a == 0 { pc = 0x5D8CBA; continue; }
                pc = 0x5D8CAE;
                continue;
            }
            0x5D8CAE => {
                fl_a = (((self.m.r8(eax) as u32) & 8) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5D8CBA; continue; }
                pc = 0x5D8CB3;
                continue;
            }
            0x5D8CB3 => {
                self.m.w32(ebp.wrapping_sub(0xC), (0x1994000));
                pc = 0x5D8CBA;
                continue;
            }
            0x5D8CBA => {
                eax = ebp.wrapping_sub(0xC);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_sub(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_sub(0x1C)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_sub(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A154);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D8CCD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5D8CCD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D8C87, 0x5D8CCD);
                esp = ebp; ebp = self.m.r32(esp); esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5d8cd1 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d8cd1(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D8CD1, 0);
        let mut pc = 0x5D8CD1u32;
        loop {
            match pc {
            0x5D8CD1 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_add(0xC));
                let addo = 0xC;
                eax = eax.wrapping_add(0xC);
                fl_a = eax; fl_b = addo;
                self.m.w32(ebp.wrapping_sub(4), (eax));
                ebx = 0;
                eax = self.m.r32(ebx);
                eax = self.m.r32(ebp.wrapping_add(8));
                ebx = self.m.r32(ebp.wrapping_add(0xC));
                ebp = self.m.r32(ebp.wrapping_sub(4));
                esp = self.m.r32(ebx.wrapping_sub(4));
                pc = eax;
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5d8d01 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d8d01(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D8D01, 0);
        let mut pc = 0x5D8D01u32;
        loop {
            match pc {
            0x5D8D01 => {
                eax = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                { let t1 = self.m.r32(esp); let t2 = eax;
                self.m.w32(esp, (t2));
                eax = t1;
                }
                pc = eax;
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5d8d08 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d8d08(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D8D08, 0);
        let mut pc = 0x5D8D08u32;
        loop {
            match pc {
            0x5D8D08 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = 0;
                self.m.w32(ebp.wrapping_sub(4), (esi));
                self.m.w32(ebp.wrapping_sub(8), (0x5D8D31));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_sub(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D8D31);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5effc8(&mut r) { self.gen_bt.push(0x5D8D31); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D8D08, 0x5D8D31);
                eax = self.m.r32(ebp.wrapping_add(0xC));
                eax = self.m.r32(eax.wrapping_add(4));
                eax = eax & 0xFFFFFFFD;
                fl_a = eax; fl_b = 0;
                ecx = self.m.r32(ebp.wrapping_add(0xC));
                self.m.w32(ecx.wrapping_add(4), (eax));
                edi = 0;
                ebx = self.m.r32(ebp.wrapping_sub(4));
                self.m.w32(ebx, (edi));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp; ebp = self.m.r32(esp); esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5d8dda (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d8dda(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D8DDA, 0);
        let mut pc = 0x5D8DDAu32;
        loop {
            match pc {
            0x5D8DDA => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                fl_a = esp; fl_b = 0x38;
                esp = esp.wrapping_sub(0x38);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = self.m.r32(ebp.wrapping_add(8)); fl_b = 0x123;
                if fl_a != fl_b { pc = 0x5D8DFC; continue; }
                pc = 0x5D8DEA;
                continue;
            }
            0x5D8DEA => {
                eax = 0x5D8E83;
                ecx = self.m.r32(ebp.wrapping_add(0xC));
                self.m.w32(ecx, (eax));
                eax = 0;
                fl_a = 0; fl_b = 0;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                pc = 0x5D8EAC;
                continue;
            }
            0x5D8DFC => {
                { let v = (self.m.r32(ebp.wrapping_sub(0x28)) & 0); self.m.w32(ebp.wrapping_sub(0x28), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x28)); fl_b = 0;
                self.m.w32(ebp.wrapping_sub(0x24), (0x5D8EAF));
                eax = self.m.r32(0x696330);
                ecx = ebp.wrapping_sub(0x28);
                eax = eax ^ ecx;
                fl_a = eax; fl_b = 0;
                self.m.w32(ebp.wrapping_sub(0x20), (eax));
                eax = self.m.r32(ebp.wrapping_add(0x18));
                self.m.w32(ebp.wrapping_sub(0x1C), (eax));
                eax = self.m.r32(ebp.wrapping_add(0xC));
                self.m.w32(ebp.wrapping_sub(0x18), (eax));
                eax = self.m.r32(ebp.wrapping_add(0x1C));
                self.m.w32(ebp.wrapping_sub(0x14), (eax));
                eax = self.m.r32(ebp.wrapping_add(0x20));
                self.m.w32(ebp.wrapping_sub(0x10), (eax));
                { let v = (self.m.r32(ebp.wrapping_sub(0xC)) & 0); self.m.w32(ebp.wrapping_sub(0xC), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0xC)); fl_b = 0;
                { let v = (self.m.r32(ebp.wrapping_sub(8)) & 0); self.m.w32(ebp.wrapping_sub(8), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(8)); fl_b = 0;
                { let v = (self.m.r32(ebp.wrapping_sub(4)) & 0); self.m.w32(ebp.wrapping_sub(4), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                self.m.w32(ebp.wrapping_sub(0xC), (esp));
                self.m.w32(ebp.wrapping_sub(8), (ebp));
                eax = 0;
                self.m.w32(ebp.wrapping_sub(0x28), (eax));
                eax = ebp.wrapping_sub(0x28);
                self.m.w32(ebp.wrapping_sub(0x38), (1));
                eax = self.m.r32(ebp.wrapping_add(8));
                self.m.w32(ebp.wrapping_sub(0x34), (eax));
                eax = self.m.r32(ebp.wrapping_add(0x10));
                self.m.w32(ebp.wrapping_sub(0x30), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D8E68);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dcd75(&mut r) { self.gen_bt.push(0x5D8E68); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D8DDA, 0x5D8E68);
                eax = self.m.r32(eax.wrapping_add(0x80));
                self.m.w32(ebp.wrapping_sub(0x2C), (eax));
                eax = ebp.wrapping_sub(0x34);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_add(8));
                { let v = self.m.r32(eax); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(ebp.wrapping_sub(0x2C));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D8E7D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5D8E7D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D8DDA, 0x5D8E7D);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                { let v = (self.m.r32(ebp.wrapping_sub(0x38)) & 0); self.m.w32(ebp.wrapping_sub(0x38), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x38)); fl_b = 0;
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5D8EA0; continue; }
                pc = 0x5D8E89;
                continue;
            }
            0x5D8E89 => {
                ebx = 0;
                eax = self.m.r32(ebx);
                ebx = self.m.r32(ebp.wrapping_sub(0x28));
                self.m.w32(ebx, (eax));
                pc = 0x5D8EA9;
                continue;
            }
            0x5D8EA0 => {
                eax = self.m.r32(ebp.wrapping_sub(0x28));
                pc = 0x5D8EA9;
                continue;
            }
            0x5D8EA9 => {
                eax = self.m.r32(ebp.wrapping_sub(0x38));
                pc = 0x5D8EAC;
                continue;
            }
            0x5D8EAC => {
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

    /// WA 0x5d8f4c (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d8f4c(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D8F4C, 0);
        let mut pc = 0x5D8F4Cu32;
        loop {
            match pc {
            0x5D8F4C => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(ebp.wrapping_add(8));
                eax = self.m.r32(edi.wrapping_add(0x10));
                esi = self.m.r32(edi.wrapping_add(0xC));
                self.m.w32(ebp.wrapping_sub(4), (eax));
                ebx = esi;
                pc = 0x5D8F90;
                continue;
            }
            0x5D8F63 => {
                fl_a = esi; fl_b = 0xFFFFFFFF;
                if fl_a != fl_b { pc = 0x5D8F6D; continue; }
                pc = 0x5D8F68;
                continue;
            }
            0x5D8F68 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D8F6D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e049c(&mut r) { self.gen_bt.push(0x5D8F6D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D8F4C, 0x5D8F6D);
                pc = 0x5D8F6D;
                continue;
            }
            0x5D8F6D => {
                ecx = self.m.r32(ebp.wrapping_sub(4));
                esi = esi.wrapping_sub(1);
                fl_a = esi; fl_b = 0;
                eax = esi;
                eax = eax.wrapping_mul(0x14);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                ecx = self.m.r32(ebp.wrapping_add(0x10));
                fl_a = self.m.r32(eax.wrapping_add(4)); fl_b = ecx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5D8F85; continue; }
                pc = 0x5D8F80;
                continue;
            }
            0x5D8F80 => {
                fl_a = ecx; fl_b = self.m.r32(eax.wrapping_add(8));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5D8F8A; continue; }
                pc = 0x5D8F85;
                continue;
            }
            0x5D8F85 => {
                fl_a = esi; fl_b = 0xFFFFFFFF;
                if fl_a != fl_b { pc = 0x5D8F93; continue; }
                pc = 0x5D8F8A;
                continue;
            }
            0x5D8F8A => {
                { let v = (self.m.r32(ebp.wrapping_add(0xC)).wrapping_sub(1)); self.m.w32(ebp.wrapping_add(0xC), v); }
                fl_a = self.m.r32(ebp.wrapping_add(0xC)); fl_b = 0;
                ebx = self.m.r32(ebp.wrapping_add(8));
                pc = 0x5D8F90;
                continue;
            }
            0x5D8F90 => {
                self.m.w32(ebp.wrapping_add(8), (esi));
                pc = 0x5D8F93;
                continue;
            }
            0x5D8F93 => {
                fl_a = self.m.r32(ebp.wrapping_add(0xC)); fl_b = 0;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5D8F63; continue; }
                pc = 0x5D8F99;
                continue;
            }
            0x5D8F99 => {
                eax = self.m.r32(ebp.wrapping_add(0x14));
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = 0;
                self.m.w32(eax, (esi));
                eax = self.m.r32(ebp.wrapping_add(0x18));
                self.m.w32(eax, (ebx));
                fl_a = ebx; fl_b = self.m.r32(edi.wrapping_add(0xC));
                if fl_a > fl_b { pc = 0x5D8FAD; continue; }
                pc = 0x5D8FA9;
                continue;
            }
            0x5D8FA9 => {
                fl_a = esi; fl_b = ebx;
                if fl_a <= fl_b { pc = 0x5D8FB2; continue; }
                pc = 0x5D8FAD;
                continue;
            }
            0x5D8FAD => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D8FB2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e049c(&mut r) { self.gen_bt.push(0x5D8FB2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D8F4C, 0x5D8FB2);
                pc = 0x5D8FB2;
                continue;
            }
            0x5D8FB2 => {
                eax = esi;
                eax = eax.wrapping_mul(0x14);
                let addo = self.m.r32(ebp.wrapping_sub(4));
                eax = eax.wrapping_add(self.m.r32(ebp.wrapping_sub(4)));
                fl_a = eax; fl_b = addo;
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

    /// WA 0x5d8fbf (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d8fbf(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D8FBF, 0);
        let mut pc = 0x5D8FBFu32;
        loop {
            match pc {
            0x5D8FBF => {
                eax = self.m.r32(esp.wrapping_add(8));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(8));
                self.m.w32(esi, (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D8FCF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dcd75(&mut r) { self.gen_bt.push(0x5D8FCF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D8FBF, 0x5D8FCF);
                eax = self.m.r32(eax.wrapping_add(0x98));
                self.m.w32(esi.wrapping_add(4), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D8FDD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dcd75(&mut r) { self.gen_bt.push(0x5D8FDD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D8FBF, 0x5D8FDD);
                self.m.w32(eax.wrapping_add(0x98), (esi));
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

    /// WA 0x5d8fe7 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d8fe7(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D8FE7, 0);
        let mut pc = 0x5D8FE7u32;
        loop {
            match pc {
            0x5D8FE7 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D8FEC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dcd75(&mut r) { self.gen_bt.push(0x5D8FEC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D8FE7, 0x5D8FEC);
                eax = self.m.r32(eax.wrapping_add(0x98));
                pc = 0x5D8FFF;
                continue;
            }
            0x5D8FF4 => {
                ecx = self.m.r32(eax);
                fl_a = ecx; fl_b = self.m.r32(esp.wrapping_add(4));
                if fl_a == fl_b { pc = 0x5D9005; continue; }
                pc = 0x5D8FFC;
                continue;
            }
            0x5D8FFC => {
                eax = self.m.r32(eax.wrapping_add(4));
                pc = 0x5D8FFF;
                continue;
            }
            0x5D8FFF => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5D8FF4; continue; }
                pc = 0x5D9003;
                continue;
            }
            0x5D9003 => {
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5D9005 => {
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

    /// WA 0x5d9008 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d9008(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D9008, 0);
        let mut pc = 0x5D9008u32;
        loop {
            match pc {
            0x5D9008 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D900E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dcd75(&mut r) { self.gen_bt.push(0x5D900E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D9008, 0x5D900E);
                esi = self.m.r32(esp.wrapping_add(8));
                fl_a = esi; fl_b = self.m.r32(eax.wrapping_add(0x98));
                if fl_a != fl_b { pc = 0x5D902A; continue; }
                pc = 0x5D901A;
                continue;
            }
            0x5D901A => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D901F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dcd75(&mut r) { self.gen_bt.push(0x5D901F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D9008, 0x5D901F);
                ecx = self.m.r32(esi.wrapping_add(4));
                self.m.w32(eax.wrapping_add(0x98), (ecx));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5D902A => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D902F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dcd75(&mut r) { self.gen_bt.push(0x5D902F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D9008, 0x5D902F);
                eax = self.m.r32(eax.wrapping_add(0x98));
                pc = 0x5D9040;
                continue;
            }
            0x5D9037 => {
                ecx = self.m.r32(eax.wrapping_add(4));
                fl_a = esi; fl_b = ecx;
                if fl_a == fl_b { pc = 0x5D904C; continue; }
                pc = 0x5D903E;
                continue;
            }
            0x5D903E => {
                eax = ecx;
                pc = 0x5D9040;
                continue;
            }
            0x5D9040 => {
                fl_a = self.m.r32(eax.wrapping_add(4)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5D9037; continue; }
                pc = 0x5D9046;
                continue;
            }
            0x5D9046 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5E049C;
                continue;
            }
            0x5D904C => {
                ecx = self.m.r32(esi.wrapping_add(4));
                self.m.w32(eax.wrapping_add(4), (ecx));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5E0450 => {
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x681788; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E045C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d99ac(&mut r) { self.gen_bt.push(0x5E045C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D9008, 0x5E045C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E0461);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dcd75(&mut r) { self.gen_bt.push(0x5E0461); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D9008, 0x5E0461);
                eax = self.m.r32(eax.wrapping_add(0x78));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5E047E; continue; }
                pc = 0x5E0468;
                continue;
            }
            0x5E0468 => {
                { let v = (self.m.r32(ebp.wrapping_sub(4)) & 0); self.m.w32(ebp.wrapping_sub(4), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E046E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5E046E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D9008, 0x5E046E);
                pc = 0x5E0477;
                continue;
            }
            0x5E0477 => {
                self.m.w32(ebp.wrapping_sub(4), (0xFFFFFFFE));
                pc = 0x5E047E;
                continue;
            }
            0x5E047E => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E0483);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d8b76(&mut r) { self.gen_bt.push(0x5E0483); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D9008, 0x5E0483);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E0488);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d99f1(&mut r) { self.gen_bt.push(0x5E0488); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D9008, 0x5E0488);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5E049C => {
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x6817A8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E04A8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d99ac(&mut r) { self.gen_bt.push(0x5E04A8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D9008, 0x5E04A8);
                { let v = self.m.r32(0x6B2518); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E04B3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dcb59(&mut r) { self.gen_bt.push(0x5E04B3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D9008, 0x5E04B3);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5E04CE; continue; }
                pc = 0x5E04B8;
                continue;
            }
            0x5E04B8 => {
                { let v = (self.m.r32(ebp.wrapping_sub(4)) & 0); self.m.w32(ebp.wrapping_sub(4), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E04BE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5E04BE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D9008, 0x5E04BE);
                pc = 0x5E04C7;
                continue;
            }
            0x5E04C7 => {
                self.m.w32(ebp.wrapping_sub(4), (0xFFFFFFFE));
                pc = 0x5E04CE;
                continue;
            }
            0x5E04CE => {
                pc = 0x5E0450;
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5d9054 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d9054(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D9054, 0);
        let mut pc = 0x5D9054u32;
        loop {
            match pc {
            0x5D9054 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                fl_a = esp; fl_b = 0x18;
                esp = esp.wrapping_sub(0x18);
                eax = self.m.r32(0x696330);
                { let v = (self.m.r32(ebp.wrapping_sub(0x18)) & 0); self.m.w32(ebp.wrapping_sub(0x18), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x18)); fl_b = 0;
                ecx = ebp.wrapping_sub(0x18);
                eax = eax ^ ecx;
                fl_a = eax; fl_b = 0;
                ecx = self.m.r32(ebp.wrapping_add(8));
                self.m.w32(ebp.wrapping_sub(0x10), (eax));
                eax = self.m.r32(ebp.wrapping_add(0xC));
                self.m.w32(ebp.wrapping_sub(0xC), (eax));
                eax = self.m.r32(ebp.wrapping_add(0x14));
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                self.m.w32(ebp.wrapping_sub(0x14), (0x5D8DAA));
                self.m.w32(ebp.wrapping_sub(8), (ecx));
                self.m.w32(ebp.wrapping_sub(4), (eax));
                eax = 0;
                self.m.w32(ebp.wrapping_sub(0x18), (eax));
                eax = ebp.wrapping_sub(0x18);
                { let v = self.m.r32(ebp.wrapping_add(0x18)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D90A3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e8be0(&mut r) { self.gen_bt.push(0x5D90A3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D9054, 0x5D90A3);
                ecx = eax;
                eax = self.m.r32(ebp.wrapping_sub(0x18));
                eax = ecx;
                esp = ebp; ebp = self.m.r32(esp); esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5d90b4 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d90b4(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D90B4, 0);
        let mut pc = 0x5D90B4u32;
        loop {
            match pc {
            0x5D90B4 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x5D90CC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D90CC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5effc8(&mut r) { self.gen_bt.push(0x5D90CC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D90B4, 0x5D90CC);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

    /// WA 0x5d90cc (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d90cc(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D90CC, 0);
        let mut pc = 0x5D90CCu32;
        loop {
            match pc {
            0x5D90CC => {
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

    /// WA 0x5d90d4 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d90d4(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D90D4, 0);
        let mut pc = 0x5D90D4u32;
        loop {
            match pc {
            0x5D90D4 => {
                ecx = self.m.r32(esp.wrapping_add(4));
                fl_a = self.m.r32(ecx.wrapping_add(4)) & 6; fl_b = 0;
                eax = 1;
                if fl_a == 0 { pc = 0x5D9118; continue; }
                pc = 0x5D90E6;
                continue;
            }
            0x5D90E6 => {
                eax = self.m.r32(esp.wrapping_add(0x14));
                ecx = self.m.r32(eax.wrapping_sub(4));
                ecx = ecx ^ eax;
                fl_a = ecx; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D90F4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d956b(&mut r) { self.gen_bt.push(0x5D90F4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D90D4, 0x5D90F4);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(eax.wrapping_add(0x10));
                edx = self.m.r32(eax.wrapping_add(0x28));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(eax.wrapping_add(0x24));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D9105);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9119(&mut r) { self.gen_bt.push(0x5D9105); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D90D4, 0x5D9105);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = self.m.r32(esp.wrapping_add(8));
                edx = self.m.r32(esp.wrapping_add(0x10));
                self.m.w32(edx, (eax));
                eax = 3;
                pc = 0x5D9118;
                continue;
            }
            0x5D9118 => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5d9119 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d9119(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D9119, 0);
        let mut pc = 0x5D9119u32;
        loop {
            match pc {
            0x5D9119 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x10));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xFFFFFFFE; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x5D90D4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(0x696330);
                eax = eax ^ esp;
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(4);
                pc = 0x5D9142;
                continue;
            }
            0x5D9142 => {
                eax = self.m.r32(esp.wrapping_add(0x28));
                ebx = self.m.r32(eax.wrapping_add(8));
                esi = self.m.r32(eax.wrapping_add(0xC));
                fl_a = esi; fl_b = 0xFFFFFFFF;
                if fl_a == fl_b { pc = 0x5D918B; continue; }
                pc = 0x5D9151;
                continue;
            }
            0x5D9151 => {
                fl_a = self.m.r32(esp.wrapping_add(0x2C)); fl_b = 0xFFFFFFFF;
                if fl_a == fl_b { pc = 0x5D915E; continue; }
                pc = 0x5D9158;
                continue;
            }
            0x5D9158 => {
                fl_a = esi; fl_b = self.m.r32(esp.wrapping_add(0x2C));
                if fl_a <= fl_b { pc = 0x5D918B; continue; }
                pc = 0x5D915E;
                continue;
            }
            0x5D915E => {
                esi = esi.wrapping_add(esi.wrapping_mul(2));
                ecx = self.m.r32(ebx.wrapping_add(esi.wrapping_mul(4)));
                self.m.w32(esp.wrapping_add(0xC), (ecx));
                self.m.w32(eax.wrapping_add(0xC), (ecx));
                fl_a = self.m.r32(ebx.wrapping_add(esi.wrapping_mul(4)).wrapping_add(4)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5D9189; continue; }
                pc = 0x5D9172;
                continue;
            }
            0x5D9172 => {
                { let v = 0x101; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebx.wrapping_add(esi.wrapping_mul(4)).wrapping_add(8));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D9180);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d91c9(&mut r) { self.gen_bt.push(0x5D9180); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D9119, 0x5D9180);
                eax = self.m.r32(ebx.wrapping_add(esi.wrapping_mul(4)).wrapping_add(8));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D9189);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d91e8(&mut r) { self.gen_bt.push(0x5D9189); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D9119, 0x5D9189);
                pc = 0x5D9189;
                continue;
            }
            0x5D9189 => {
                pc = 0x5D9142;
                continue;
            }
            0x5D918B => {
                ecx = self.m.r32(esp.wrapping_add(4));
                let addo = 0x18;
                esp = esp.wrapping_add(0x18);
                fl_a = esp; fl_b = addo;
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

    /// WA 0x5d91c0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d91c0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D91C0, 0);
        let mut pc = 0x5D91C0u32;
        loop {
            match pc {
            0x5D91C0 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = 0x6962FC;
                pc = 0x5D91D4;
                continue;
            }
            0x5D91D4 => {
                self.m.w32(ebx.wrapping_add(8), (ecx));
                self.m.w32(ebx.wrapping_add(4), (eax));
                self.m.w32(ebx.wrapping_add(0xC), (ebp));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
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

    /// WA 0x5d91c9 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d91c9(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D91C9, 0);
        let mut pc = 0x5D91C9u32;
        loop {
            match pc {
            0x5D91C9 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = 0x6962FC;
                ecx = self.m.r32(esp.wrapping_add(0xC));
                self.m.w32(ebx.wrapping_add(8), (ecx));
                self.m.w32(ebx.wrapping_add(4), (eax));
                self.m.w32(ebx.wrapping_add(0xC), (ebp));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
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

    /// WA 0x5d91e8 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d91e8(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D91E8, 0);
        let mut pc = 0x5D91E8u32;
        loop {
            match pc {
            0x5D91E8 => {
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D91EA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5D91EA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D91E8, 0x5D91EA);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5d9540 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d9540(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D9540, 0);
        let mut pc = 0x5D9540u32;
        loop {
            match pc {
            0x5D9540 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(4);
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                eax = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                eax = !eax;
                ecx = ecx & eax;
                fl_a = ecx; fl_b = 0;
                eax = esp;
                eax = eax & 0xFFFFF000;
                fl_a = eax; fl_b = 0;
                pc = 0x5D9554;
                continue;
            }
            0x5D9554 => {
                fl_a = ecx; fl_b = eax;
                if fl_a < fl_b { pc = 0x5D9562; continue; }
                pc = 0x5D9558;
                continue;
            }
            0x5D9558 => {
                eax = ecx;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                { let t1 = esp; let t2 = eax;
                esp = t2;
                eax = t1;
                }
                eax = self.m.r32(eax);
                self.m.w32(esp, (eax));
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5D9562 => {
                fl_a = eax; fl_b = 0x1000;
                eax = eax.wrapping_sub(0x1000);
                fl_a = self.m.r32(eax) & eax; fl_b = 0;
                pc = 0x5D9554;
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5d957a (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d957a(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D957A, 0);
        let mut pc = 0x5D957Au32;
        loop {
            match pc {
            0x5D957A => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = self.m.r32(esp.wrapping_add(0xC));
                esp = esp.wrapping_sub(self.m.r32(esp.wrapping_add(0xC)));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(eax, (ebp));
                ebp = eax;
                eax = self.m.r32(0x696330);
                eax = eax ^ ebp;
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_sub(4)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_sub(4), (0xFFFFFFFF));
                eax = ebp.wrapping_sub(0xC);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5d95ad (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d95ad(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D95AD, 0);
        let mut pc = 0x5D95ADu32;
        loop {
            match pc {
            0x5D95AD => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = self.m.r32(esp.wrapping_add(0xC));
                esp = esp.wrapping_sub(self.m.r32(esp.wrapping_add(0xC)));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(eax, (ebp));
                ebp = eax;
                eax = self.m.r32(0x696330);
                eax = eax ^ ebp;
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_sub(0x10), (esp));
                { let v = self.m.r32(ebp.wrapping_sub(4)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_sub(4), (0xFFFFFFFF));
                eax = ebp.wrapping_sub(0xC);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5d95e3 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d95e3(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D95E3, 0);
        let mut pc = 0x5D95E3u32;
        loop {
            match pc {
            0x5D95E3 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = self.m.r32(esp.wrapping_add(0xC));
                esp = esp.wrapping_sub(self.m.r32(esp.wrapping_add(0xC)));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(eax, (ebp));
                ebp = eax;
                eax = self.m.r32(0x696330);
                eax = eax ^ ebp;
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_sub(0x10), (eax));
                { let v = self.m.r32(ebp.wrapping_sub(4)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_sub(4), (0xFFFFFFFF));
                eax = ebp.wrapping_sub(0xC);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5d9619 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d9619(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D9619, 0);
        let mut pc = 0x5D9619u32;
        loop {
            match pc {
            0x5D9619 => {
                ecx = self.m.r32(ebp.wrapping_sub(0xC));
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5d962d (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d962d(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D962D, 0);
        let mut pc = 0x5D962Du32;
        loop {
            match pc {
            0x5D9619 => {
                ecx = self.m.r32(ebp.wrapping_sub(0xC));
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5D962D => {
                ecx = self.m.r32(ebp.wrapping_sub(0x10));
                ecx = ecx ^ ebp;
                fl_a = ecx; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D9637);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d956b(&mut r) { self.gen_bt.push(0x5D9637); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D962D, 0x5D9637);
                pc = 0x5D9619;
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5d9657 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d9657(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D9657, 0);
        let mut pc = 0x5D9657u32;
        loop {
            match pc {
            0x5D9657 => {
                eax = self.m.r32(esp.wrapping_add(4));
                pc = 0x5D965B;
                continue;
            }
            0x5D965B => {
                ecx = (ecx & !0xFFFF) | (((self.m.r16(eax) as u32)) & 0xFFFF);
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                fl_a = (((ecx & 0xFFFF) & (ecx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5D965B; continue; }
                pc = 0x5D9665;
                continue;
            }
            0x5D9665 => {
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(4));
                eax = eax.wrapping_sub(self.m.r32(esp.wrapping_add(4)));
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5d9670 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d9670(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D9670, 0);
        let mut pc = 0x5D9670u32;
        loop {
            match pc {
            0x5D9670 => {
                ecx = self.m.r32(esp.wrapping_add(4));
                fl_a = ecx & 3; fl_b = 0;
                if fl_a == 0 { pc = 0x5D96A0; continue; }
                pc = 0x5D967C;
                continue;
            }
            0x5D967C => {
                eax = (eax & !0xFF) | (((self.m.r8(ecx) as u32)) & 0xFF);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5D96D3; continue; }
                pc = 0x5D9685;
                continue;
            }
            0x5D9685 => {
                fl_a = ecx & 3; fl_b = 0;
                if fl_a != 0 { pc = 0x5D967C; continue; }
                pc = 0x5D968D;
                continue;
            }
            0x5D968D => {
                let addo = 0;
                eax = eax.wrapping_add(0);
                fl_a = eax; fl_b = addo;
                pc = 0x5D96A0;
                continue;
            }
            0x5D96A0 => {
                eax = self.m.r32(ecx);
                edx = 0x7EFEFEFF;
                let addo = eax;
                edx = edx.wrapping_add(eax);
                fl_a = edx; fl_b = addo;
                eax = eax ^ 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                fl_a = eax & 0x81010100; fl_b = 0;
                if fl_a == 0 { pc = 0x5D96A0; continue; }
                pc = 0x5D96B8;
                continue;
            }
            0x5D96B8 => {
                eax = self.m.r32(ecx.wrapping_sub(4));
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5D96F1; continue; }
                pc = 0x5D96BF;
                continue;
            }
            0x5D96BF => {
                fl_a = ((((eax >> 8) & 0xFF) & ((eax >> 8) & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5D96E7; continue; }
                pc = 0x5D96C3;
                continue;
            }
            0x5D96C3 => {
                fl_a = eax & 0xFF0000; fl_b = 0;
                if fl_a == 0 { pc = 0x5D96DD; continue; }
                pc = 0x5D96CA;
                continue;
            }
            0x5D96CA => {
                fl_a = eax & 0xFF000000; fl_b = 0;
                if fl_a == 0 { pc = 0x5D96D3; continue; }
                pc = 0x5D96D1;
                continue;
            }
            0x5D96D1 => {
                pc = 0x5D96A0;
                continue;
            }
            0x5D96D3 => {
                eax = ecx.wrapping_sub(1);
                ecx = self.m.r32(esp.wrapping_add(4));
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5D96DD => {
                eax = ecx.wrapping_sub(2);
                ecx = self.m.r32(esp.wrapping_add(4));
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5D96E7 => {
                eax = ecx.wrapping_sub(3);
                ecx = self.m.r32(esp.wrapping_add(4));
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5D96F1 => {
                eax = ecx.wrapping_sub(4);
                ecx = self.m.r32(esp.wrapping_add(4));
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5d9760 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d9760(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D9760, 0);
        let mut pc = 0x5D9760u32;
        loop {
            match pc {
            0x5D9760 => {
                fl_a = esp; fl_b = 0x14;
                esp = esp.wrapping_sub(0x14);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x20));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ebx.wrapping_add(8));
                esi = esi ^ self.m.r32(0x696330);
                fl_a = esi; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi);
                fl_a = eax; fl_b = 0xFFFFFFFE;
                self.m.w8(esp.wrapping_add(0x13), (0) as u8);
                self.m.w32(esp.wrapping_add(0x18), (1));
                edi = ebx.wrapping_add(0x10);
                if fl_a == fl_b { pc = 0x5D9798; continue; }
                pc = 0x5D978B;
                continue;
            }
            0x5D978B => {
                ecx = self.m.r32(esi.wrapping_add(4));
                let addo = edi;
                ecx = ecx.wrapping_add(edi);
                fl_a = ecx; fl_b = addo;
                ecx = ecx ^ self.m.r32(eax.wrapping_add(edi.wrapping_mul(1)));
                fl_a = ecx; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D9798);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d956b(&mut r) { self.gen_bt.push(0x5D9798); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D9760, 0x5D9798);
                pc = 0x5D9798;
                continue;
            }
            0x5D9798 => {
                ecx = self.m.r32(esi.wrapping_add(0xC));
                eax = self.m.r32(esi.wrapping_add(8));
                let addo = edi;
                ecx = ecx.wrapping_add(edi);
                fl_a = ecx; fl_b = addo;
                ecx = ecx ^ self.m.r32(eax.wrapping_add(edi.wrapping_mul(1)));
                fl_a = ecx; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D97A8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d956b(&mut r) { self.gen_bt.push(0x5D97A8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D9760, 0x5D97A8);
                eax = self.m.r32(esp.wrapping_add(0x28));
                fl_a = (((self.m.r8(eax.wrapping_add(4)) as u32) & 0x66) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5D98D5; continue; }
                pc = 0x5D97B6;
                continue;
            }
            0x5D97B6 => {
                ebp = self.m.r32(ebx.wrapping_add(0xC));
                fl_a = ebp; fl_b = 0xFFFFFFFE;
                ecx = self.m.r32(esp.wrapping_add(0x30));
                edx = esp.wrapping_add(0x1C);
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                self.m.w32(esp.wrapping_add(0x20), (ecx));
                self.m.w32(ebx.wrapping_sub(4), (edx));
                if fl_a == fl_b { pc = 0x5D982F; continue; }
                pc = 0x5D97D1;
                continue;
            }
            0x5D97D1 => {
                eax = ebp.wrapping_add(ebp.wrapping_mul(2));
                ecx = self.m.r32(esi.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x14));
                fl_a = ecx & ecx; fl_b = 0;
                ebx = esi.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x10);
                eax = self.m.r32(ebx);
                self.m.w32(esp.wrapping_add(0x14), (eax));
                if fl_a == 0 { pc = 0x5D97FD; continue; }
                pc = 0x5D97E7;
                continue;
            }
            0x5D97E7 => {
                edx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D97EE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e377e(&mut r) { self.gen_bt.push(0x5D97EE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D9760, 0x5D97EE);
                fl_a = eax & eax; fl_b = 0;
                self.m.w8(esp.wrapping_add(0x13), (1) as u8);
                if (fl_a as i32) < 0 { pc = 0x5D983B; continue; }
                pc = 0x5D97F7;
                continue;
            }
            0x5D97F7 => {
                if (fl_a as i32) > 0 { pc = 0x5D9845; continue; }
                pc = 0x5D97F9;
                continue;
            }
            0x5D97F9 => {
                eax = self.m.r32(esp.wrapping_add(0x14));
                pc = 0x5D97FD;
                continue;
            }
            0x5D97FD => {
                fl_a = eax; fl_b = 0xFFFFFFFE;
                ebp = eax;
                if fl_a != fl_b { pc = 0x5D97D1; continue; }
                pc = 0x5D9804;
                continue;
            }
            0x5D9804 => {
                fl_a = (((self.m.r8(esp.wrapping_add(0x13)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x5D982F; continue; }
                pc = 0x5D980B;
                continue;
            }
            0x5D980B => {
                eax = self.m.r32(esi);
                fl_a = eax; fl_b = 0xFFFFFFFE;
                if fl_a == fl_b { pc = 0x5D981F; continue; }
                pc = 0x5D9812;
                continue;
            }
            0x5D9812 => {
                ecx = self.m.r32(esi.wrapping_add(4));
                let addo = edi;
                ecx = ecx.wrapping_add(edi);
                fl_a = ecx; fl_b = addo;
                ecx = ecx ^ self.m.r32(eax.wrapping_add(edi.wrapping_mul(1)));
                fl_a = ecx; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D981F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d956b(&mut r) { self.gen_bt.push(0x5D981F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D9760, 0x5D981F);
                pc = 0x5D981F;
                continue;
            }
            0x5D981F => {
                ecx = self.m.r32(esi.wrapping_add(0xC));
                eax = self.m.r32(esi.wrapping_add(8));
                let addo = edi;
                ecx = ecx.wrapping_add(edi);
                fl_a = ecx; fl_b = addo;
                ecx = ecx ^ self.m.r32(eax.wrapping_add(edi.wrapping_mul(1)));
                fl_a = ecx; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D982F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d956b(&mut r) { self.gen_bt.push(0x5D982F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D9760, 0x5D982F);
                pc = 0x5D982F;
                continue;
            }
            0x5D982F => {
                eax = self.m.r32(esp.wrapping_add(0x18));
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
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5D983B => {
                self.m.w32(esp.wrapping_add(0x18), (0));
                pc = 0x5D980B;
                continue;
            }
            0x5D9845 => {
                ecx = self.m.r32(esp.wrapping_add(0x28));
                fl_a = self.m.r32(ecx); fl_b = 0xE06D7363;
                if fl_a != fl_b { pc = 0x5D987B; continue; }
                pc = 0x5D9851;
                continue;
            }
            0x5D9851 => {
                fl_a = self.m.r32(0x61FA60); fl_b = 0;
                if fl_a == fl_b { pc = 0x5D987B; continue; }
                pc = 0x5D985A;
                continue;
            }
            0x5D985A => {
                { let v = 0x61FA60; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D9864);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e05d0(&mut r) { self.gen_bt.push(0x5D9864); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D9760, 0x5D9864);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5D987B; continue; }
                pc = 0x5D986B;
                continue;
            }
            0x5D986B => {
                edx = self.m.r32(esp.wrapping_add(0x28));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61FA60);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D9878);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5D9878); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D9760, 0x5D9878);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                pc = 0x5D987B;
                continue;
            }
            0x5D987B => {
                ecx = self.m.r32(esp.wrapping_add(0x2C));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D9884);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e37ae(&mut r) { self.gen_bt.push(0x5D9884); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D9760, 0x5D9884);
                eax = self.m.r32(esp.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(0xC)); fl_b = ebp;
                if fl_a == fl_b { pc = 0x5D98A0; continue; }
                pc = 0x5D988D;
                continue;
            }
            0x5D988D => {
                { let v = 0x696330; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ebp;
                ecx = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D989C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e37c8(&mut r) { self.gen_bt.push(0x5D989C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D9760, 0x5D989C);
                eax = self.m.r32(esp.wrapping_add(0x2C));
                pc = 0x5D98A0;
                continue;
            }
            0x5D98A0 => {
                ecx = self.m.r32(esp.wrapping_add(0x14));
                self.m.w32(eax.wrapping_add(0xC), (ecx));
                eax = self.m.r32(esi);
                fl_a = eax; fl_b = 0xFFFFFFFE;
                if fl_a == fl_b { pc = 0x5D98BB; continue; }
                pc = 0x5D98AE;
                continue;
            }
            0x5D98AE => {
                ecx = self.m.r32(esi.wrapping_add(4));
                let addo = edi;
                ecx = ecx.wrapping_add(edi);
                fl_a = ecx; fl_b = addo;
                ecx = ecx ^ self.m.r32(eax.wrapping_add(edi.wrapping_mul(1)));
                fl_a = ecx; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D98BB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d956b(&mut r) { self.gen_bt.push(0x5D98BB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D9760, 0x5D98BB);
                pc = 0x5D98BB;
                continue;
            }
            0x5D98BB => {
                ecx = self.m.r32(esi.wrapping_add(0xC));
                edx = self.m.r32(esi.wrapping_add(8));
                let addo = edi;
                ecx = ecx.wrapping_add(edi);
                fl_a = ecx; fl_b = addo;
                ecx = ecx ^ self.m.r32(edx.wrapping_add(edi.wrapping_mul(1)));
                fl_a = ecx; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D98CB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d956b(&mut r) { self.gen_bt.push(0x5D98CB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D9760, 0x5D98CB);
                ecx = self.m.r32(ebx.wrapping_add(8));
                edx = edi;
                pc = 0x5E3795;
                continue;
            }
            0x5D98D5 => {
                fl_a = self.m.r32(ebx.wrapping_add(0xC)); fl_b = 0xFFFFFFFE;
                if fl_a == fl_b { pc = 0x5D982F; continue; }
                pc = 0x5D98DF;
                continue;
            }
            0x5D98DF => {
                { let v = 0x696330; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                edx = 0xFFFFFFFE;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5D98F1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e37c8(&mut r) { self.gen_bt.push(0x5D98F1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D9760, 0x5D98F1);
                pc = 0x5D980B;
                continue;
            }
            0x5E3795 => {
                ebp = edx;
                esi = ecx;
                eax = ecx;
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E37A2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d91c9(&mut r) { self.gen_bt.push(0x5E37A2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5D9760, 0x5E37A2);
                eax = 0;
                fl_a = 0; fl_b = 0;
                ebx = 0;
                fl_a = 0; fl_b = 0;
                ecx = 0;
                fl_a = 0; fl_b = 0;
                edx = 0;
                fl_a = 0; fl_b = 0;
                edi = 0;
                fl_a = 0; fl_b = 0;
                pc = esi;
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5d9900 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d9900(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D9900, 0);
        let mut pc = 0x5D9900u32;
        loop {
            match pc {
            0x5D9540 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(4);
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                eax = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                eax = !eax;
                ecx = ecx & eax;
                fl_a = ecx; fl_b = 0;
                eax = esp;
                eax = eax & 0xFFFFF000;
                fl_a = eax; fl_b = 0;
                pc = 0x5D9554;
                continue;
            }
            0x5D9554 => {
                fl_a = ecx; fl_b = eax;
                if fl_a < fl_b { pc = 0x5D9562; continue; }
                pc = 0x5D9558;
                continue;
            }
            0x5D9558 => {
                eax = ecx;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                { let t1 = esp; let t2 = eax;
                esp = t2;
                eax = t1;
                }
                eax = self.m.r32(eax);
                self.m.w32(esp, (eax));
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5D9562 => {
                fl_a = eax; fl_b = 0x1000;
                eax = eax.wrapping_sub(0x1000);
                fl_a = self.m.r32(eax) & eax; fl_b = 0;
                pc = 0x5D9554;
                continue;
            }
            0x5D9900 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(8);
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                ecx = ecx & 0xF;
                fl_a = ecx; fl_b = 0;
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                ecx = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                eax = eax | ecx;
                fl_a = eax; fl_b = 0;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5D9540;
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5d99ac (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d99ac(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D99AC, 0);
        let mut pc = 0x5D99ACu32;
        loop {
            match pc {
            0x5D99AC => {
                { let v = 0x5D9760; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x10));
                self.m.w32(esp.wrapping_add(0x10), (ebp));
                ebp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = eax;
                esp = esp.wrapping_sub(eax);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(0x696330);
                { let v = (self.m.r32(ebp.wrapping_sub(4)) ^ eax); self.m.w32(ebp.wrapping_sub(4), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                eax = eax ^ ebp;
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_sub(0x18), (esp));
                { let v = self.m.r32(ebp.wrapping_sub(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_sub(4));
                self.m.w32(ebp.wrapping_sub(4), (0xFFFFFFFE));
                self.m.w32(ebp.wrapping_sub(8), (eax));
                eax = ebp.wrapping_sub(0x10);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5d99f1 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d99f1(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D99F1, 0);
        let mut pc = 0x5D99F1u32;
        loop {
            match pc {
            0x5D99F1 => {
                ecx = self.m.r32(ebp.wrapping_sub(0x10));
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5d9a05 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5d9a05(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5D9A05, 0);
        let mut pc = 0x5D9A05u32;
        loop {
            match pc {
            0x5D9A05 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(ebp.wrapping_add(0x10));
                eax = edi;
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_sub(0);
                if fl_a == fl_b { pc = 0x5DAFFD; continue; }
                pc = 0x5D9A18;
                continue;
            }
            0x5D9A18 => {
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5DAFEC; continue; }
                pc = 0x5D9A1F;
                continue;
            }
            0x5D9A1F => {
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5DAFBE; continue; }
                pc = 0x5D9A26;
                continue;
            }
            0x5D9A26 => {
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5DAF76; continue; }
                pc = 0x5D9A2D;
                continue;
            }
            0x5D9A2D => {
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5DAEED; continue; }
                pc = 0x5D9A34;
                continue;
            }
            0x5D9A34 => {
                ecx = self.m.r32(ebp.wrapping_add(0xC));
                eax = self.m.r32(ebp.wrapping_add(8));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x20; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5D9EB5;
                continue;
            }
            0x5D9A43 => {
                esi = self.m.r32(eax);
                fl_a = esi; fl_b = self.m.r32(ecx);
                if fl_a == fl_b { pc = 0x5D9AC5; continue; }
                pc = 0x5D9A49;
                continue;
            }
            0x5D9A49 => {
                esi = (self.m.r8(eax) as u32);
                ebx = (self.m.r8(ecx) as u32);
                fl_a = esi; fl_b = ebx;
                esi = esi.wrapping_sub(ebx);
                if fl_a == fl_b { pc = 0x5D9A68; continue; }
                pc = 0x5D9A53;
                continue;
            }
            0x5D9A53 => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                ebx = (ebx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                ebx = ebx.wrapping_add(ebx.wrapping_mul(1)).wrapping_sub(1);
                esi = ebx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5D9A68;
                continue;
            }
            0x5D9A68 => {
                esi = (self.m.r8(eax.wrapping_add(1)) as u32);
                ebx = (self.m.r8(ecx.wrapping_add(1)) as u32);
                fl_a = esi; fl_b = ebx;
                esi = esi.wrapping_sub(ebx);
                if fl_a == fl_b { pc = 0x5D9A89; continue; }
                pc = 0x5D9A74;
                continue;
            }
            0x5D9A74 => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                ebx = (ebx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                ebx = ebx.wrapping_add(ebx.wrapping_mul(1)).wrapping_sub(1);
                esi = ebx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5D9A89;
                continue;
            }
            0x5D9A89 => {
                esi = (self.m.r8(eax.wrapping_add(2)) as u32);
                ebx = (self.m.r8(ecx.wrapping_add(2)) as u32);
                fl_a = esi; fl_b = ebx;
                esi = esi.wrapping_sub(ebx);
                if fl_a == fl_b { pc = 0x5D9AAA; continue; }
                pc = 0x5D9A95;
                continue;
            }
            0x5D9A95 => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                ebx = (ebx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                ebx = ebx.wrapping_add(ebx.wrapping_mul(1)).wrapping_sub(1);
                esi = ebx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5D9AAA;
                continue;
            }
            0x5D9AAA => {
                esi = (self.m.r8(eax.wrapping_add(3)) as u32);
                ebx = (self.m.r8(ecx.wrapping_add(3)) as u32);
                fl_a = esi; fl_b = ebx;
                esi = esi.wrapping_sub(ebx);
                if fl_a == fl_b { pc = 0x5D9AC7; continue; }
                pc = 0x5D9AB6;
                continue;
            }
            0x5D9AB6 => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                ebx = (ebx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                ebx = ebx.wrapping_add(ebx.wrapping_mul(1)).wrapping_sub(1);
                esi = ebx;
                pc = 0x5D9AC7;
                continue;
            }
            0x5D9AC5 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5D9AC7;
                continue;
            }
            0x5D9AC7 => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5D9ACF;
                continue;
            }
            0x5D9ACF => {
                esi = self.m.r32(eax.wrapping_add(4));
                fl_a = esi; fl_b = self.m.r32(ecx.wrapping_add(4));
                if fl_a == fl_b { pc = 0x5D9B55; continue; }
                pc = 0x5D9AD7;
                continue;
            }
            0x5D9AD7 => {
                esi = (self.m.r8(eax.wrapping_add(4)) as u32);
                ebx = (self.m.r8(ecx.wrapping_add(4)) as u32);
                fl_a = esi; fl_b = ebx;
                esi = esi.wrapping_sub(ebx);
                if fl_a == fl_b { pc = 0x5D9AF8; continue; }
                pc = 0x5D9AE3;
                continue;
            }
            0x5D9AE3 => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                ebx = (ebx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                ebx = ebx.wrapping_add(ebx.wrapping_mul(1)).wrapping_sub(1);
                esi = ebx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5D9AF8;
                continue;
            }
            0x5D9AF8 => {
                esi = (self.m.r8(eax.wrapping_add(5)) as u32);
                ebx = (self.m.r8(ecx.wrapping_add(5)) as u32);
                fl_a = esi; fl_b = ebx;
                esi = esi.wrapping_sub(ebx);
                if fl_a == fl_b { pc = 0x5D9B19; continue; }
                pc = 0x5D9B04;
                continue;
            }
            0x5D9B04 => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                ebx = (ebx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                ebx = ebx.wrapping_add(ebx.wrapping_mul(1)).wrapping_sub(1);
                esi = ebx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5D9B19;
                continue;
            }
            0x5D9B19 => {
                esi = (self.m.r8(eax.wrapping_add(6)) as u32);
                ebx = (self.m.r8(ecx.wrapping_add(6)) as u32);
                fl_a = esi; fl_b = ebx;
                esi = esi.wrapping_sub(ebx);
                if fl_a == fl_b { pc = 0x5D9B3A; continue; }
                pc = 0x5D9B25;
                continue;
            }
            0x5D9B25 => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                ebx = (ebx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                ebx = ebx.wrapping_add(ebx.wrapping_mul(1)).wrapping_sub(1);
                esi = ebx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5D9B3A;
                continue;
            }
            0x5D9B3A => {
                esi = (self.m.r8(eax.wrapping_add(7)) as u32);
                ebx = (self.m.r8(ecx.wrapping_add(7)) as u32);
                fl_a = esi; fl_b = ebx;
                esi = esi.wrapping_sub(ebx);
                if fl_a == fl_b { pc = 0x5D9B57; continue; }
                pc = 0x5D9B46;
                continue;
            }
            0x5D9B46 => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                ebx = (ebx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                ebx = ebx.wrapping_add(ebx.wrapping_mul(1)).wrapping_sub(1);
                esi = ebx;
                pc = 0x5D9B57;
                continue;
            }
            0x5D9B55 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5D9B57;
                continue;
            }
            0x5D9B57 => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5D9B5F;
                continue;
            }
            0x5D9B5F => {
                esi = self.m.r32(eax.wrapping_add(8));
                fl_a = esi; fl_b = self.m.r32(ecx.wrapping_add(8));
                if fl_a == fl_b { pc = 0x5D9BE5; continue; }
                pc = 0x5D9B67;
                continue;
            }
            0x5D9B67 => {
                esi = (self.m.r8(eax.wrapping_add(8)) as u32);
                ebx = (self.m.r8(ecx.wrapping_add(8)) as u32);
                fl_a = esi; fl_b = ebx;
                esi = esi.wrapping_sub(ebx);
                if fl_a == fl_b { pc = 0x5D9B88; continue; }
                pc = 0x5D9B73;
                continue;
            }
            0x5D9B73 => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                ebx = (ebx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                ebx = ebx.wrapping_add(ebx.wrapping_mul(1)).wrapping_sub(1);
                esi = ebx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5D9B88;
                continue;
            }
            0x5D9B88 => {
                esi = (self.m.r8(eax.wrapping_add(9)) as u32);
                ebx = (self.m.r8(ecx.wrapping_add(9)) as u32);
                fl_a = esi; fl_b = ebx;
                esi = esi.wrapping_sub(ebx);
                if fl_a == fl_b { pc = 0x5D9BA9; continue; }
                pc = 0x5D9B94;
                continue;
            }
            0x5D9B94 => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                ebx = (ebx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                ebx = ebx.wrapping_add(ebx.wrapping_mul(1)).wrapping_sub(1);
                esi = ebx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5D9BA9;
                continue;
            }
            0x5D9BA9 => {
                esi = (self.m.r8(eax.wrapping_add(0xA)) as u32);
                ebx = (self.m.r8(ecx.wrapping_add(0xA)) as u32);
                fl_a = esi; fl_b = ebx;
                esi = esi.wrapping_sub(ebx);
                if fl_a == fl_b { pc = 0x5D9BCA; continue; }
                pc = 0x5D9BB5;
                continue;
            }
            0x5D9BB5 => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                ebx = (ebx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                ebx = ebx.wrapping_add(ebx.wrapping_mul(1)).wrapping_sub(1);
                esi = ebx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5D9BCA;
                continue;
            }
            0x5D9BCA => {
                esi = (self.m.r8(eax.wrapping_add(0xB)) as u32);
                ebx = (self.m.r8(ecx.wrapping_add(0xB)) as u32);
                fl_a = esi; fl_b = ebx;
                esi = esi.wrapping_sub(ebx);
                if fl_a == fl_b { pc = 0x5D9BE7; continue; }
                pc = 0x5D9BD6;
                continue;
            }
            0x5D9BD6 => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                ebx = (ebx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                ebx = ebx.wrapping_add(ebx.wrapping_mul(1)).wrapping_sub(1);
                esi = ebx;
                pc = 0x5D9BE7;
                continue;
            }
            0x5D9BE5 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5D9BE7;
                continue;
            }
            0x5D9BE7 => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5D9BEF;
                continue;
            }
            0x5D9BEF => {
                esi = self.m.r32(eax.wrapping_add(0xC));
                fl_a = esi; fl_b = self.m.r32(ecx.wrapping_add(0xC));
                if fl_a == fl_b { pc = 0x5D9C75; continue; }
                pc = 0x5D9BF7;
                continue;
            }
            0x5D9BF7 => {
                esi = (self.m.r8(eax.wrapping_add(0xC)) as u32);
                ebx = (self.m.r8(ecx.wrapping_add(0xC)) as u32);
                fl_a = esi; fl_b = ebx;
                esi = esi.wrapping_sub(ebx);
                if fl_a == fl_b { pc = 0x5D9C18; continue; }
                pc = 0x5D9C03;
                continue;
            }
            0x5D9C03 => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                ebx = (ebx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                ebx = ebx.wrapping_add(ebx.wrapping_mul(1)).wrapping_sub(1);
                esi = ebx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5D9C18;
                continue;
            }
            0x5D9C18 => {
                esi = (self.m.r8(eax.wrapping_add(0xD)) as u32);
                ebx = (self.m.r8(ecx.wrapping_add(0xD)) as u32);
                fl_a = esi; fl_b = ebx;
                esi = esi.wrapping_sub(ebx);
                if fl_a == fl_b { pc = 0x5D9C39; continue; }
                pc = 0x5D9C24;
                continue;
            }
            0x5D9C24 => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                ebx = (ebx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                ebx = ebx.wrapping_add(ebx.wrapping_mul(1)).wrapping_sub(1);
                esi = ebx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5D9C39;
                continue;
            }
            0x5D9C39 => {
                esi = (self.m.r8(eax.wrapping_add(0xE)) as u32);
                ebx = (self.m.r8(ecx.wrapping_add(0xE)) as u32);
                fl_a = esi; fl_b = ebx;
                esi = esi.wrapping_sub(ebx);
                if fl_a == fl_b { pc = 0x5D9C5A; continue; }
                pc = 0x5D9C45;
                continue;
            }
            0x5D9C45 => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                ebx = (ebx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                ebx = ebx.wrapping_add(ebx.wrapping_mul(1)).wrapping_sub(1);
                esi = ebx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5D9C5A;
                continue;
            }
            0x5D9C5A => {
                esi = (self.m.r8(eax.wrapping_add(0xF)) as u32);
                ebx = (self.m.r8(ecx.wrapping_add(0xF)) as u32);
                fl_a = esi; fl_b = ebx;
                esi = esi.wrapping_sub(ebx);
                if fl_a == fl_b { pc = 0x5D9C77; continue; }
                pc = 0x5D9C66;
                continue;
            }
            0x5D9C66 => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                ebx = (ebx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                ebx = ebx.wrapping_add(ebx.wrapping_mul(1)).wrapping_sub(1);
                esi = ebx;
                pc = 0x5D9C77;
                continue;
            }
            0x5D9C75 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5D9C77;
                continue;
            }
            0x5D9C77 => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5D9C7F;
                continue;
            }
            0x5D9C7F => {
                esi = self.m.r32(eax.wrapping_add(0x10));
                fl_a = esi; fl_b = self.m.r32(ecx.wrapping_add(0x10));
                if fl_a == fl_b { pc = 0x5D9D05; continue; }
                pc = 0x5D9C87;
                continue;
            }
            0x5D9C87 => {
                ebx = (self.m.r8(ecx.wrapping_add(0x10)) as u32);
                esi = (self.m.r8(eax.wrapping_add(0x10)) as u32);
                fl_a = esi; fl_b = ebx;
                esi = esi.wrapping_sub(ebx);
                if fl_a == fl_b { pc = 0x5D9CA8; continue; }
                pc = 0x5D9C93;
                continue;
            }
            0x5D9C93 => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                ebx = (ebx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                ebx = ebx.wrapping_add(ebx.wrapping_mul(1)).wrapping_sub(1);
                esi = ebx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5D9CA8;
                continue;
            }
            0x5D9CA8 => {
                esi = (self.m.r8(eax.wrapping_add(0x11)) as u32);
                ebx = (self.m.r8(ecx.wrapping_add(0x11)) as u32);
                fl_a = esi; fl_b = ebx;
                esi = esi.wrapping_sub(ebx);
                if fl_a == fl_b { pc = 0x5D9CC9; continue; }
                pc = 0x5D9CB4;
                continue;
            }
            0x5D9CB4 => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                ebx = (ebx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                ebx = ebx.wrapping_add(ebx.wrapping_mul(1)).wrapping_sub(1);
                esi = ebx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5D9CC9;
                continue;
            }
            0x5D9CC9 => {
                esi = (self.m.r8(eax.wrapping_add(0x12)) as u32);
                ebx = (self.m.r8(ecx.wrapping_add(0x12)) as u32);
                fl_a = esi; fl_b = ebx;
                esi = esi.wrapping_sub(ebx);
                if fl_a == fl_b { pc = 0x5D9CEA; continue; }
                pc = 0x5D9CD5;
                continue;
            }
            0x5D9CD5 => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                ebx = (ebx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                ebx = ebx.wrapping_add(ebx.wrapping_mul(1)).wrapping_sub(1);
                esi = ebx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5D9CEA;
                continue;
            }
            0x5D9CEA => {
                esi = (self.m.r8(eax.wrapping_add(0x13)) as u32);
                ebx = (self.m.r8(ecx.wrapping_add(0x13)) as u32);
                fl_a = esi; fl_b = ebx;
                esi = esi.wrapping_sub(ebx);
                if fl_a == fl_b { pc = 0x5D9D07; continue; }
                pc = 0x5D9CF6;
                continue;
            }
            0x5D9CF6 => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                ebx = (ebx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                ebx = ebx.wrapping_add(ebx.wrapping_mul(1)).wrapping_sub(1);
                esi = ebx;
                pc = 0x5D9D07;
                continue;
            }
            0x5D9D05 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5D9D07;
                continue;
            }
            0x5D9D07 => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5D9D0F;
                continue;
            }
            0x5D9D0F => {
                esi = self.m.r32(eax.wrapping_add(0x14));
                fl_a = esi; fl_b = self.m.r32(ecx.wrapping_add(0x14));
                if fl_a == fl_b { pc = 0x5D9D95; continue; }
                pc = 0x5D9D17;
                continue;
            }
            0x5D9D17 => {
                esi = (self.m.r8(eax.wrapping_add(0x14)) as u32);
                ebx = (self.m.r8(ecx.wrapping_add(0x14)) as u32);
                fl_a = esi; fl_b = ebx;
                esi = esi.wrapping_sub(ebx);
                if fl_a == fl_b { pc = 0x5D9D38; continue; }
                pc = 0x5D9D23;
                continue;
            }
            0x5D9D23 => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                ebx = (ebx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                ebx = ebx.wrapping_add(ebx.wrapping_mul(1)).wrapping_sub(1);
                esi = ebx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5D9D38;
                continue;
            }
            0x5D9D38 => {
                esi = (self.m.r8(eax.wrapping_add(0x15)) as u32);
                ebx = (self.m.r8(ecx.wrapping_add(0x15)) as u32);
                fl_a = esi; fl_b = ebx;
                esi = esi.wrapping_sub(ebx);
                if fl_a == fl_b { pc = 0x5D9D59; continue; }
                pc = 0x5D9D44;
                continue;
            }
            0x5D9D44 => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                ebx = (ebx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                ebx = ebx.wrapping_add(ebx.wrapping_mul(1)).wrapping_sub(1);
                esi = ebx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5D9D59;
                continue;
            }
            0x5D9D59 => {
                esi = (self.m.r8(eax.wrapping_add(0x16)) as u32);
                ebx = (self.m.r8(ecx.wrapping_add(0x16)) as u32);
                fl_a = esi; fl_b = ebx;
                esi = esi.wrapping_sub(ebx);
                if fl_a == fl_b { pc = 0x5D9D7A; continue; }
                pc = 0x5D9D65;
                continue;
            }
            0x5D9D65 => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                ebx = (ebx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                ebx = ebx.wrapping_add(ebx.wrapping_mul(1)).wrapping_sub(1);
                esi = ebx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5D9D7A;
                continue;
            }
            0x5D9D7A => {
                esi = (self.m.r8(eax.wrapping_add(0x17)) as u32);
                ebx = (self.m.r8(ecx.wrapping_add(0x17)) as u32);
                fl_a = esi; fl_b = ebx;
                esi = esi.wrapping_sub(ebx);
                if fl_a == fl_b { pc = 0x5D9D97; continue; }
                pc = 0x5D9D86;
                continue;
            }
            0x5D9D86 => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                ebx = (ebx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                ebx = ebx.wrapping_add(ebx.wrapping_mul(1)).wrapping_sub(1);
                esi = ebx;
                pc = 0x5D9D97;
                continue;
            }
            0x5D9D95 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5D9D97;
                continue;
            }
            0x5D9D97 => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5D9D9F;
                continue;
            }
            0x5D9D9F => {
                esi = self.m.r32(eax.wrapping_add(0x18));
                fl_a = esi; fl_b = self.m.r32(ecx.wrapping_add(0x18));
                if fl_a == fl_b { pc = 0x5D9E25; continue; }
                pc = 0x5D9DA7;
                continue;
            }
            0x5D9DA7 => {
                esi = (self.m.r8(eax.wrapping_add(0x18)) as u32);
                ebx = (self.m.r8(ecx.wrapping_add(0x18)) as u32);
                fl_a = esi; fl_b = ebx;
                esi = esi.wrapping_sub(ebx);
                if fl_a == fl_b { pc = 0x5D9DC8; continue; }
                pc = 0x5D9DB3;
                continue;
            }
            0x5D9DB3 => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                ebx = (ebx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                ebx = ebx.wrapping_add(ebx.wrapping_mul(1)).wrapping_sub(1);
                esi = ebx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5D9DC8;
                continue;
            }
            0x5D9DC8 => {
                esi = (self.m.r8(eax.wrapping_add(0x19)) as u32);
                ebx = (self.m.r8(ecx.wrapping_add(0x19)) as u32);
                fl_a = esi; fl_b = ebx;
                esi = esi.wrapping_sub(ebx);
                if fl_a == fl_b { pc = 0x5D9DE9; continue; }
                pc = 0x5D9DD4;
                continue;
            }
            0x5D9DD4 => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                ebx = (ebx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                ebx = ebx.wrapping_add(ebx.wrapping_mul(1)).wrapping_sub(1);
                esi = ebx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5D9DE9;
                continue;
            }
            0x5D9DE9 => {
                esi = (self.m.r8(eax.wrapping_add(0x1A)) as u32);
                ebx = (self.m.r8(ecx.wrapping_add(0x1A)) as u32);
                fl_a = esi; fl_b = ebx;
                esi = esi.wrapping_sub(ebx);
                if fl_a == fl_b { pc = 0x5D9E0A; continue; }
                pc = 0x5D9DF5;
                continue;
            }
            0x5D9DF5 => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                ebx = (ebx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                ebx = ebx.wrapping_add(ebx.wrapping_mul(1)).wrapping_sub(1);
                esi = ebx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5D9E0A;
                continue;
            }
            0x5D9E0A => {
                esi = (self.m.r8(eax.wrapping_add(0x1B)) as u32);
                ebx = (self.m.r8(ecx.wrapping_add(0x1B)) as u32);
                fl_a = esi; fl_b = ebx;
                esi = esi.wrapping_sub(ebx);
                if fl_a == fl_b { pc = 0x5D9E27; continue; }
                pc = 0x5D9E16;
                continue;
            }
            0x5D9E16 => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                ebx = (ebx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                ebx = ebx.wrapping_add(ebx.wrapping_mul(1)).wrapping_sub(1);
                esi = ebx;
                pc = 0x5D9E27;
                continue;
            }
            0x5D9E25 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5D9E27;
                continue;
            }
            0x5D9E27 => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5D9E2F;
                continue;
            }
            0x5D9E2F => {
                esi = self.m.r32(eax.wrapping_add(0x1C));
                fl_a = esi; fl_b = self.m.r32(ecx.wrapping_add(0x1C));
                if fl_a == fl_b { pc = 0x5D9EA9; continue; }
                pc = 0x5D9E37;
                continue;
            }
            0x5D9E37 => {
                esi = (self.m.r8(eax.wrapping_add(0x1C)) as u32);
                ebx = (self.m.r8(ecx.wrapping_add(0x1C)) as u32);
                fl_a = esi; fl_b = ebx;
                esi = esi.wrapping_sub(ebx);
                if fl_a == fl_b { pc = 0x5D9E54; continue; }
                pc = 0x5D9E43;
                continue;
            }
            0x5D9E43 => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                ebx = (ebx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                ebx = ebx.wrapping_add(ebx.wrapping_mul(1)).wrapping_sub(1);
                esi = ebx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5D9E54;
                continue;
            }
            0x5D9E54 => {
                esi = (self.m.r8(eax.wrapping_add(0x1D)) as u32);
                ebx = (self.m.r8(ecx.wrapping_add(0x1D)) as u32);
                fl_a = esi; fl_b = ebx;
                esi = esi.wrapping_sub(ebx);
                if fl_a == fl_b { pc = 0x5D9E71; continue; }
                pc = 0x5D9E60;
                continue;
            }
            0x5D9E60 => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                ebx = (ebx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                ebx = ebx.wrapping_add(ebx.wrapping_mul(1)).wrapping_sub(1);
                esi = ebx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5D9E71;
                continue;
            }
            0x5D9E71 => {
                esi = (self.m.r8(eax.wrapping_add(0x1E)) as u32);
                ebx = (self.m.r8(ecx.wrapping_add(0x1E)) as u32);
                fl_a = esi; fl_b = ebx;
                esi = esi.wrapping_sub(ebx);
                if fl_a == fl_b { pc = 0x5D9E8E; continue; }
                pc = 0x5D9E7D;
                continue;
            }
            0x5D9E7D => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                ebx = (ebx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                ebx = ebx.wrapping_add(ebx.wrapping_mul(1)).wrapping_sub(1);
                esi = ebx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5D9E8E;
                continue;
            }
            0x5D9E8E => {
                esi = (self.m.r8(eax.wrapping_add(0x1F)) as u32);
                ebx = (self.m.r8(ecx.wrapping_add(0x1F)) as u32);
                fl_a = esi; fl_b = ebx;
                esi = esi.wrapping_sub(ebx);
                if fl_a == fl_b { pc = 0x5D9EAB; continue; }
                pc = 0x5D9E9A;
                continue;
            }
            0x5D9E9A => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                ebx = (ebx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                ebx = ebx.wrapping_add(ebx.wrapping_mul(1)).wrapping_sub(1);
                esi = ebx;
                pc = 0x5D9EAB;
                continue;
            }
            0x5D9EA9 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5D9EAB;
                continue;
            }
            0x5D9EAB => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5D9EAF;
                continue;
            }
            0x5D9EAF => {
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                fl_a = edi; fl_b = edx;
                edi = edi.wrapping_sub(edx);
                pc = 0x5D9EB5;
                continue;
            }
            0x5D9EB5 => {
                fl_a = edi; fl_b = edx;
                if fl_a >= fl_b { pc = 0x5D9A43; continue; }
                pc = 0x5D9EBD;
                continue;
            }
            0x5D9EBD => {
                let addo = edi;
                eax = eax.wrapping_add(edi);
                fl_a = eax; fl_b = addo;
                let addo = edi;
                ecx = ecx.wrapping_add(edi);
                fl_a = ecx; fl_b = addo;
                fl_a = edi; fl_b = 0x1F;
                if fl_a > fl_b { pc = 0x5DA2A4; continue; }
                pc = 0x5D9ECA;
                continue;
            }
            0x5D9ECA => {
                pc = self.m.r32(edi.wrapping_mul(4).wrapping_add(0x5DB005));
                continue;
            }
            0x5D9ED1 => {
                eax = esi;
                pc = 0x5DA2A6;
                continue;
            }
            0x5D9ED8 => {
                edx = self.m.r32(eax.wrapping_sub(0x1C));
                fl_a = edx; fl_b = self.m.r32(ecx.wrapping_sub(0x1C));
                if fl_a == fl_b { pc = 0x5D9F51; continue; }
                pc = 0x5D9EE0;
                continue;
            }
            0x5D9EE0 => {
                esi = (edx & 0xFF);
                edx = (self.m.r8(ecx.wrapping_sub(0x1C)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5D9EFC; continue; }
                pc = 0x5D9EEB;
                continue;
            }
            0x5D9EEB => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5D9EFC;
                continue;
            }
            0x5D9EFC => {
                esi = (self.m.r8(eax.wrapping_sub(0x1B)) as u32);
                edx = (self.m.r8(ecx.wrapping_sub(0x1B)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5D9F19; continue; }
                pc = 0x5D9F08;
                continue;
            }
            0x5D9F08 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5D9F19;
                continue;
            }
            0x5D9F19 => {
                esi = (self.m.r8(eax.wrapping_sub(0x1A)) as u32);
                edx = (self.m.r8(ecx.wrapping_sub(0x1A)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5D9F36; continue; }
                pc = 0x5D9F25;
                continue;
            }
            0x5D9F25 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5D9F36;
                continue;
            }
            0x5D9F36 => {
                esi = (self.m.r8(eax.wrapping_sub(0x19)) as u32);
                edx = (self.m.r8(ecx.wrapping_sub(0x19)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5D9F53; continue; }
                pc = 0x5D9F42;
                continue;
            }
            0x5D9F42 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                pc = 0x5D9F53;
                continue;
            }
            0x5D9F51 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5D9F53;
                continue;
            }
            0x5D9F53 => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5D9F5B;
                continue;
            }
            0x5D9F5B => {
                edx = self.m.r32(eax.wrapping_sub(0x18));
                fl_a = edx; fl_b = self.m.r32(ecx.wrapping_sub(0x18));
                if fl_a == fl_b { pc = 0x5D9FE0; continue; }
                pc = 0x5D9F63;
                continue;
            }
            0x5D9F63 => {
                esi = (edx & 0xFF);
                edx = (self.m.r8(ecx.wrapping_sub(0x18)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5D9F83; continue; }
                pc = 0x5D9F6E;
                continue;
            }
            0x5D9F6E => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5D9F83;
                continue;
            }
            0x5D9F83 => {
                esi = (self.m.r8(eax.wrapping_sub(0x17)) as u32);
                edx = (self.m.r8(ecx.wrapping_sub(0x17)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5D9FA4; continue; }
                pc = 0x5D9F8F;
                continue;
            }
            0x5D9F8F => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5D9FA4;
                continue;
            }
            0x5D9FA4 => {
                esi = (self.m.r8(eax.wrapping_sub(0x16)) as u32);
                edx = (self.m.r8(ecx.wrapping_sub(0x16)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5D9FC5; continue; }
                pc = 0x5D9FB0;
                continue;
            }
            0x5D9FB0 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5D9FC5;
                continue;
            }
            0x5D9FC5 => {
                esi = (self.m.r8(eax.wrapping_sub(0x15)) as u32);
                edx = (self.m.r8(ecx.wrapping_sub(0x15)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5D9FE2; continue; }
                pc = 0x5D9FD1;
                continue;
            }
            0x5D9FD1 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                pc = 0x5D9FE2;
                continue;
            }
            0x5D9FE0 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5D9FE2;
                continue;
            }
            0x5D9FE2 => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5D9FEA;
                continue;
            }
            0x5D9FEA => {
                edx = self.m.r32(eax.wrapping_sub(0x14));
                fl_a = edx; fl_b = self.m.r32(ecx.wrapping_sub(0x14));
                if fl_a == fl_b { pc = 0x5DA06F; continue; }
                pc = 0x5D9FF2;
                continue;
            }
            0x5D9FF2 => {
                esi = (edx & 0xFF);
                edx = (self.m.r8(ecx.wrapping_sub(0x14)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DA012; continue; }
                pc = 0x5D9FFD;
                continue;
            }
            0x5D9FFD => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DA012;
                continue;
            }
            0x5DA012 => {
                esi = (self.m.r8(eax.wrapping_sub(0x13)) as u32);
                edx = (self.m.r8(ecx.wrapping_sub(0x13)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DA033; continue; }
                pc = 0x5DA01E;
                continue;
            }
            0x5DA01E => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DA033;
                continue;
            }
            0x5DA033 => {
                esi = (self.m.r8(eax.wrapping_sub(0x12)) as u32);
                edx = (self.m.r8(ecx.wrapping_sub(0x12)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DA054; continue; }
                pc = 0x5DA03F;
                continue;
            }
            0x5DA03F => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DA054;
                continue;
            }
            0x5DA054 => {
                esi = (self.m.r8(eax.wrapping_sub(0x11)) as u32);
                edx = (self.m.r8(ecx.wrapping_sub(0x11)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DA071; continue; }
                pc = 0x5DA060;
                continue;
            }
            0x5DA060 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                pc = 0x5DA071;
                continue;
            }
            0x5DA06F => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5DA071;
                continue;
            }
            0x5DA071 => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DA079;
                continue;
            }
            0x5DA079 => {
                edx = self.m.r32(eax.wrapping_sub(0x10));
                fl_a = edx; fl_b = self.m.r32(ecx.wrapping_sub(0x10));
                if fl_a == fl_b { pc = 0x5DA0FE; continue; }
                pc = 0x5DA081;
                continue;
            }
            0x5DA081 => {
                esi = (edx & 0xFF);
                edx = (self.m.r8(ecx.wrapping_sub(0x10)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DA0A1; continue; }
                pc = 0x5DA08C;
                continue;
            }
            0x5DA08C => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DA0A1;
                continue;
            }
            0x5DA0A1 => {
                esi = (self.m.r8(eax.wrapping_sub(0xF)) as u32);
                edx = (self.m.r8(ecx.wrapping_sub(0xF)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DA0C2; continue; }
                pc = 0x5DA0AD;
                continue;
            }
            0x5DA0AD => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DA0C2;
                continue;
            }
            0x5DA0C2 => {
                esi = (self.m.r8(eax.wrapping_sub(0xE)) as u32);
                edx = (self.m.r8(ecx.wrapping_sub(0xE)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DA0E3; continue; }
                pc = 0x5DA0CE;
                continue;
            }
            0x5DA0CE => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DA0E3;
                continue;
            }
            0x5DA0E3 => {
                esi = (self.m.r8(eax.wrapping_sub(0xD)) as u32);
                edx = (self.m.r8(ecx.wrapping_sub(0xD)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DA100; continue; }
                pc = 0x5DA0EF;
                continue;
            }
            0x5DA0EF => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                pc = 0x5DA100;
                continue;
            }
            0x5DA0FE => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5DA100;
                continue;
            }
            0x5DA100 => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DA108;
                continue;
            }
            0x5DA108 => {
                edx = self.m.r32(eax.wrapping_sub(0xC));
                fl_a = edx; fl_b = self.m.r32(ecx.wrapping_sub(0xC));
                if fl_a == fl_b { pc = 0x5DA18E; continue; }
                pc = 0x5DA110;
                continue;
            }
            0x5DA110 => {
                edx = (self.m.r8(ecx.wrapping_sub(0xC)) as u32);
                esi = (self.m.r8(eax.wrapping_sub(0xC)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DA131; continue; }
                pc = 0x5DA11C;
                continue;
            }
            0x5DA11C => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DA131;
                continue;
            }
            0x5DA131 => {
                esi = (self.m.r8(eax.wrapping_sub(0xB)) as u32);
                edx = (self.m.r8(ecx.wrapping_sub(0xB)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DA152; continue; }
                pc = 0x5DA13D;
                continue;
            }
            0x5DA13D => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DA152;
                continue;
            }
            0x5DA152 => {
                esi = (self.m.r8(eax.wrapping_sub(0xA)) as u32);
                edx = (self.m.r8(ecx.wrapping_sub(0xA)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DA173; continue; }
                pc = 0x5DA15E;
                continue;
            }
            0x5DA15E => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DA173;
                continue;
            }
            0x5DA173 => {
                esi = (self.m.r8(eax.wrapping_sub(9)) as u32);
                edx = (self.m.r8(ecx.wrapping_sub(9)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DA190; continue; }
                pc = 0x5DA17F;
                continue;
            }
            0x5DA17F => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                pc = 0x5DA190;
                continue;
            }
            0x5DA18E => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5DA190;
                continue;
            }
            0x5DA190 => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DA198;
                continue;
            }
            0x5DA198 => {
                edx = self.m.r32(eax.wrapping_sub(8));
                fl_a = edx; fl_b = self.m.r32(ecx.wrapping_sub(8));
                if fl_a == fl_b { pc = 0x5DA21D; continue; }
                pc = 0x5DA1A0;
                continue;
            }
            0x5DA1A0 => {
                esi = (edx & 0xFF);
                edx = (self.m.r8(ecx.wrapping_sub(8)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DA1C0; continue; }
                pc = 0x5DA1AB;
                continue;
            }
            0x5DA1AB => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DA1C0;
                continue;
            }
            0x5DA1C0 => {
                esi = (self.m.r8(eax.wrapping_sub(7)) as u32);
                edx = (self.m.r8(ecx.wrapping_sub(7)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DA1E1; continue; }
                pc = 0x5DA1CC;
                continue;
            }
            0x5DA1CC => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DA1E1;
                continue;
            }
            0x5DA1E1 => {
                esi = (self.m.r8(eax.wrapping_sub(6)) as u32);
                edx = (self.m.r8(ecx.wrapping_sub(6)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DA202; continue; }
                pc = 0x5DA1ED;
                continue;
            }
            0x5DA1ED => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DA202;
                continue;
            }
            0x5DA202 => {
                esi = (self.m.r8(eax.wrapping_sub(5)) as u32);
                edx = (self.m.r8(ecx.wrapping_sub(5)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DA21F; continue; }
                pc = 0x5DA20E;
                continue;
            }
            0x5DA20E => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                pc = 0x5DA21F;
                continue;
            }
            0x5DA21D => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5DA21F;
                continue;
            }
            0x5DA21F => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DA227;
                continue;
            }
            0x5DA227 => {
                edx = self.m.r32(eax.wrapping_sub(4));
                fl_a = edx; fl_b = self.m.r32(ecx.wrapping_sub(4));
                if fl_a == fl_b { pc = 0x5DA29E; continue; }
                pc = 0x5DA22F;
                continue;
            }
            0x5DA22F => {
                esi = (edx & 0xFF);
                edx = (self.m.r8(ecx.wrapping_sub(4)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DA249; continue; }
                pc = 0x5DA23A;
                continue;
            }
            0x5DA23A => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                fl_a = edx & edx; fl_b = 0;
                if fl_a != 0 { pc = 0x5DA27F; continue; }
                pc = 0x5DA249;
                continue;
            }
            0x5DA249 => {
                esi = (self.m.r8(eax.wrapping_sub(3)) as u32);
                edx = (self.m.r8(ecx.wrapping_sub(3)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DA264; continue; }
                pc = 0x5DA255;
                continue;
            }
            0x5DA255 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                fl_a = edx & edx; fl_b = 0;
                if fl_a != 0 { pc = 0x5DA27F; continue; }
                pc = 0x5DA264;
                continue;
            }
            0x5DA264 => {
                esi = (self.m.r8(eax.wrapping_sub(2)) as u32);
                edx = (self.m.r8(ecx.wrapping_sub(2)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DA283; continue; }
                pc = 0x5DA270;
                continue;
            }
            0x5DA270 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                fl_a = edx & edx; fl_b = 0;
                if fl_a == 0 { pc = 0x5DA283; continue; }
                pc = 0x5DA27F;
                continue;
            }
            0x5DA27F => {
                eax = edx;
                pc = 0x5DA2A0;
                continue;
            }
            0x5DA283 => {
                eax = (self.m.r8(eax.wrapping_sub(1)) as u32);
                ecx = (self.m.r8(ecx.wrapping_sub(1)) as u32);
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                if fl_a == fl_b { pc = 0x5DA2A0; continue; }
                pc = 0x5DA28F;
                continue;
            }
            0x5DA28F => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                ecx = (ecx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                ecx = ecx.wrapping_add(ecx.wrapping_mul(1)).wrapping_sub(1);
                eax = ecx;
                pc = 0x5DA2A0;
                continue;
            }
            0x5DA29E => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5DA2A0;
                continue;
            }
            0x5DA2A0 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5DA2A6; continue; }
                pc = 0x5DA2A4;
                continue;
            }
            0x5DA2A4 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5DA2A6;
                continue;
            }
            0x5DA2A6 => {
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5DAFFF;
                continue;
            }
            0x5DA2AC => {
                edx = self.m.r32(eax.wrapping_sub(0x1D));
                fl_a = edx; fl_b = self.m.r32(ecx.wrapping_sub(0x1D));
                if fl_a == fl_b { pc = 0x5DA331; continue; }
                pc = 0x5DA2B4;
                continue;
            }
            0x5DA2B4 => {
                esi = (edx & 0xFF);
                edx = (self.m.r8(ecx.wrapping_sub(0x1D)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DA2D4; continue; }
                pc = 0x5DA2BF;
                continue;
            }
            0x5DA2BF => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DA2D4;
                continue;
            }
            0x5DA2D4 => {
                esi = (self.m.r8(eax.wrapping_sub(0x1C)) as u32);
                edx = (self.m.r8(ecx.wrapping_sub(0x1C)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DA2F5; continue; }
                pc = 0x5DA2E0;
                continue;
            }
            0x5DA2E0 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DA2F5;
                continue;
            }
            0x5DA2F5 => {
                esi = (self.m.r8(eax.wrapping_sub(0x1B)) as u32);
                edx = (self.m.r8(ecx.wrapping_sub(0x1B)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DA316; continue; }
                pc = 0x5DA301;
                continue;
            }
            0x5DA301 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DA316;
                continue;
            }
            0x5DA316 => {
                esi = (self.m.r8(eax.wrapping_sub(0x1A)) as u32);
                edx = (self.m.r8(ecx.wrapping_sub(0x1A)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DA333; continue; }
                pc = 0x5DA322;
                continue;
            }
            0x5DA322 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                pc = 0x5DA333;
                continue;
            }
            0x5DA331 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5DA333;
                continue;
            }
            0x5DA333 => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DA33B;
                continue;
            }
            0x5DA33B => {
                edx = self.m.r32(eax.wrapping_sub(0x19));
                fl_a = edx; fl_b = self.m.r32(ecx.wrapping_sub(0x19));
                if fl_a == fl_b { pc = 0x5DA3C0; continue; }
                pc = 0x5DA343;
                continue;
            }
            0x5DA343 => {
                esi = (edx & 0xFF);
                edx = (self.m.r8(ecx.wrapping_sub(0x19)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DA363; continue; }
                pc = 0x5DA34E;
                continue;
            }
            0x5DA34E => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DA363;
                continue;
            }
            0x5DA363 => {
                esi = (self.m.r8(eax.wrapping_sub(0x18)) as u32);
                edx = (self.m.r8(ecx.wrapping_sub(0x18)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DA384; continue; }
                pc = 0x5DA36F;
                continue;
            }
            0x5DA36F => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DA384;
                continue;
            }
            0x5DA384 => {
                esi = (self.m.r8(eax.wrapping_sub(0x17)) as u32);
                edx = (self.m.r8(ecx.wrapping_sub(0x17)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DA3A5; continue; }
                pc = 0x5DA390;
                continue;
            }
            0x5DA390 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DA3A5;
                continue;
            }
            0x5DA3A5 => {
                esi = (self.m.r8(eax.wrapping_sub(0x16)) as u32);
                edx = (self.m.r8(ecx.wrapping_sub(0x16)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DA3C2; continue; }
                pc = 0x5DA3B1;
                continue;
            }
            0x5DA3B1 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                pc = 0x5DA3C2;
                continue;
            }
            0x5DA3C0 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5DA3C2;
                continue;
            }
            0x5DA3C2 => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DA3CA;
                continue;
            }
            0x5DA3CA => {
                edx = self.m.r32(eax.wrapping_sub(0x15));
                fl_a = edx; fl_b = self.m.r32(ecx.wrapping_sub(0x15));
                if fl_a == fl_b { pc = 0x5DA44F; continue; }
                pc = 0x5DA3D2;
                continue;
            }
            0x5DA3D2 => {
                esi = (edx & 0xFF);
                edx = (self.m.r8(ecx.wrapping_sub(0x15)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DA3F2; continue; }
                pc = 0x5DA3DD;
                continue;
            }
            0x5DA3DD => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DA3F2;
                continue;
            }
            0x5DA3F2 => {
                esi = (self.m.r8(eax.wrapping_sub(0x14)) as u32);
                edx = (self.m.r8(ecx.wrapping_sub(0x14)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DA413; continue; }
                pc = 0x5DA3FE;
                continue;
            }
            0x5DA3FE => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DA413;
                continue;
            }
            0x5DA413 => {
                esi = (self.m.r8(eax.wrapping_sub(0x13)) as u32);
                edx = (self.m.r8(ecx.wrapping_sub(0x13)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DA434; continue; }
                pc = 0x5DA41F;
                continue;
            }
            0x5DA41F => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DA434;
                continue;
            }
            0x5DA434 => {
                esi = (self.m.r8(eax.wrapping_sub(0x12)) as u32);
                edx = (self.m.r8(ecx.wrapping_sub(0x12)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DA451; continue; }
                pc = 0x5DA440;
                continue;
            }
            0x5DA440 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                pc = 0x5DA451;
                continue;
            }
            0x5DA44F => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5DA451;
                continue;
            }
            0x5DA451 => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DA459;
                continue;
            }
            0x5DA459 => {
                edx = self.m.r32(eax.wrapping_sub(0x11));
                fl_a = edx; fl_b = self.m.r32(ecx.wrapping_sub(0x11));
                if fl_a == fl_b { pc = 0x5DA4DE; continue; }
                pc = 0x5DA461;
                continue;
            }
            0x5DA461 => {
                esi = (edx & 0xFF);
                edx = (self.m.r8(ecx.wrapping_sub(0x11)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DA481; continue; }
                pc = 0x5DA46C;
                continue;
            }
            0x5DA46C => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DA481;
                continue;
            }
            0x5DA481 => {
                esi = (self.m.r8(eax.wrapping_sub(0x10)) as u32);
                edx = (self.m.r8(ecx.wrapping_sub(0x10)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DA4A2; continue; }
                pc = 0x5DA48D;
                continue;
            }
            0x5DA48D => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DA4A2;
                continue;
            }
            0x5DA4A2 => {
                esi = (self.m.r8(eax.wrapping_sub(0xF)) as u32);
                edx = (self.m.r8(ecx.wrapping_sub(0xF)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DA4C3; continue; }
                pc = 0x5DA4AE;
                continue;
            }
            0x5DA4AE => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DA4C3;
                continue;
            }
            0x5DA4C3 => {
                esi = (self.m.r8(eax.wrapping_sub(0xE)) as u32);
                edx = (self.m.r8(ecx.wrapping_sub(0xE)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DA4E0; continue; }
                pc = 0x5DA4CF;
                continue;
            }
            0x5DA4CF => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                pc = 0x5DA4E0;
                continue;
            }
            0x5DA4DE => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5DA4E0;
                continue;
            }
            0x5DA4E0 => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DA4E8;
                continue;
            }
            0x5DA4E8 => {
                edx = self.m.r32(eax.wrapping_sub(0xD));
                fl_a = edx; fl_b = self.m.r32(ecx.wrapping_sub(0xD));
                if fl_a == fl_b { pc = 0x5DA56D; continue; }
                pc = 0x5DA4F0;
                continue;
            }
            0x5DA4F0 => {
                esi = (edx & 0xFF);
                edx = (self.m.r8(ecx.wrapping_sub(0xD)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DA510; continue; }
                pc = 0x5DA4FB;
                continue;
            }
            0x5DA4FB => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DA510;
                continue;
            }
            0x5DA510 => {
                esi = (self.m.r8(eax.wrapping_sub(0xC)) as u32);
                edx = (self.m.r8(ecx.wrapping_sub(0xC)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DA531; continue; }
                pc = 0x5DA51C;
                continue;
            }
            0x5DA51C => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DA531;
                continue;
            }
            0x5DA531 => {
                esi = (self.m.r8(eax.wrapping_sub(0xB)) as u32);
                edx = (self.m.r8(ecx.wrapping_sub(0xB)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DA552; continue; }
                pc = 0x5DA53D;
                continue;
            }
            0x5DA53D => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DA552;
                continue;
            }
            0x5DA552 => {
                esi = (self.m.r8(eax.wrapping_sub(0xA)) as u32);
                edx = (self.m.r8(ecx.wrapping_sub(0xA)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DA56F; continue; }
                pc = 0x5DA55E;
                continue;
            }
            0x5DA55E => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                pc = 0x5DA56F;
                continue;
            }
            0x5DA56D => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5DA56F;
                continue;
            }
            0x5DA56F => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DA577;
                continue;
            }
            0x5DA577 => {
                edx = self.m.r32(eax.wrapping_sub(9));
                fl_a = edx; fl_b = self.m.r32(ecx.wrapping_sub(9));
                if fl_a == fl_b { pc = 0x5DA5FD; continue; }
                pc = 0x5DA57F;
                continue;
            }
            0x5DA57F => {
                edx = (self.m.r8(ecx.wrapping_sub(9)) as u32);
                esi = (self.m.r8(eax.wrapping_sub(9)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DA5A0; continue; }
                pc = 0x5DA58B;
                continue;
            }
            0x5DA58B => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DA5A0;
                continue;
            }
            0x5DA5A0 => {
                esi = (self.m.r8(eax.wrapping_sub(8)) as u32);
                edx = (self.m.r8(ecx.wrapping_sub(8)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DA5C1; continue; }
                pc = 0x5DA5AC;
                continue;
            }
            0x5DA5AC => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DA5C1;
                continue;
            }
            0x5DA5C1 => {
                esi = (self.m.r8(eax.wrapping_sub(7)) as u32);
                edx = (self.m.r8(ecx.wrapping_sub(7)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DA5E2; continue; }
                pc = 0x5DA5CD;
                continue;
            }
            0x5DA5CD => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DA5E2;
                continue;
            }
            0x5DA5E2 => {
                esi = (self.m.r8(eax.wrapping_sub(6)) as u32);
                edx = (self.m.r8(ecx.wrapping_sub(6)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DA5FF; continue; }
                pc = 0x5DA5EE;
                continue;
            }
            0x5DA5EE => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                pc = 0x5DA5FF;
                continue;
            }
            0x5DA5FD => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5DA5FF;
                continue;
            }
            0x5DA5FF => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DA607;
                continue;
            }
            0x5DA607 => {
                edx = self.m.r32(eax.wrapping_sub(5));
                fl_a = edx; fl_b = self.m.r32(ecx.wrapping_sub(5));
                if fl_a == fl_b { pc = 0x5DA68C; continue; }
                pc = 0x5DA60F;
                continue;
            }
            0x5DA60F => {
                esi = (edx & 0xFF);
                edx = (self.m.r8(ecx.wrapping_sub(5)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DA62F; continue; }
                pc = 0x5DA61A;
                continue;
            }
            0x5DA61A => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DA62F;
                continue;
            }
            0x5DA62F => {
                esi = (self.m.r8(eax.wrapping_sub(4)) as u32);
                edx = (self.m.r8(ecx.wrapping_sub(4)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DA650; continue; }
                pc = 0x5DA63B;
                continue;
            }
            0x5DA63B => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DA650;
                continue;
            }
            0x5DA650 => {
                esi = (self.m.r8(eax.wrapping_sub(3)) as u32);
                edx = (self.m.r8(ecx.wrapping_sub(3)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DA671; continue; }
                pc = 0x5DA65C;
                continue;
            }
            0x5DA65C => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DA671;
                continue;
            }
            0x5DA671 => {
                esi = (self.m.r8(eax.wrapping_sub(2)) as u32);
                edx = (self.m.r8(ecx.wrapping_sub(2)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DA68E; continue; }
                pc = 0x5DA67D;
                continue;
            }
            0x5DA67D => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                pc = 0x5DA68E;
                continue;
            }
            0x5DA68C => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5DA68E;
                continue;
            }
            0x5DA68E => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DA696;
                continue;
            }
            0x5DA696 => {
                ecx = (self.m.r8(ecx.wrapping_sub(1)) as u32);
                eax = (self.m.r8(eax.wrapping_sub(1)) as u32);
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                if fl_a == fl_b { pc = 0x5DA2A6; continue; }
                pc = 0x5DA6A6;
                continue;
            }
            0x5DA6A6 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                ecx = (ecx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                ecx = ecx.wrapping_add(ecx.wrapping_mul(1)).wrapping_sub(1);
                eax = ecx;
                pc = 0x5DA2A6;
                continue;
            }
            0x5DA6B8 => {
                edx = self.m.r32(eax.wrapping_sub(0x1E));
                fl_a = edx; fl_b = self.m.r32(ecx.wrapping_sub(0x1E));
                if fl_a == fl_b { pc = 0x5DA73D; continue; }
                pc = 0x5DA6C0;
                continue;
            }
            0x5DA6C0 => {
                esi = (edx & 0xFF);
                edx = (self.m.r8(ecx.wrapping_sub(0x1E)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DA6E0; continue; }
                pc = 0x5DA6CB;
                continue;
            }
            0x5DA6CB => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DA6E0;
                continue;
            }
            0x5DA6E0 => {
                esi = (self.m.r8(eax.wrapping_sub(0x1D)) as u32);
                edx = (self.m.r8(ecx.wrapping_sub(0x1D)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DA701; continue; }
                pc = 0x5DA6EC;
                continue;
            }
            0x5DA6EC => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DA701;
                continue;
            }
            0x5DA701 => {
                esi = (self.m.r8(eax.wrapping_sub(0x1C)) as u32);
                edx = (self.m.r8(ecx.wrapping_sub(0x1C)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DA722; continue; }
                pc = 0x5DA70D;
                continue;
            }
            0x5DA70D => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DA722;
                continue;
            }
            0x5DA722 => {
                esi = (self.m.r8(eax.wrapping_sub(0x1B)) as u32);
                edx = (self.m.r8(ecx.wrapping_sub(0x1B)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DA73F; continue; }
                pc = 0x5DA72E;
                continue;
            }
            0x5DA72E => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                pc = 0x5DA73F;
                continue;
            }
            0x5DA73D => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5DA73F;
                continue;
            }
            0x5DA73F => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DA747;
                continue;
            }
            0x5DA747 => {
                edx = self.m.r32(eax.wrapping_sub(0x1A));
                fl_a = edx; fl_b = self.m.r32(ecx.wrapping_sub(0x1A));
                if fl_a == fl_b { pc = 0x5DA7CC; continue; }
                pc = 0x5DA74F;
                continue;
            }
            0x5DA74F => {
                esi = (edx & 0xFF);
                edx = (self.m.r8(ecx.wrapping_sub(0x1A)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DA76F; continue; }
                pc = 0x5DA75A;
                continue;
            }
            0x5DA75A => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DA76F;
                continue;
            }
            0x5DA76F => {
                esi = (self.m.r8(eax.wrapping_sub(0x19)) as u32);
                edx = (self.m.r8(ecx.wrapping_sub(0x19)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DA790; continue; }
                pc = 0x5DA77B;
                continue;
            }
            0x5DA77B => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DA790;
                continue;
            }
            0x5DA790 => {
                esi = (self.m.r8(eax.wrapping_sub(0x18)) as u32);
                edx = (self.m.r8(ecx.wrapping_sub(0x18)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DA7B1; continue; }
                pc = 0x5DA79C;
                continue;
            }
            0x5DA79C => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DA7B1;
                continue;
            }
            0x5DA7B1 => {
                esi = (self.m.r8(eax.wrapping_sub(0x17)) as u32);
                edx = (self.m.r8(ecx.wrapping_sub(0x17)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DA7CE; continue; }
                pc = 0x5DA7BD;
                continue;
            }
            0x5DA7BD => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                pc = 0x5DA7CE;
                continue;
            }
            0x5DA7CC => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5DA7CE;
                continue;
            }
            0x5DA7CE => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DA7D6;
                continue;
            }
            0x5DA7D6 => {
                edx = self.m.r32(eax.wrapping_sub(0x16));
                fl_a = edx; fl_b = self.m.r32(ecx.wrapping_sub(0x16));
                if fl_a == fl_b { pc = 0x5DA85B; continue; }
                pc = 0x5DA7DE;
                continue;
            }
            0x5DA7DE => {
                esi = (edx & 0xFF);
                edx = (self.m.r8(ecx.wrapping_sub(0x16)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DA7FE; continue; }
                pc = 0x5DA7E9;
                continue;
            }
            0x5DA7E9 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DA7FE;
                continue;
            }
            0x5DA7FE => {
                esi = (self.m.r8(eax.wrapping_sub(0x15)) as u32);
                edx = (self.m.r8(ecx.wrapping_sub(0x15)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DA81F; continue; }
                pc = 0x5DA80A;
                continue;
            }
            0x5DA80A => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DA81F;
                continue;
            }
            0x5DA81F => {
                esi = (self.m.r8(eax.wrapping_sub(0x14)) as u32);
                edx = (self.m.r8(ecx.wrapping_sub(0x14)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DA840; continue; }
                pc = 0x5DA82B;
                continue;
            }
            0x5DA82B => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DA840;
                continue;
            }
            0x5DA840 => {
                esi = (self.m.r8(eax.wrapping_sub(0x13)) as u32);
                edx = (self.m.r8(ecx.wrapping_sub(0x13)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DA85D; continue; }
                pc = 0x5DA84C;
                continue;
            }
            0x5DA84C => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                pc = 0x5DA85D;
                continue;
            }
            0x5DA85B => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5DA85D;
                continue;
            }
            0x5DA85D => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DA865;
                continue;
            }
            0x5DA865 => {
                edx = self.m.r32(eax.wrapping_sub(0x12));
                fl_a = edx; fl_b = self.m.r32(ecx.wrapping_sub(0x12));
                if fl_a == fl_b { pc = 0x5DA8EA; continue; }
                pc = 0x5DA86D;
                continue;
            }
            0x5DA86D => {
                esi = (edx & 0xFF);
                edx = (self.m.r8(ecx.wrapping_sub(0x12)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DA88D; continue; }
                pc = 0x5DA878;
                continue;
            }
            0x5DA878 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DA88D;
                continue;
            }
            0x5DA88D => {
                esi = (self.m.r8(eax.wrapping_sub(0x11)) as u32);
                edx = (self.m.r8(ecx.wrapping_sub(0x11)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DA8AE; continue; }
                pc = 0x5DA899;
                continue;
            }
            0x5DA899 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DA8AE;
                continue;
            }
            0x5DA8AE => {
                esi = (self.m.r8(eax.wrapping_sub(0x10)) as u32);
                edx = (self.m.r8(ecx.wrapping_sub(0x10)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DA8CF; continue; }
                pc = 0x5DA8BA;
                continue;
            }
            0x5DA8BA => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DA8CF;
                continue;
            }
            0x5DA8CF => {
                esi = (self.m.r8(eax.wrapping_sub(0xF)) as u32);
                edx = (self.m.r8(ecx.wrapping_sub(0xF)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DA8EC; continue; }
                pc = 0x5DA8DB;
                continue;
            }
            0x5DA8DB => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                pc = 0x5DA8EC;
                continue;
            }
            0x5DA8EA => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5DA8EC;
                continue;
            }
            0x5DA8EC => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DA8F4;
                continue;
            }
            0x5DA8F4 => {
                edx = self.m.r32(eax.wrapping_sub(0xE));
                fl_a = edx; fl_b = self.m.r32(ecx.wrapping_sub(0xE));
                if fl_a == fl_b { pc = 0x5DA979; continue; }
                pc = 0x5DA8FC;
                continue;
            }
            0x5DA8FC => {
                esi = (edx & 0xFF);
                edx = (self.m.r8(ecx.wrapping_sub(0xE)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DA91C; continue; }
                pc = 0x5DA907;
                continue;
            }
            0x5DA907 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DA91C;
                continue;
            }
            0x5DA91C => {
                esi = (self.m.r8(eax.wrapping_sub(0xD)) as u32);
                edx = (self.m.r8(ecx.wrapping_sub(0xD)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DA93D; continue; }
                pc = 0x5DA928;
                continue;
            }
            0x5DA928 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DA93D;
                continue;
            }
            0x5DA93D => {
                esi = (self.m.r8(eax.wrapping_sub(0xC)) as u32);
                edx = (self.m.r8(ecx.wrapping_sub(0xC)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DA95E; continue; }
                pc = 0x5DA949;
                continue;
            }
            0x5DA949 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DA95E;
                continue;
            }
            0x5DA95E => {
                esi = (self.m.r8(eax.wrapping_sub(0xB)) as u32);
                edx = (self.m.r8(ecx.wrapping_sub(0xB)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DA97B; continue; }
                pc = 0x5DA96A;
                continue;
            }
            0x5DA96A => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                pc = 0x5DA97B;
                continue;
            }
            0x5DA979 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5DA97B;
                continue;
            }
            0x5DA97B => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DA983;
                continue;
            }
            0x5DA983 => {
                edx = self.m.r32(eax.wrapping_sub(0xA));
                fl_a = edx; fl_b = self.m.r32(ecx.wrapping_sub(0xA));
                if fl_a == fl_b { pc = 0x5DAA09; continue; }
                pc = 0x5DA98B;
                continue;
            }
            0x5DA98B => {
                edx = (self.m.r8(ecx.wrapping_sub(0xA)) as u32);
                esi = (self.m.r8(eax.wrapping_sub(0xA)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DA9AC; continue; }
                pc = 0x5DA997;
                continue;
            }
            0x5DA997 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DA9AC;
                continue;
            }
            0x5DA9AC => {
                edx = (self.m.r8(ecx.wrapping_sub(9)) as u32);
                esi = (self.m.r8(eax.wrapping_sub(9)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DA9CD; continue; }
                pc = 0x5DA9B8;
                continue;
            }
            0x5DA9B8 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DA9CD;
                continue;
            }
            0x5DA9CD => {
                edx = (self.m.r8(ecx.wrapping_sub(8)) as u32);
                esi = (self.m.r8(eax.wrapping_sub(8)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DA9EE; continue; }
                pc = 0x5DA9D9;
                continue;
            }
            0x5DA9D9 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DA9EE;
                continue;
            }
            0x5DA9EE => {
                edx = (self.m.r8(ecx.wrapping_sub(7)) as u32);
                esi = (self.m.r8(eax.wrapping_sub(7)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DAA0B; continue; }
                pc = 0x5DA9FA;
                continue;
            }
            0x5DA9FA => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                pc = 0x5DAA0B;
                continue;
            }
            0x5DAA09 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5DAA0B;
                continue;
            }
            0x5DAA0B => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DAA13;
                continue;
            }
            0x5DAA13 => {
                edx = self.m.r32(eax.wrapping_sub(6));
                fl_a = edx; fl_b = self.m.r32(ecx.wrapping_sub(6));
                if fl_a == fl_b { pc = 0x5DAA98; continue; }
                pc = 0x5DAA1B;
                continue;
            }
            0x5DAA1B => {
                esi = (edx & 0xFF);
                edx = (self.m.r8(ecx.wrapping_sub(6)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DAA3B; continue; }
                pc = 0x5DAA26;
                continue;
            }
            0x5DAA26 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DAA3B;
                continue;
            }
            0x5DAA3B => {
                esi = (self.m.r8(eax.wrapping_sub(5)) as u32);
                edx = (self.m.r8(ecx.wrapping_sub(5)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DAA5C; continue; }
                pc = 0x5DAA47;
                continue;
            }
            0x5DAA47 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DAA5C;
                continue;
            }
            0x5DAA5C => {
                esi = (self.m.r8(eax.wrapping_sub(4)) as u32);
                edx = (self.m.r8(ecx.wrapping_sub(4)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DAA7D; continue; }
                pc = 0x5DAA68;
                continue;
            }
            0x5DAA68 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DAA7D;
                continue;
            }
            0x5DAA7D => {
                esi = (self.m.r8(eax.wrapping_sub(3)) as u32);
                edx = (self.m.r8(ecx.wrapping_sub(3)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DAA9A; continue; }
                pc = 0x5DAA89;
                continue;
            }
            0x5DAA89 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                pc = 0x5DAA9A;
                continue;
            }
            0x5DAA98 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5DAA9A;
                continue;
            }
            0x5DAA9A => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DAAA2;
                continue;
            }
            0x5DAAA2 => {
                edx = (edx & !0xFFFF) | (((self.m.r16(eax.wrapping_sub(2)) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = (((self.m.r16(ecx.wrapping_sub(2)) as u32)) & 0xFFFF);
                if fl_a == fl_b { pc = 0x5DA2A4; continue; }
                pc = 0x5DAAB0;
                continue;
            }
            0x5DAAB0 => {
                edx = (self.m.r8(ecx.wrapping_sub(2)) as u32);
                esi = (self.m.r8(eax.wrapping_sub(2)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DA696; continue; }
                pc = 0x5DAAC0;
                continue;
            }
            0x5DAAC0 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                fl_a = edx & edx; fl_b = 0;
                if fl_a != 0 { pc = 0x5DAEE6; continue; }
                pc = 0x5DAAD3;
                continue;
            }
            0x5DAAD3 => {
                pc = 0x5DA696;
                continue;
            }
            0x5DAAD8 => {
                edx = self.m.r32(eax.wrapping_sub(0x1F));
                fl_a = edx; fl_b = self.m.r32(ecx.wrapping_sub(0x1F));
                if fl_a == fl_b { pc = 0x5DAB5E; continue; }
                pc = 0x5DAAE0;
                continue;
            }
            0x5DAAE0 => {
                edx = (self.m.r8(ecx.wrapping_sub(0x1F)) as u32);
                esi = (self.m.r8(eax.wrapping_sub(0x1F)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DAB01; continue; }
                pc = 0x5DAAEC;
                continue;
            }
            0x5DAAEC => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DAB01;
                continue;
            }
            0x5DAB01 => {
                esi = (self.m.r8(eax.wrapping_sub(0x1E)) as u32);
                edx = (self.m.r8(ecx.wrapping_sub(0x1E)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DAB22; continue; }
                pc = 0x5DAB0D;
                continue;
            }
            0x5DAB0D => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DAB22;
                continue;
            }
            0x5DAB22 => {
                esi = (self.m.r8(eax.wrapping_sub(0x1D)) as u32);
                edx = (self.m.r8(ecx.wrapping_sub(0x1D)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DAB43; continue; }
                pc = 0x5DAB2E;
                continue;
            }
            0x5DAB2E => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DAB43;
                continue;
            }
            0x5DAB43 => {
                esi = (self.m.r8(eax.wrapping_sub(0x1C)) as u32);
                edx = (self.m.r8(ecx.wrapping_sub(0x1C)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DAB60; continue; }
                pc = 0x5DAB4F;
                continue;
            }
            0x5DAB4F => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                pc = 0x5DAB60;
                continue;
            }
            0x5DAB5E => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5DAB60;
                continue;
            }
            0x5DAB60 => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DAB68;
                continue;
            }
            0x5DAB68 => {
                edx = self.m.r32(eax.wrapping_sub(0x1B));
                fl_a = edx; fl_b = self.m.r32(ecx.wrapping_sub(0x1B));
                if fl_a == fl_b { pc = 0x5DABED; continue; }
                pc = 0x5DAB70;
                continue;
            }
            0x5DAB70 => {
                esi = (edx & 0xFF);
                edx = (self.m.r8(ecx.wrapping_sub(0x1B)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DAB90; continue; }
                pc = 0x5DAB7B;
                continue;
            }
            0x5DAB7B => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DAB90;
                continue;
            }
            0x5DAB90 => {
                esi = (self.m.r8(eax.wrapping_sub(0x1A)) as u32);
                edx = (self.m.r8(ecx.wrapping_sub(0x1A)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DABB1; continue; }
                pc = 0x5DAB9C;
                continue;
            }
            0x5DAB9C => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DABB1;
                continue;
            }
            0x5DABB1 => {
                esi = (self.m.r8(eax.wrapping_sub(0x19)) as u32);
                edx = (self.m.r8(ecx.wrapping_sub(0x19)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DABD2; continue; }
                pc = 0x5DABBD;
                continue;
            }
            0x5DABBD => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DABD2;
                continue;
            }
            0x5DABD2 => {
                esi = (self.m.r8(eax.wrapping_sub(0x18)) as u32);
                edx = (self.m.r8(ecx.wrapping_sub(0x18)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DABEF; continue; }
                pc = 0x5DABDE;
                continue;
            }
            0x5DABDE => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                pc = 0x5DABEF;
                continue;
            }
            0x5DABED => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5DABEF;
                continue;
            }
            0x5DABEF => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DABF7;
                continue;
            }
            0x5DABF7 => {
                edx = self.m.r32(eax.wrapping_sub(0x17));
                fl_a = edx; fl_b = self.m.r32(ecx.wrapping_sub(0x17));
                if fl_a == fl_b { pc = 0x5DAC7C; continue; }
                pc = 0x5DABFF;
                continue;
            }
            0x5DABFF => {
                esi = (edx & 0xFF);
                edx = (self.m.r8(ecx.wrapping_sub(0x17)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DAC1F; continue; }
                pc = 0x5DAC0A;
                continue;
            }
            0x5DAC0A => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DAC1F;
                continue;
            }
            0x5DAC1F => {
                esi = (self.m.r8(eax.wrapping_sub(0x16)) as u32);
                edx = (self.m.r8(ecx.wrapping_sub(0x16)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DAC40; continue; }
                pc = 0x5DAC2B;
                continue;
            }
            0x5DAC2B => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DAC40;
                continue;
            }
            0x5DAC40 => {
                esi = (self.m.r8(eax.wrapping_sub(0x15)) as u32);
                edx = (self.m.r8(ecx.wrapping_sub(0x15)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DAC61; continue; }
                pc = 0x5DAC4C;
                continue;
            }
            0x5DAC4C => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DAC61;
                continue;
            }
            0x5DAC61 => {
                esi = (self.m.r8(eax.wrapping_sub(0x14)) as u32);
                edx = (self.m.r8(ecx.wrapping_sub(0x14)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DAC7E; continue; }
                pc = 0x5DAC6D;
                continue;
            }
            0x5DAC6D => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                pc = 0x5DAC7E;
                continue;
            }
            0x5DAC7C => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5DAC7E;
                continue;
            }
            0x5DAC7E => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DAC86;
                continue;
            }
            0x5DAC86 => {
                edx = self.m.r32(eax.wrapping_sub(0x13));
                fl_a = edx; fl_b = self.m.r32(ecx.wrapping_sub(0x13));
                if fl_a == fl_b { pc = 0x5DAD0B; continue; }
                pc = 0x5DAC8E;
                continue;
            }
            0x5DAC8E => {
                esi = (edx & 0xFF);
                edx = (self.m.r8(ecx.wrapping_sub(0x13)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DACAE; continue; }
                pc = 0x5DAC99;
                continue;
            }
            0x5DAC99 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DACAE;
                continue;
            }
            0x5DACAE => {
                esi = (self.m.r8(eax.wrapping_sub(0x12)) as u32);
                edx = (self.m.r8(ecx.wrapping_sub(0x12)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DACCF; continue; }
                pc = 0x5DACBA;
                continue;
            }
            0x5DACBA => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DACCF;
                continue;
            }
            0x5DACCF => {
                esi = (self.m.r8(eax.wrapping_sub(0x11)) as u32);
                edx = (self.m.r8(ecx.wrapping_sub(0x11)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DACF0; continue; }
                pc = 0x5DACDB;
                continue;
            }
            0x5DACDB => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DACF0;
                continue;
            }
            0x5DACF0 => {
                esi = (self.m.r8(eax.wrapping_sub(0x10)) as u32);
                edx = (self.m.r8(ecx.wrapping_sub(0x10)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DAD0D; continue; }
                pc = 0x5DACFC;
                continue;
            }
            0x5DACFC => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                pc = 0x5DAD0D;
                continue;
            }
            0x5DAD0B => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5DAD0D;
                continue;
            }
            0x5DAD0D => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DAD15;
                continue;
            }
            0x5DAD15 => {
                edx = self.m.r32(eax.wrapping_sub(0xF));
                fl_a = edx; fl_b = self.m.r32(ecx.wrapping_sub(0xF));
                if fl_a == fl_b { pc = 0x5DAD9B; continue; }
                pc = 0x5DAD1D;
                continue;
            }
            0x5DAD1D => {
                edx = (self.m.r8(ecx.wrapping_sub(0xF)) as u32);
                esi = (self.m.r8(eax.wrapping_sub(0xF)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DAD3E; continue; }
                pc = 0x5DAD29;
                continue;
            }
            0x5DAD29 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DAD3E;
                continue;
            }
            0x5DAD3E => {
                esi = (self.m.r8(eax.wrapping_sub(0xE)) as u32);
                edx = (self.m.r8(ecx.wrapping_sub(0xE)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DAD5F; continue; }
                pc = 0x5DAD4A;
                continue;
            }
            0x5DAD4A => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DAD5F;
                continue;
            }
            0x5DAD5F => {
                esi = (self.m.r8(eax.wrapping_sub(0xD)) as u32);
                edx = (self.m.r8(ecx.wrapping_sub(0xD)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DAD80; continue; }
                pc = 0x5DAD6B;
                continue;
            }
            0x5DAD6B => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DAD80;
                continue;
            }
            0x5DAD80 => {
                esi = (self.m.r8(eax.wrapping_sub(0xC)) as u32);
                edx = (self.m.r8(ecx.wrapping_sub(0xC)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DAD9D; continue; }
                pc = 0x5DAD8C;
                continue;
            }
            0x5DAD8C => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                pc = 0x5DAD9D;
                continue;
            }
            0x5DAD9B => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5DAD9D;
                continue;
            }
            0x5DAD9D => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DADA5;
                continue;
            }
            0x5DADA5 => {
                edx = self.m.r32(eax.wrapping_sub(0xB));
                fl_a = edx; fl_b = self.m.r32(ecx.wrapping_sub(0xB));
                if fl_a == fl_b { pc = 0x5DAE2A; continue; }
                pc = 0x5DADAD;
                continue;
            }
            0x5DADAD => {
                esi = (edx & 0xFF);
                edx = (self.m.r8(ecx.wrapping_sub(0xB)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DADCD; continue; }
                pc = 0x5DADB8;
                continue;
            }
            0x5DADB8 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DADCD;
                continue;
            }
            0x5DADCD => {
                esi = (self.m.r8(eax.wrapping_sub(0xA)) as u32);
                edx = (self.m.r8(ecx.wrapping_sub(0xA)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DADEE; continue; }
                pc = 0x5DADD9;
                continue;
            }
            0x5DADD9 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DADEE;
                continue;
            }
            0x5DADEE => {
                esi = (self.m.r8(eax.wrapping_sub(9)) as u32);
                edx = (self.m.r8(ecx.wrapping_sub(9)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DAE0F; continue; }
                pc = 0x5DADFA;
                continue;
            }
            0x5DADFA => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DAE0F;
                continue;
            }
            0x5DAE0F => {
                esi = (self.m.r8(eax.wrapping_sub(8)) as u32);
                edx = (self.m.r8(ecx.wrapping_sub(8)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DAE2C; continue; }
                pc = 0x5DAE1B;
                continue;
            }
            0x5DAE1B => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                pc = 0x5DAE2C;
                continue;
            }
            0x5DAE2A => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5DAE2C;
                continue;
            }
            0x5DAE2C => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DAE34;
                continue;
            }
            0x5DAE34 => {
                edx = self.m.r32(eax.wrapping_sub(7));
                fl_a = edx; fl_b = self.m.r32(ecx.wrapping_sub(7));
                if fl_a == fl_b { pc = 0x5DAEB9; continue; }
                pc = 0x5DAE3C;
                continue;
            }
            0x5DAE3C => {
                esi = (edx & 0xFF);
                edx = (self.m.r8(ecx.wrapping_sub(7)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DAE5C; continue; }
                pc = 0x5DAE47;
                continue;
            }
            0x5DAE47 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DAE5C;
                continue;
            }
            0x5DAE5C => {
                esi = (self.m.r8(eax.wrapping_sub(6)) as u32);
                edx = (self.m.r8(ecx.wrapping_sub(6)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DAE7D; continue; }
                pc = 0x5DAE68;
                continue;
            }
            0x5DAE68 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DAE7D;
                continue;
            }
            0x5DAE7D => {
                esi = (self.m.r8(eax.wrapping_sub(5)) as u32);
                edx = (self.m.r8(ecx.wrapping_sub(5)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DAE9E; continue; }
                pc = 0x5DAE89;
                continue;
            }
            0x5DAE89 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DAE9E;
                continue;
            }
            0x5DAE9E => {
                esi = (self.m.r8(eax.wrapping_sub(4)) as u32);
                edx = (self.m.r8(ecx.wrapping_sub(4)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DAEBB; continue; }
                pc = 0x5DAEAA;
                continue;
            }
            0x5DAEAA => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                esi = edx;
                pc = 0x5DAEBB;
                continue;
            }
            0x5DAEB9 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5DAEBB;
                continue;
            }
            0x5DAEBB => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5D9ED1; continue; }
                pc = 0x5DAEC3;
                continue;
            }
            0x5DAEC3 => {
                esi = (self.m.r8(eax.wrapping_sub(3)) as u32);
                edx = (self.m.r8(ecx.wrapping_sub(3)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DAAB0; continue; }
                pc = 0x5DAED3;
                continue;
            }
            0x5DAED3 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                fl_a = edx & edx; fl_b = 0;
                if fl_a == 0 { pc = 0x5DAAB0; continue; }
                pc = 0x5DAEE6;
                continue;
            }
            0x5DAEE6 => {
                eax = edx;
                pc = 0x5DA2A6;
                continue;
            }
            0x5DAEED => {
                ecx = self.m.r32(ebp.wrapping_add(8));
                esi = self.m.r32(ebp.wrapping_add(0xC));
                eax = (self.m.r8(ecx) as u32);
                edx = (self.m.r8(esi) as u32);
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DAF12; continue; }
                pc = 0x5DAEFD;
                continue;
            }
            0x5DAEFD => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                eax = edx;
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5DAFFF; continue; }
                pc = 0x5DAF12;
                continue;
            }
            0x5DAF12 => {
                eax = (self.m.r8(ecx.wrapping_add(1)) as u32);
                edx = (self.m.r8(esi.wrapping_add(1)) as u32);
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DAF33; continue; }
                pc = 0x5DAF1E;
                continue;
            }
            0x5DAF1E => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                eax = edx;
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5DAFFF; continue; }
                pc = 0x5DAF33;
                continue;
            }
            0x5DAF33 => {
                eax = (self.m.r8(ecx.wrapping_add(2)) as u32);
                edx = (self.m.r8(esi.wrapping_add(2)) as u32);
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DAF54; continue; }
                pc = 0x5DAF3F;
                continue;
            }
            0x5DAF3F => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                eax = edx;
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5DAFFF; continue; }
                pc = 0x5DAF54;
                continue;
            }
            0x5DAF54 => {
                eax = (self.m.r8(ecx.wrapping_add(3)) as u32);
                ecx = (self.m.r8(esi.wrapping_add(3)) as u32);
                pc = 0x5DAF5C;
                continue;
            }
            0x5DAF5C => {
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                if fl_a == fl_b { pc = 0x5DAFFF; continue; }
                pc = 0x5DAF64;
                continue;
            }
            0x5DAF64 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                ecx = (ecx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                ecx = ecx.wrapping_add(ecx.wrapping_mul(1)).wrapping_sub(1);
                eax = ecx;
                pc = 0x5DAFFF;
                continue;
            }
            0x5DAF76 => {
                ecx = self.m.r32(ebp.wrapping_add(8));
                esi = self.m.r32(ebp.wrapping_add(0xC));
                eax = (self.m.r8(ecx) as u32);
                edx = (self.m.r8(esi) as u32);
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DAF97; continue; }
                pc = 0x5DAF86;
                continue;
            }
            0x5DAF86 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                eax = edx;
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5DAFFF; continue; }
                pc = 0x5DAF97;
                continue;
            }
            0x5DAF97 => {
                eax = (self.m.r8(ecx.wrapping_add(1)) as u32);
                edx = (self.m.r8(esi.wrapping_add(1)) as u32);
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DAFB4; continue; }
                pc = 0x5DAFA3;
                continue;
            }
            0x5DAFA3 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                eax = edx;
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5DAFFF; continue; }
                pc = 0x5DAFB4;
                continue;
            }
            0x5DAFB4 => {
                eax = (self.m.r8(ecx.wrapping_add(2)) as u32);
                ecx = (self.m.r8(esi.wrapping_add(2)) as u32);
                pc = 0x5DAF5C;
                continue;
            }
            0x5DAFBE => {
                ecx = self.m.r32(ebp.wrapping_add(8));
                esi = self.m.r32(ebp.wrapping_add(0xC));
                eax = (self.m.r8(ecx) as u32);
                edx = (self.m.r8(esi) as u32);
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5DAFDF; continue; }
                pc = 0x5DAFCE;
                continue;
            }
            0x5DAFCE => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                eax = edx;
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5DAFFF; continue; }
                pc = 0x5DAFDF;
                continue;
            }
            0x5DAFDF => {
                eax = (self.m.r8(ecx.wrapping_add(1)) as u32);
                ecx = (self.m.r8(esi.wrapping_add(1)) as u32);
                pc = 0x5DAF5C;
                continue;
            }
            0x5DAFEC => {
                eax = self.m.r32(ebp.wrapping_add(8));
                ecx = self.m.r32(ebp.wrapping_add(0xC));
                eax = (self.m.r8(eax) as u32);
                ecx = (self.m.r8(ecx) as u32);
                pc = 0x5DAF5C;
                continue;
            }
            0x5DAFFD => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5DAFFF;
                continue;
            }
            0x5DAFFF => {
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

    /// WA 0x5db085 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5db085(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5DB085, 0);
        let mut pc = 0x5DB085u32;
        loop {
            match pc {
            0x5DB085 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                fl_a = esp; fl_b = 0x10;
                esp = esp.wrapping_sub(0x10);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ebp.wrapping_add(0x10)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x5DB09A; continue; }
                pc = 0x5DB093;
                continue;
            }
            0x5DB093 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5DB1D7;
                continue;
            }
            0x5DB09A => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp.wrapping_sub(0x10);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DB0A6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1803(&mut r) { self.gen_bt.push(0x5DB0A6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DB085, 0x5DB0A6);
                edi = self.m.r32(ebp.wrapping_sub(0xC));
                fl_a = self.m.r32(edi.wrapping_add(8)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x5DB0D4; continue; }
                pc = 0x5DB0AE;
                continue;
            }
            0x5DB0AE => {
                { let v = self.m.r32(ebp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DB0BC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d654d(&mut r) { self.gen_bt.push(0x5DB0BC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DB085, 0x5DB0BC);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = (((self.m.r8(ebp.wrapping_sub(4)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x5DB1D6; continue; }
                pc = 0x5DB0C8;
                continue;
            }
            0x5DB0C8 => {
                ecx = self.m.r32(ebp.wrapping_sub(8));
                { let v = (self.m.r32(ecx.wrapping_add(0x70)) & 0xFFFFFFFD); self.m.w32(ecx.wrapping_add(0x70), v); }
                fl_a = self.m.r32(ecx.wrapping_add(0x70)); fl_b = 0;
                pc = 0x5DB1D6;
                continue;
            }
            0x5DB0D4 => {
                fl_a = self.m.r32(ebp.wrapping_add(8)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x5DB107; continue; }
                pc = 0x5DB0D9;
                continue;
            }
            0x5DB0D9 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DB0DE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5DB0DE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DB085, 0x5DB0DE);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(eax, (0x16));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DB0EE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1150(&mut r) { self.gen_bt.push(0x5DB0EE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DB085, 0x5DB0EE);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                fl_a = (((self.m.r8(ebp.wrapping_sub(4)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x5DB0FD; continue; }
                pc = 0x5DB0F6;
                continue;
            }
            0x5DB0F6 => {
                eax = self.m.r32(ebp.wrapping_sub(8));
                { let v = (self.m.r32(eax.wrapping_add(0x70)) & 0xFFFFFFFD); self.m.w32(eax.wrapping_add(0x70), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x70)); fl_b = 0;
                pc = 0x5DB0FD;
                continue;
            }
            0x5DB0FD => {
                eax = 0x7FFFFFFF;
                pc = 0x5DB1D6;
                continue;
            }
            0x5DB107 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ebp.wrapping_add(0xC));
                fl_a = esi; fl_b = ebx;
                if fl_a != fl_b { pc = 0x5DB13D; continue; }
                pc = 0x5DB10F;
                continue;
            }
            0x5DB10F => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DB114);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5DB114); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DB085, 0x5DB114);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(eax, (0x16));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DB124);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1150(&mut r) { self.gen_bt.push(0x5DB124); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DB085, 0x5DB124);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                fl_a = (((self.m.r8(ebp.wrapping_sub(4)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x5DB133; continue; }
                pc = 0x5DB12C;
                continue;
            }
            0x5DB12C => {
                eax = self.m.r32(ebp.wrapping_sub(8));
                { let v = (self.m.r32(eax.wrapping_add(0x70)) & 0xFFFFFFFD); self.m.w32(eax.wrapping_add(0x70), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x70)); fl_b = 0;
                pc = 0x5DB133;
                continue;
            }
            0x5DB133 => {
                eax = 0x7FFFFFFF;
                pc = 0x5DB1D5;
                continue;
            }
            0x5DB13D => {
                eax = self.m.r32(ebp.wrapping_add(8));
                ecx = (ecx & !0xFFFF) | (((self.m.r8(eax) as u32)) & 0xFFFF);
                { let v = (self.m.r32(ebp.wrapping_add(0x10)).wrapping_sub(1)); self.m.w32(ebp.wrapping_add(0x10), v); }
                fl_a = self.m.r32(ebp.wrapping_add(0x10)); fl_b = 0;
                ecx = (ecx & 0xFFFF);
                edx = (ecx & 0xFF);
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                fl_a = (((self.m.r8(edx.wrapping_add(edi.wrapping_mul(1)).wrapping_add(0x1D)) as u32) & 4) & 0xFF); fl_b = 0;
                self.m.w32(ebp.wrapping_add(8), (eax));
                if fl_a == 0 { pc = 0x5DB184; continue; }
                pc = 0x5DB158;
                continue;
            }
            0x5DB158 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x10)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x5DB16E; continue; }
                pc = 0x5DB15D;
                continue;
            }
            0x5DB15D => {
                eax = (self.m.r8(esi) as u32);
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((self.m.r8(eax.wrapping_add(edi.wrapping_mul(1)).wrapping_add(0x1D)) as u32) & 4) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5DB1C7; continue; }
                pc = 0x5DB169;
                continue;
            }
            0x5DB169 => {
                eax = (eax & 0xFFFF);
                pc = 0x5DB1B4;
                continue;
            }
            0x5DB16E => {
                eax = (eax & !0xFF) | (((self.m.r8(eax) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a != fl_b { pc = 0x5DB178; continue; }
                pc = 0x5DB174;
                continue;
            }
            0x5DB174 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5DB184;
                continue;
            }
            0x5DB178 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                { let v = (self.m.r32(ebp.wrapping_add(8)).wrapping_add(1)); self.m.w32(ebp.wrapping_add(8), v); }
                fl_a = self.m.r32(ebp.wrapping_add(8)); fl_b = 0;
                edx = (edx & !0xFF00) | ((((ecx & 0xFF)) & 0xFF) << 8);
                edx = (edx & !0xFF) | (((eax & 0xFF)) & 0xFF);
                ecx = (edx & 0xFFFF);
                pc = 0x5DB184;
                continue;
            }
            0x5DB184 => {
                eax = (eax & !0xFFFF) | (((self.m.r8(esi) as u32)) & 0xFFFF);
                eax = (eax & 0xFFFF);
                edx = (eax & 0xFF);
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = 0;
                fl_a = (((self.m.r8(edx.wrapping_add(edi.wrapping_mul(1)).wrapping_add(0x1D)) as u32) & 4) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5DB1B4; continue; }
                pc = 0x5DB196;
                continue;
            }
            0x5DB196 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x10)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x5DB19F; continue; }
                pc = 0x5DB19B;
                continue;
            }
            0x5DB19B => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5DB1B4;
                continue;
            }
            0x5DB19F => {
                edx = (edx & !0xFF) | (((self.m.r8(esi) as u32)) & 0xFF);
                { let v = (self.m.r32(ebp.wrapping_add(0x10)).wrapping_sub(1)); self.m.w32(ebp.wrapping_add(0x10), v); }
                fl_a = self.m.r32(ebp.wrapping_add(0x10)); fl_b = 0;
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x5DB19B; continue; }
                pc = 0x5DB1A8;
                continue;
            }
            0x5DB1A8 => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                ebx = (ebx & !0xFF00) | ((((eax & 0xFF)) & 0xFF) << 8);
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = 0;
                ebx = (ebx & !0xFF) | (((edx & 0xFF)) & 0xFF);
                eax = (ebx & 0xFFFF);
                ebx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5DB1B4;
                continue;
            }
            0x5DB1B4 => {
                fl_a = (((eax & 0xFFFF)) & 0xFFFF); fl_b = (((ecx & 0xFFFF)) & 0xFFFF);
                if fl_a != fl_b { pc = 0x5DB1DA; continue; }
                pc = 0x5DB1B9;
                continue;
            }
            0x5DB1B9 => {
                fl_a = (((ecx & 0xFFFF)) & 0xFFFF); fl_b = (((ebx & 0xFFFF)) & 0xFFFF);
                if fl_a == fl_b { pc = 0x5DB1C7; continue; }
                pc = 0x5DB1BE;
                continue;
            }
            0x5DB1BE => {
                fl_a = self.m.r32(ebp.wrapping_add(0x10)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x5DB13D; continue; }
                pc = 0x5DB1C7;
                continue;
            }
            0x5DB1C7 => {
                fl_a = (((self.m.r8(ebp.wrapping_sub(4)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x5DB1D3; continue; }
                pc = 0x5DB1CC;
                continue;
            }
            0x5DB1CC => {
                eax = self.m.r32(ebp.wrapping_sub(8));
                { let v = (self.m.r32(eax.wrapping_add(0x70)) & 0xFFFFFFFD); self.m.w32(eax.wrapping_add(0x70), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x70)); fl_b = 0;
                pc = 0x5DB1D3;
                continue;
            }
            0x5DB1D3 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5DB1D5;
                continue;
            }
            0x5DB1D5 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5DB1D6;
                continue;
            }
            0x5DB1D6 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5DB1D7;
                continue;
            }
            0x5DB1D7 => {
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp; ebp = self.m.r32(esp); esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5DB1DA => {
                eax = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                eax = eax & 2;
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                fl_a = (((self.m.r8(ebp.wrapping_sub(4)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x5DB1D5; continue; }
                pc = 0x5DB1E5;
                continue;
            }
            0x5DB1E5 => {
                ecx = self.m.r32(ebp.wrapping_sub(8));
                { let v = (self.m.r32(ecx.wrapping_add(0x70)) & 0xFFFFFFFD); self.m.w32(ecx.wrapping_add(0x70), v); }
                fl_a = self.m.r32(ecx.wrapping_add(0x70)); fl_b = 0;
                pc = 0x5DB1D5;
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5db1ee (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5db1ee(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5DB1EE, 0);
        let mut pc = 0x5DB1EEu32;
        loop {
            match pc {
            0x5DB1EE => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DB201);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db085(&mut r) { self.gen_bt.push(0x5DB201); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DB1EE, 0x5DB201);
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

    /// WA 0x5db3b5 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5db3b5(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5DB3B5, 0);
        let mut pc = 0x5DB3B5u32;
        loop {
            match pc {
            0x5DB3B5 => {
                { let v = 0x10; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x681608; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DB3C1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d99ac(&mut r) { self.gen_bt.push(0x5DB3C1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DB3B5, 0x5DB3C1);
                eax = 0;
                fl_a = 0; fl_b = 0;
                ebx = self.m.r32(ebp.wrapping_add(8));
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ebx; fl_b = edi;
                eax = (eax & !0xFF) | (((fl_a != fl_b) as u32) & 0xFF);
                fl_a = eax; fl_b = edi;
                if fl_a != fl_b { pc = 0x5DB3F0; continue; }
                pc = 0x5DB3D1;
                continue;
            }
            0x5DB3D1 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DB3D6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5DB3D6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DB3B5, 0x5DB3D6);
                self.m.w32(eax, (0x16));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DB3E6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1150(&mut r) { self.gen_bt.push(0x5DB3E6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DB3B5, 0x5DB3E6);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                pc = 0x5DB3E9;
                continue;
            }
            0x5DB3E9 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5DB4AD;
                continue;
            }
            0x5DB3F0 => {
                esi = self.m.r32(ebp.wrapping_add(0xC));
                fl_a = esi; fl_b = 0xFFFFFFE0;
                if fl_a <= fl_b { pc = 0x5DB405; continue; }
                pc = 0x5DB3F8;
                continue;
            }
            0x5DB3F8 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DB3FD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5DB3FD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DB3B5, 0x5DB3FD);
                self.m.w32(eax, (0xC));
                pc = 0x5DB3E9;
                continue;
            }
            0x5DB405 => {
                fl_a = self.m.r32(0x8C3128); fl_b = 3;
                if fl_a != fl_b { pc = 0x5DB4A4; continue; }
                pc = 0x5DB412;
                continue;
            }
            0x5DB412 => {
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DB419);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db946(&mut r) { self.gen_bt.push(0x5DB419); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DB3B5, 0x5DB419);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ebp.wrapping_sub(4), (edi));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DB423);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dba74(&mut r) { self.gen_bt.push(0x5DB423); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DB3B5, 0x5DB423);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ebp.wrapping_sub(0x20), (eax));
                fl_a = eax; fl_b = edi;
                if fl_a == fl_b { pc = 0x5DB448; continue; }
                pc = 0x5DB42B;
                continue;
            }
            0x5DB42B => {
                self.m.w32(ebp.wrapping_sub(0x1C), (edi));
                fl_a = esi; fl_b = self.m.r32(0x8C3118);
                if fl_a > fl_b { pc = 0x5DB448; continue; }
                pc = 0x5DB436;
                continue;
            }
            0x5DB436 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DB43E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dbf69(&mut r) { self.gen_bt.push(0x5DB43E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DB3B5, 0x5DB43E);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5DB448; continue; }
                pc = 0x5DB445;
                continue;
            }
            0x5DB445 => {
                self.m.w32(ebp.wrapping_sub(0x1C), (ebx));
                pc = 0x5DB448;
                continue;
            }
            0x5DB448 => {
                self.m.w32(ebp.wrapping_sub(4), (0xFFFFFFFE));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DB454);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db49b(&mut r) { self.gen_bt.push(0x5DB454); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DB3B5, 0x5DB454);
                fl_a = self.m.r32(ebp.wrapping_sub(0x20)); fl_b = edi;
                if fl_a != fl_b { pc = 0x5DB4A8; continue; }
                pc = 0x5DB459;
                continue;
            }
            0x5DB459 => {
                fl_a = esi; fl_b = edi;
                if fl_a != fl_b { pc = 0x5DB460; continue; }
                pc = 0x5DB45D;
                continue;
            }
            0x5DB45D => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = 0;
                pc = 0x5DB460;
                continue;
            }
            0x5DB460 => {
                let addo = 0xF;
                esi = esi.wrapping_add(0xF);
                fl_a = esi; fl_b = addo;
                esi = esi & 0xFFFFFFF0;
                fl_a = esi; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5DB46A;
                continue;
            }
            0x5DB46A => {
                { let v = 0x10; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(0x6B2198); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A214);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DB478);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5DB478); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DB3B5, 0x5DB478);
                ebx = eax;
                fl_a = ebx; fl_b = edi;
                if fl_a != fl_b { pc = 0x5DB4AB; continue; }
                pc = 0x5DB47E;
                continue;
            }
            0x5DB47E => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DB483);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5DB483); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DB3B5, 0x5DB483);
                esi = eax;
                let tgt = self.m.r32(0x61A3DC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DB48B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5DB48B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DB3B5, 0x5DB48B);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DB491);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6ae4(&mut r) { self.gen_bt.push(0x5DB491); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DB3B5, 0x5DB491);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(esi, (eax));
                pc = 0x5DB4AB;
                continue;
            }
            0x5DB4A4 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5DB46A;
                continue;
            }
            0x5DB4A8 => {
                ebx = self.m.r32(ebp.wrapping_sub(0x1C));
                pc = 0x5DB4AB;
                continue;
            }
            0x5DB4AB => {
                eax = ebx;
                pc = 0x5DB4AD;
                continue;
            }
            0x5DB4AD => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DB4B2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d99f1(&mut r) { self.gen_bt.push(0x5DB4B2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DB3B5, 0x5DB4B2);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5db49b (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5db49b(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5DB49B, 0);
        let mut pc = 0x5DB49Bu32;
        loop {
            match pc {
            0x5DB49B => {
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DB4A2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db86e(&mut r) { self.gen_bt.push(0x5DB4A2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DB49B, 0x5DB4A2);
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

    /// WA 0x5db4b3 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5db4b3(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5DB4B3, 0);
        let mut pc = 0x5DB4B3u32;
        loop {
            match pc {
            0x5DB4B3 => {
                { let v = 0x10; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x681628; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DB4BF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d99ac(&mut r) { self.gen_bt.push(0x5DB4BF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DB4B3, 0x5DB4BF);
                eax = 0;
                fl_a = 0; fl_b = 0;
                ebx = self.m.r32(ebp.wrapping_add(8));
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ebx; fl_b = edi;
                eax = (eax & !0xFF) | (((fl_a != fl_b) as u32) & 0xFF);
                fl_a = eax; fl_b = edi;
                if fl_a != fl_b { pc = 0x5DB4EC; continue; }
                pc = 0x5DB4CF;
                continue;
            }
            0x5DB4CF => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DB4D4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5DB4D4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DB4B3, 0x5DB4D4);
                self.m.w32(eax, (0x16));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DB4E4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1150(&mut r) { self.gen_bt.push(0x5DB4E4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DB4B3, 0x5DB4E4);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x5DB53F;
                continue;
            }
            0x5DB4EC => {
                fl_a = self.m.r32(0x8C3128); fl_b = 3;
                if fl_a != fl_b { pc = 0x5DB52D; continue; }
                pc = 0x5DB4F5;
                continue;
            }
            0x5DB4F5 => {
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DB4FC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db946(&mut r) { self.gen_bt.push(0x5DB4FC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DB4B3, 0x5DB4FC);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ebp.wrapping_sub(4), (edi));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DB506);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dba74(&mut r) { self.gen_bt.push(0x5DB506); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DB4B3, 0x5DB506);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ebp.wrapping_sub(0x20), (eax));
                fl_a = eax; fl_b = edi;
                if fl_a == fl_b { pc = 0x5DB519; continue; }
                pc = 0x5DB50E;
                continue;
            }
            0x5DB50E => {
                esi = self.m.r32(ebx.wrapping_sub(4));
                fl_a = esi; fl_b = 9;
                esi = esi.wrapping_sub(9);
                self.m.w32(ebp.wrapping_sub(0x1C), (esi));
                pc = 0x5DB51C;
                continue;
            }
            0x5DB519 => {
                esi = self.m.r32(ebp.wrapping_sub(0x1C));
                pc = 0x5DB51C;
                continue;
            }
            0x5DB51C => {
                self.m.w32(ebp.wrapping_sub(4), (0xFFFFFFFE));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DB528);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db54d(&mut r) { self.gen_bt.push(0x5DB528); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DB4B3, 0x5DB528);
                fl_a = self.m.r32(ebp.wrapping_sub(0x20)); fl_b = edi;
                if fl_a != fl_b { pc = 0x5DB53D; continue; }
                pc = 0x5DB52D;
                continue;
            }
            0x5DB52D => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(0x6B2198); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A250);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DB53B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5DB53B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DB4B3, 0x5DB53B);
                esi = eax;
                pc = 0x5DB53D;
                continue;
            }
            0x5DB53D => {
                eax = esi;
                pc = 0x5DB53F;
                continue;
            }
            0x5DB53F => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DB544);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d99f1(&mut r) { self.gen_bt.push(0x5DB544); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DB4B3, 0x5DB544);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5db54d (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5db54d(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5DB54D, 0);
        let mut pc = 0x5DB54Du32;
        loop {
            match pc {
            0x5DB54D => {
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DB554);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db86e(&mut r) { self.gen_bt.push(0x5DB554); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DB54D, 0x5DB554);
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

    /// WA 0x5db610 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5db610(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5DB610, 0);
        let mut pc = 0x5DB610u32;
        loop {
            match pc {
            0x5DB610 => {
                eax = self.m.r32(esp.wrapping_add(8));
                ecx = self.m.r32(esp.wrapping_add(0x10));
                ecx = ecx | eax;
                fl_a = ecx; fl_b = 0;
                ecx = self.m.r32(esp.wrapping_add(0xC));
                if fl_a != 0 { pc = 0x5DB629; continue; }
                pc = 0x5DB620;
                continue;
            }
            0x5DB620 => {
                eax = self.m.r32(esp.wrapping_add(4));
                { let p = (eax as u64) * (ecx as u64); eax = p as u32; edx = (p >> 32) as u32; fl_a = (edx != 0) as u32; fl_b = 0; }
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5DB629 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let p = (eax as u64) * (ecx as u64); eax = p as u32; edx = (p >> 32) as u32; fl_a = (edx != 0) as u32; fl_b = 0; }
                ebx = eax;
                eax = self.m.r32(esp.wrapping_add(8));
                { let p = (eax as u64) * (self.m.r32(esp.wrapping_add(0x14)) as u64); eax = p as u32; edx = (p >> 32) as u32; fl_a = (edx != 0) as u32; fl_b = 0; }
                let addo = eax;
                ebx = ebx.wrapping_add(eax);
                fl_a = ebx; fl_b = addo;
                eax = self.m.r32(esp.wrapping_add(8));
                { let p = (eax as u64) * (ecx as u64); eax = p as u32; edx = (p >> 32) as u32; fl_a = (edx != 0) as u32; fl_b = 0; }
                let addo = ebx;
                edx = edx.wrapping_add(ebx);
                fl_a = edx; fl_b = addo;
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

    /// WA 0x5db7ae (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5db7ae(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5DB7AE, 0);
        let mut pc = 0x5DB7AEu32;
        loop {
            match pc {
            0x5DB7AE => {
                { let v = self.m.r32(0x6B2040); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DB7B9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dcb59(&mut r) { self.gen_bt.push(0x5DB7B9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DB7AE, 0x5DB7B9);
                fl_a = eax & eax; fl_b = 0;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a == 0 { pc = 0x5DB7CD; continue; }
                pc = 0x5DB7BE;
                continue;
            }
            0x5DB7BE => {
                { let v = self.m.r32(esp.wrapping_add(4)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DB7C4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5DB7C4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DB7AE, 0x5DB7C4);
                fl_a = eax & eax; fl_b = 0;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a == 0 { pc = 0x5DB7CD; continue; }
                pc = 0x5DB7C9;
                continue;
            }
            0x5DB7C9 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5DB7CD => {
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

    /// WA 0x5db883 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5db883(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5DB883, 0);
        let mut pc = 0x5DB883u32;
        loop {
            match pc {
            0x5DB883 => {
                { let v = 0xC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x681648; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DB88F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d99ac(&mut r) { self.gen_bt.push(0x5DB88F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DB883, 0x5DB88F);
                edi = 0;
                fl_a = 0; fl_b = 0;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = 0;
                self.m.w32(ebp.wrapping_sub(0x1C), (edi));
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(0x6B2198); fl_b = ebx;
                if fl_a != fl_b { pc = 0x5DB8B7; continue; }
                pc = 0x5DB89F;
                continue;
            }
            0x5DB89F => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DB8A4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dca35(&mut r) { self.gen_bt.push(0x5DB8A4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DB883, 0x5DB8A4);
                { let v = 0x1E; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DB8AB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc895(&mut r) { self.gen_bt.push(0x5DB8AB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DB883, 0x5DB8AB);
                { let v = 0xFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DB8B5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d2347(&mut r) { self.gen_bt.push(0x5DB8B5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DB883, 0x5DB8B5);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5DB8B7;
                continue;
            }
            0x5DB8B7 => {
                esi = self.m.r32(ebp.wrapping_add(8));
                esi = esi.wrapping_mul(8).wrapping_add(0x696340);
                fl_a = self.m.r32(esi); fl_b = ebx;
                if fl_a == fl_b { pc = 0x5DB8C9; continue; }
                pc = 0x5DB8C5;
                continue;
            }
            0x5DB8C5 => {
                eax = edi;
                pc = 0x5DB937;
                continue;
            }
            0x5DB8C9 => {
                { let v = 0x18; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DB8D0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e032d(&mut r) { self.gen_bt.push(0x5DB8D0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DB883, 0x5DB8D0);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                edi = eax;
                fl_a = edi; fl_b = ebx;
                if fl_a != fl_b { pc = 0x5DB8E6; continue; }
                pc = 0x5DB8D7;
                continue;
            }
            0x5DB8D7 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DB8DC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5DB8DC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DB883, 0x5DB8DC);
                self.m.w32(eax, (0xC));
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5DB937;
                continue;
            }
            0x5DB8E6 => {
                { let v = 0xA; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DB8ED);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db946(&mut r) { self.gen_bt.push(0x5DB8ED); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DB883, 0x5DB8ED);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ebp.wrapping_sub(4), (ebx));
                fl_a = self.m.r32(esi); fl_b = ebx;
                if fl_a != fl_b { pc = 0x5DB921; continue; }
                pc = 0x5DB8F5;
                continue;
            }
            0x5DB8F5 => {
                { let v = 0xFA0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DB900);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e0b7b(&mut r) { self.gen_bt.push(0x5DB900); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DB883, 0x5DB900);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5DB91D; continue; }
                pc = 0x5DB906;
                continue;
            }
            0x5DB906 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DB90C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5DB90C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DB883, 0x5DB90C);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DB912);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5DB912); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DB883, 0x5DB912);
                self.m.w32(eax, (0xC));
                self.m.w32(ebp.wrapping_sub(0x1C), (ebx));
                pc = 0x5DB928;
                continue;
            }
            0x5DB91D => {
                self.m.w32(esi, (edi));
                pc = 0x5DB928;
                continue;
            }
            0x5DB921 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DB927);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5DB927); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DB883, 0x5DB927);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5DB928;
                continue;
            }
            0x5DB928 => {
                self.m.w32(ebp.wrapping_sub(4), (0xFFFFFFFE));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DB934);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db93d(&mut r) { self.gen_bt.push(0x5DB934); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DB883, 0x5DB934);
                eax = self.m.r32(ebp.wrapping_sub(0x1C));
                pc = 0x5DB937;
                continue;
            }
            0x5DB937 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DB93C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d99f1(&mut r) { self.gen_bt.push(0x5DB93C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DB883, 0x5DB93C);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5db93d (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5db93d(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5DB93D, 0);
        let mut pc = 0x5DB93Du32;
        loop {
            match pc {
            0x5DB93D => {
                { let v = 0xA; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DB944);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db86e(&mut r) { self.gen_bt.push(0x5DB944); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DB93D, 0x5DB944);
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

    /// WA 0x5dba74 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5dba74(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5DBA74, 0);
        let mut pc = 0x5DBA74u32;
        loop {
            match pc {
            0x5DBA74 => {
                ecx = self.m.r32(0x8C3110);
                eax = self.m.r32(0x8C3114);
                ecx = ecx.wrapping_mul(0x14);
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                pc = 0x5DBA98;
                continue;
            }
            0x5DBA86 => {
                edx = self.m.r32(esp.wrapping_add(4));
                fl_a = edx; fl_b = self.m.r32(eax.wrapping_add(0xC));
                edx = edx.wrapping_sub(self.m.r32(eax.wrapping_add(0xC)));
                fl_a = edx; fl_b = 0x100000;
                if fl_a < fl_b { pc = 0x5DBA9E; continue; }
                pc = 0x5DBA95;
                continue;
            }
            0x5DBA95 => {
                let addo = 0x14;
                eax = eax.wrapping_add(0x14);
                fl_a = eax; fl_b = addo;
                pc = 0x5DBA98;
                continue;
            }
            0x5DBA98 => {
                fl_a = eax; fl_b = ecx;
                if fl_a < fl_b { pc = 0x5DBA86; continue; }
                pc = 0x5DBA9C;
                continue;
            }
            0x5DBA9C => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5DBA9E;
                continue;
            }
            0x5DBA9E => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5dba9f (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5dba9f(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5DBA9F, 0);
        let mut pc = 0x5DBA9Fu32;
        loop {
            match pc {
            0x5DBA9F => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                fl_a = esp; fl_b = 0x10;
                esp = esp.wrapping_sub(0x10);
                ecx = self.m.r32(ebp.wrapping_add(8));
                eax = self.m.r32(ecx.wrapping_add(0x10));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ebp.wrapping_add(0xC));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = esi;
                fl_a = edi; fl_b = self.m.r32(ecx.wrapping_add(0xC));
                edi = edi.wrapping_sub(self.m.r32(ecx.wrapping_add(0xC)));
                let addo = 0xFFFFFFFC;
                esi = esi.wrapping_add(0xFFFFFFFC);
                fl_a = esi; fl_b = addo;
                fl_c = (edi >> (15 - 1)) & 1;
                edi = (edi >> (0xF & 31));
                fl_a = edi; fl_b = 0;
                ecx = edi;
                ecx = ecx.wrapping_mul(0x204);
                ecx = ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x144);
                self.m.w32(ebp.wrapping_sub(0x10), (ecx));
                ecx = self.m.r32(esi);
                ecx = ecx.wrapping_sub(1);
                fl_a = ecx; fl_b = 0;
                fl_a = (((ecx & 0xFF) & 1) & 0xFF); fl_b = 0;
                self.m.w32(ebp.wrapping_sub(4), (ecx));
                if fl_a != 0 { pc = 0x5DBDAF; continue; }
                pc = 0x5DBADC;
                continue;
            }
            0x5DBADC => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = ecx.wrapping_add(esi.wrapping_mul(1));
                edx = self.m.r32(ebx);
                self.m.w32(ebp.wrapping_sub(0xC), (edx));
                edx = self.m.r32(esi.wrapping_sub(4));
                self.m.w32(ebp.wrapping_sub(8), (edx));
                edx = self.m.r32(ebp.wrapping_sub(0xC));
                fl_a = (((edx & 0xFF) & 1) & 0xFF); fl_b = 0;
                self.m.w32(ebp.wrapping_add(0xC), (ebx));
                if fl_a != 0 { pc = 0x5DBB6A; continue; }
                pc = 0x5DBAF6;
                continue;
            }
            0x5DBAF6 => {
                fl_c = (((edx as i32) >> (4 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (4 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = edx.wrapping_sub(1);
                fl_a = edx; fl_b = 0;
                fl_a = edx; fl_b = 0x3F;
                if fl_a <= fl_b { pc = 0x5DBB02; continue; }
                pc = 0x5DBAFF;
                continue;
            }
            0x5DBAFF => {
                { let v = 0x3F; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5DBB02;
                continue;
            }
            0x5DBB02 => {
                ecx = self.m.r32(ebx.wrapping_add(4));
                fl_a = ecx; fl_b = self.m.r32(ebx.wrapping_add(8));
                if fl_a != fl_b { pc = 0x5DBB4C; continue; }
                pc = 0x5DBB0A;
                continue;
            }
            0x5DBB0A => {
                fl_a = edx; fl_b = 0x20;
                ebx = 0x80000000;
                if fl_a >= fl_b { pc = 0x5DBB2D; continue; }
                pc = 0x5DBB14;
                continue;
            }
            0x5DBB14 => {
                ecx = edx;
                ebx = (ebx >> ((ecx & 0xFF) & 31));
                fl_a = ebx; fl_b = 0;
                ecx = edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(4);
                ebx = !ebx;
                { let v = (self.m.r32(eax.wrapping_add(edi.wrapping_mul(4)).wrapping_add(0x44)) & ebx); self.m.w32(eax.wrapping_add(edi.wrapping_mul(4)).wrapping_add(0x44), v); }
                fl_a = self.m.r32(eax.wrapping_add(edi.wrapping_mul(4)).wrapping_add(0x44)); fl_b = 0;
                { let v = ((self.m.r8(ecx) as u32).wrapping_sub(1)) as u8; self.m.w8(ecx, v); }
                fl_a = (((self.m.r8(ecx) as u32)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5DBB49; continue; }
                pc = 0x5DBB26;
                continue;
            }
            0x5DBB26 => {
                ecx = self.m.r32(ebp.wrapping_add(8));
                { let v = (self.m.r32(ecx) & ebx); self.m.w32(ecx, v); }
                fl_a = self.m.r32(ecx); fl_b = 0;
                pc = 0x5DBB49;
                continue;
            }
            0x5DBB2D => {
                ecx = edx.wrapping_sub(0x20);
                ebx = (ebx >> ((ecx & 0xFF) & 31));
                fl_a = ebx; fl_b = 0;
                ecx = edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(4);
                ebx = !ebx;
                { let v = (self.m.r32(eax.wrapping_add(edi.wrapping_mul(4)).wrapping_add(0xC4)) & ebx); self.m.w32(eax.wrapping_add(edi.wrapping_mul(4)).wrapping_add(0xC4), v); }
                fl_a = self.m.r32(eax.wrapping_add(edi.wrapping_mul(4)).wrapping_add(0xC4)); fl_b = 0;
                { let v = ((self.m.r8(ecx) as u32).wrapping_sub(1)) as u8; self.m.w8(ecx, v); }
                fl_a = (((self.m.r8(ecx) as u32)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5DBB49; continue; }
                pc = 0x5DBB43;
                continue;
            }
            0x5DBB43 => {
                ecx = self.m.r32(ebp.wrapping_add(8));
                { let v = (self.m.r32(ecx.wrapping_add(4)) & ebx); self.m.w32(ecx.wrapping_add(4), v); }
                fl_a = self.m.r32(ecx.wrapping_add(4)); fl_b = 0;
                pc = 0x5DBB49;
                continue;
            }
            0x5DBB49 => {
                ebx = self.m.r32(ebp.wrapping_add(0xC));
                pc = 0x5DBB4C;
                continue;
            }
            0x5DBB4C => {
                edx = self.m.r32(ebx.wrapping_add(8));
                ebx = self.m.r32(ebx.wrapping_add(4));
                ecx = self.m.r32(ebp.wrapping_sub(4));
                let addo = self.m.r32(ebp.wrapping_sub(0xC));
                ecx = ecx.wrapping_add(self.m.r32(ebp.wrapping_sub(0xC)));
                fl_a = ecx; fl_b = addo;
                self.m.w32(edx.wrapping_add(4), (ebx));
                edx = self.m.r32(ebp.wrapping_add(0xC));
                ebx = self.m.r32(edx.wrapping_add(4));
                edx = self.m.r32(edx.wrapping_add(8));
                self.m.w32(ebx.wrapping_add(8), (edx));
                self.m.w32(ebp.wrapping_sub(4), (ecx));
                pc = 0x5DBB6A;
                continue;
            }
            0x5DBB6A => {
                edx = ecx;
                fl_c = (((edx as i32) >> (4 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (4 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = edx.wrapping_sub(1);
                fl_a = edx; fl_b = 0;
                fl_a = edx; fl_b = 0x3F;
                if fl_a <= fl_b { pc = 0x5DBB78; continue; }
                pc = 0x5DBB75;
                continue;
            }
            0x5DBB75 => {
                { let v = 0x3F; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5DBB78;
                continue;
            }
            0x5DBB78 => {
                ebx = self.m.r32(ebp.wrapping_sub(8));
                ebx = ebx & 1;
                fl_a = ebx; fl_b = 0;
                self.m.w32(ebp.wrapping_sub(0xC), (ebx));
                if fl_a != 0 { pc = 0x5DBC16; continue; }
                pc = 0x5DBB87;
                continue;
            }
            0x5DBB87 => {
                fl_a = esi; fl_b = self.m.r32(ebp.wrapping_sub(8));
                esi = esi.wrapping_sub(self.m.r32(ebp.wrapping_sub(8)));
                ebx = self.m.r32(ebp.wrapping_sub(8));
                fl_c = (((ebx as i32) >> (4 - 1)) as u32) & 1;
                ebx = (((ebx as i32) >> (4 & 31)) as u32);
                fl_a = ebx; fl_b = 0;
                { let v = 0x3F; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_add(0xC), (esi));
                ebx = ebx.wrapping_sub(1);
                fl_a = ebx; fl_b = 0;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                fl_a = ebx; fl_b = esi;
                if fl_a <= fl_b { pc = 0x5DBB9D; continue; }
                pc = 0x5DBB9B;
                continue;
            }
            0x5DBB9B => {
                ebx = esi;
                pc = 0x5DBB9D;
                continue;
            }
            0x5DBB9D => {
                let addo = self.m.r32(ebp.wrapping_sub(8));
                ecx = ecx.wrapping_add(self.m.r32(ebp.wrapping_sub(8)));
                fl_a = ecx; fl_b = addo;
                edx = ecx;
                fl_c = (((edx as i32) >> (4 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (4 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = edx.wrapping_sub(1);
                fl_a = edx; fl_b = 0;
                fl_a = edx; fl_b = esi;
                self.m.w32(ebp.wrapping_sub(4), (ecx));
                if fl_a <= fl_b { pc = 0x5DBBAF; continue; }
                pc = 0x5DBBAD;
                continue;
            }
            0x5DBBAD => {
                edx = esi;
                pc = 0x5DBBAF;
                continue;
            }
            0x5DBBAF => {
                fl_a = ebx; fl_b = edx;
                if fl_a == fl_b { pc = 0x5DBC11; continue; }
                pc = 0x5DBBB3;
                continue;
            }
            0x5DBBB3 => {
                ecx = self.m.r32(ebp.wrapping_add(0xC));
                esi = self.m.r32(ecx.wrapping_add(4));
                fl_a = esi; fl_b = self.m.r32(ecx.wrapping_add(8));
                if fl_a != fl_b { pc = 0x5DBBF9; continue; }
                pc = 0x5DBBBE;
                continue;
            }
            0x5DBBBE => {
                fl_a = ebx; fl_b = 0x20;
                esi = 0x80000000;
                if fl_a >= fl_b { pc = 0x5DBBDF; continue; }
                pc = 0x5DBBC8;
                continue;
            }
            0x5DBBC8 => {
                ecx = ebx;
                esi = (esi >> ((ecx & 0xFF) & 31));
                fl_a = esi; fl_b = 0;
                esi = !esi;
                { let v = (self.m.r32(eax.wrapping_add(edi.wrapping_mul(4)).wrapping_add(0x44)) & esi); self.m.w32(eax.wrapping_add(edi.wrapping_mul(4)).wrapping_add(0x44), v); }
                fl_a = self.m.r32(eax.wrapping_add(edi.wrapping_mul(4)).wrapping_add(0x44)); fl_b = 0;
                { let v = ((self.m.r8(ebx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(4)) as u32).wrapping_sub(1)) as u8; self.m.w8(ebx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(4), v); }
                fl_a = (((self.m.r8(ebx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(4)) as u32)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5DBBF9; continue; }
                pc = 0x5DBBD8;
                continue;
            }
            0x5DBBD8 => {
                ecx = self.m.r32(ebp.wrapping_add(8));
                { let v = (self.m.r32(ecx) & esi); self.m.w32(ecx, v); }
                fl_a = self.m.r32(ecx); fl_b = 0;
                pc = 0x5DBBF9;
                continue;
            }
            0x5DBBDF => {
                ecx = ebx.wrapping_sub(0x20);
                esi = (esi >> ((ecx & 0xFF) & 31));
                fl_a = esi; fl_b = 0;
                esi = !esi;
                { let v = (self.m.r32(eax.wrapping_add(edi.wrapping_mul(4)).wrapping_add(0xC4)) & esi); self.m.w32(eax.wrapping_add(edi.wrapping_mul(4)).wrapping_add(0xC4), v); }
                fl_a = self.m.r32(eax.wrapping_add(edi.wrapping_mul(4)).wrapping_add(0xC4)); fl_b = 0;
                { let v = ((self.m.r8(ebx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(4)) as u32).wrapping_sub(1)) as u8; self.m.w8(ebx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(4), v); }
                fl_a = (((self.m.r8(ebx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(4)) as u32)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5DBBF9; continue; }
                pc = 0x5DBBF3;
                continue;
            }
            0x5DBBF3 => {
                ecx = self.m.r32(ebp.wrapping_add(8));
                { let v = (self.m.r32(ecx.wrapping_add(4)) & esi); self.m.w32(ecx.wrapping_add(4), v); }
                fl_a = self.m.r32(ecx.wrapping_add(4)); fl_b = 0;
                pc = 0x5DBBF9;
                continue;
            }
            0x5DBBF9 => {
                ecx = self.m.r32(ebp.wrapping_add(0xC));
                esi = self.m.r32(ecx.wrapping_add(8));
                ecx = self.m.r32(ecx.wrapping_add(4));
                self.m.w32(esi.wrapping_add(4), (ecx));
                ecx = self.m.r32(ebp.wrapping_add(0xC));
                esi = self.m.r32(ecx.wrapping_add(4));
                ecx = self.m.r32(ecx.wrapping_add(8));
                self.m.w32(esi.wrapping_add(8), (ecx));
                pc = 0x5DBC11;
                continue;
            }
            0x5DBC11 => {
                esi = self.m.r32(ebp.wrapping_add(0xC));
                pc = 0x5DBC19;
                continue;
            }
            0x5DBC16 => {
                ebx = self.m.r32(ebp.wrapping_add(8));
                pc = 0x5DBC19;
                continue;
            }
            0x5DBC19 => {
                fl_a = self.m.r32(ebp.wrapping_sub(0xC)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5DBC27; continue; }
                pc = 0x5DBC1F;
                continue;
            }
            0x5DBC1F => {
                fl_a = ebx; fl_b = edx;
                if fl_a == fl_b { pc = 0x5DBCA7; continue; }
                pc = 0x5DBC27;
                continue;
            }
            0x5DBC27 => {
                ecx = self.m.r32(ebp.wrapping_sub(0x10));
                ecx = ecx.wrapping_add(edx.wrapping_mul(8));
                ebx = self.m.r32(ecx.wrapping_add(4));
                self.m.w32(esi.wrapping_add(8), (ecx));
                self.m.w32(esi.wrapping_add(4), (ebx));
                self.m.w32(ecx.wrapping_add(4), (esi));
                ecx = self.m.r32(esi.wrapping_add(4));
                self.m.w32(ecx.wrapping_add(8), (esi));
                ecx = self.m.r32(esi.wrapping_add(4));
                fl_a = ecx; fl_b = self.m.r32(esi.wrapping_add(8));
                if fl_a != fl_b { pc = 0x5DBCA7; continue; }
                pc = 0x5DBC47;
                continue;
            }
            0x5DBC47 => {
                ecx = (ecx & !0xFF) | (((self.m.r8(edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(4)) as u32)) & 0xFF);
                self.m.w8(ebp.wrapping_add(0xF), ((ecx & 0xFF)) as u8);
                ecx = (ecx & !0xFF) | (((ecx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = edx; fl_b = 0x20;
                self.m.w8(edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(4), ((ecx & 0xFF)) as u8);
                if fl_a >= fl_b { pc = 0x5DBC7E; continue; }
                pc = 0x5DBC59;
                continue;
            }
            0x5DBC59 => {
                fl_a = (((self.m.r8(ebp.wrapping_add(0xF)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x5DBC6D; continue; }
                pc = 0x5DBC5F;
                continue;
            }
            0x5DBC5F => {
                ecx = edx;
                ebx = 0x80000000;
                ebx = (ebx >> ((ecx & 0xFF) & 31));
                fl_a = ebx; fl_b = 0;
                ecx = self.m.r32(ebp.wrapping_add(8));
                { let v = (self.m.r32(ecx) | ebx); self.m.w32(ecx, v); }
                fl_a = self.m.r32(ecx); fl_b = 0;
                pc = 0x5DBC6D;
                continue;
            }
            0x5DBC6D => {
                ebx = 0x80000000;
                ecx = edx;
                ebx = (ebx >> ((ecx & 0xFF) & 31));
                fl_a = ebx; fl_b = 0;
                eax = eax.wrapping_add(edi.wrapping_mul(4)).wrapping_add(0x44);
                { let v = (self.m.r32(eax) | ebx); self.m.w32(eax, v); }
                fl_a = self.m.r32(eax); fl_b = 0;
                pc = 0x5DBCA7;
                continue;
            }
            0x5DBC7E => {
                fl_a = (((self.m.r8(ebp.wrapping_add(0xF)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x5DBC94; continue; }
                pc = 0x5DBC84;
                continue;
            }
            0x5DBC84 => {
                ecx = edx.wrapping_sub(0x20);
                ebx = 0x80000000;
                ebx = (ebx >> ((ecx & 0xFF) & 31));
                fl_a = ebx; fl_b = 0;
                ecx = self.m.r32(ebp.wrapping_add(8));
                { let v = (self.m.r32(ecx.wrapping_add(4)) | ebx); self.m.w32(ecx.wrapping_add(4), v); }
                fl_a = self.m.r32(ecx.wrapping_add(4)); fl_b = 0;
                pc = 0x5DBC94;
                continue;
            }
            0x5DBC94 => {
                ecx = edx.wrapping_sub(0x20);
                edx = 0x80000000;
                edx = (edx >> ((ecx & 0xFF) & 31));
                fl_a = edx; fl_b = 0;
                eax = eax.wrapping_add(edi.wrapping_mul(4)).wrapping_add(0xC4);
                { let v = (self.m.r32(eax) | edx); self.m.w32(eax, v); }
                fl_a = self.m.r32(eax); fl_b = 0;
                pc = 0x5DBCA7;
                continue;
            }
            0x5DBCA7 => {
                eax = self.m.r32(ebp.wrapping_sub(4));
                self.m.w32(esi, (eax));
                self.m.w32(eax.wrapping_add(esi.wrapping_mul(1)).wrapping_sub(4), (eax));
                eax = self.m.r32(ebp.wrapping_sub(0x10));
                { let v = (self.m.r32(eax).wrapping_sub(1)); self.m.w32(eax, v); }
                fl_a = self.m.r32(eax); fl_b = 0;
                if fl_a != 0 { pc = 0x5DBDAE; continue; }
                pc = 0x5DBCBB;
                continue;
            }
            0x5DBCBB => {
                eax = self.m.r32(0x6B219C);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5DBDA0; continue; }
                pc = 0x5DBCC8;
                continue;
            }
            0x5DBCC8 => {
                ecx = self.m.r32(0x8C3124);
                esi = self.m.r32(0x61A25C);
                { let v = 0x4000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = ((ecx as u64) >> (32 - 15)) as u32 & 1;
                ecx = ecx.wrapping_shl(0xF & 31);
                fl_a = ecx; fl_b = 0;
                let addo = self.m.r32(eax.wrapping_add(0xC));
                ecx = ecx.wrapping_add(self.m.r32(eax.wrapping_add(0xC)));
                fl_a = ecx; fl_b = addo;
                ebx = 0x8000;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DBCE8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5DBCE8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DBA9F, 0x5DBCE8);
                ecx = self.m.r32(0x8C3124);
                eax = self.m.r32(0x6B219C);
                edx = 0x80000000;
                edx = (edx >> ((ecx & 0xFF) & 31));
                fl_a = edx; fl_b = 0;
                { let v = (self.m.r32(eax.wrapping_add(8)) | edx); self.m.w32(eax.wrapping_add(8), v); }
                fl_a = self.m.r32(eax.wrapping_add(8)); fl_b = 0;
                eax = self.m.r32(0x6B219C);
                eax = self.m.r32(eax.wrapping_add(0x10));
                ecx = self.m.r32(0x8C3124);
                { let v = (self.m.r32(eax.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0xC4)) & 0); self.m.w32(eax.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0xC4), v); }
                fl_a = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0xC4)); fl_b = 0;
                eax = self.m.r32(0x6B219C);
                eax = self.m.r32(eax.wrapping_add(0x10));
                { let v = ((self.m.r8(eax.wrapping_add(0x43)) as u32).wrapping_sub(1)) as u8; self.m.w8(eax.wrapping_add(0x43), v); }
                fl_a = (((self.m.r8(eax.wrapping_add(0x43)) as u32)) & 0xFF); fl_b = 0;
                eax = self.m.r32(0x6B219C);
                ecx = self.m.r32(eax.wrapping_add(0x10));
                fl_a = (((self.m.r8(ecx.wrapping_add(0x43)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x5DBD35; continue; }
                pc = 0x5DBD2C;
                continue;
            }
            0x5DBD2C => {
                { let v = (self.m.r32(eax.wrapping_add(4)) & 0xFFFFFFFE); self.m.w32(eax.wrapping_add(4), v); }
                fl_a = self.m.r32(eax.wrapping_add(4)); fl_b = 0;
                eax = self.m.r32(0x6B219C);
                pc = 0x5DBD35;
                continue;
            }
            0x5DBD35 => {
                fl_a = self.m.r32(eax.wrapping_add(8)); fl_b = 0xFFFFFFFF;
                if fl_a != fl_b { pc = 0x5DBDA0; continue; }
                pc = 0x5DBD3B;
                continue;
            }
            0x5DBD3B => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(eax.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DBD43);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5DBD43); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DBA9F, 0x5DBD43);
                eax = self.m.r32(0x6B219C);
                { let v = self.m.r32(eax.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(0x6B2198); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A21C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DBD59);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5DBD59); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DBA9F, 0x5DBD59);
                ecx = self.m.r32(0x8C3110);
                eax = self.m.r32(0x6B219C);
                ecx = ecx.wrapping_mul(0x14);
                edx = self.m.r32(0x8C3114);
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                ecx = ecx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(0x14);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax.wrapping_add(0x14);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DBD7E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d3f30(&mut r) { self.gen_bt.push(0x5DBD7E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DBA9F, 0x5DBD7E);
                eax = self.m.r32(ebp.wrapping_add(8));
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                { let v = (self.m.r32(0x8C3110).wrapping_sub(1)); self.m.w32(0x8C3110, v); }
                fl_a = self.m.r32(0x8C3110); fl_b = 0;
                fl_a = eax; fl_b = self.m.r32(0x6B219C);
                if fl_a <= fl_b { pc = 0x5DBD96; continue; }
                pc = 0x5DBD92;
                continue;
            }
            0x5DBD92 => {
                fl_a = self.m.r32(ebp.wrapping_add(8)); fl_b = 0x14;
                { let v = (self.m.r32(ebp.wrapping_add(8)).wrapping_sub(0x14)); self.m.w32(ebp.wrapping_add(8), v); }
                pc = 0x5DBD96;
                continue;
            }
            0x5DBD96 => {
                eax = self.m.r32(0x8C3114);
                self.m.w32(0x8C311C, (eax));
                pc = 0x5DBDA0;
                continue;
            }
            0x5DBDA0 => {
                eax = self.m.r32(ebp.wrapping_add(8));
                self.m.w32(0x6B219C, (eax));
                self.m.w32(0x8C3124, (edi));
                pc = 0x5DBDAE;
                continue;
            }
            0x5DBDAE => {
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5DBDAF;
                continue;
            }
            0x5DBDAF => {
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

    /// WA 0x5dbdb3 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5dbdb3(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5DBDB3, 0);
        let mut pc = 0x5DBDB3u32;
        loop {
            match pc {
            0x5DBDB3 => {
                eax = self.m.r32(0x8C3120);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(0x8C3110);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi; fl_b = eax;
                if fl_a != fl_b { pc = 0x5DBDFA; continue; }
                pc = 0x5DBDC6;
                continue;
            }
            0x5DBDC6 => {
                let addo = 0x10;
                eax = eax.wrapping_add(0x10);
                fl_a = eax; fl_b = addo;
                eax = eax.wrapping_mul(0x14);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(0x8C3114); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(0x6B2198); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A214);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DBDE0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5DBDE0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DBDB3, 0x5DBDE0);
                fl_a = eax; fl_b = edi;
                if fl_a != fl_b { pc = 0x5DBDE8; continue; }
                pc = 0x5DBDE4;
                continue;
            }
            0x5DBDE4 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5DBE60;
                continue;
            }
            0x5DBDE8 => {
                let addo = 0x10;
                { let v = (self.m.r32(0x8C3120).wrapping_add(0x10)); self.m.w32(0x8C3120, v); }
                fl_a = self.m.r32(0x8C3120); fl_b = addo;
                esi = self.m.r32(0x8C3110);
                self.m.w32(0x8C3114, (eax));
                pc = 0x5DBDFA;
                continue;
            }
            0x5DBDFA => {
                esi = esi.wrapping_mul(0x14);
                let addo = self.m.r32(0x8C3114);
                esi = esi.wrapping_add(self.m.r32(0x8C3114));
                fl_a = esi; fl_b = addo;
                { let v = 0x41C4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(0x6B2198); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A218);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DBE16);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5DBE16); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DBDB3, 0x5DBE16);
                fl_a = eax; fl_b = edi;
                self.m.w32(esi.wrapping_add(0x10), (eax));
                if fl_a == fl_b { pc = 0x5DBDE4; continue; }
                pc = 0x5DBE1D;
                continue;
            }
            0x5DBE1D => {
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x2000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x100000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A220);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DBE30);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5DBE30); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DBDB3, 0x5DBE30);
                fl_a = eax; fl_b = edi;
                self.m.w32(esi.wrapping_add(0xC), (eax));
                if fl_a != fl_b { pc = 0x5DBE49; continue; }
                pc = 0x5DBE37;
                continue;
            }
            0x5DBE37 => {
                { let v = self.m.r32(esi.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(0x6B2198); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A21C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DBE47);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5DBE47); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DBDB3, 0x5DBE47);
                pc = 0x5DBDE4;
                continue;
            }
            0x5DBE49 => {
                { let v = (self.m.r32(esi.wrapping_add(8)) | 0xFFFFFFFF); self.m.w32(esi.wrapping_add(8), v); }
                fl_a = self.m.r32(esi.wrapping_add(8)); fl_b = 0;
                self.m.w32(esi, (edi));
                self.m.w32(esi.wrapping_add(4), (edi));
                { let v = (self.m.r32(0x8C3110).wrapping_add(1)); self.m.w32(0x8C3110, v); }
                fl_a = self.m.r32(0x8C3110); fl_b = 0;
                eax = self.m.r32(esi.wrapping_add(0x10));
                { let v = (self.m.r32(eax) | 0xFFFFFFFF); self.m.w32(eax, v); }
                fl_a = self.m.r32(eax); fl_b = 0;
                eax = esi;
                pc = 0x5DBE60;
                continue;
            }
            0x5DBE60 => {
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

    /// WA 0x5dbe63 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5dbe63(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5DBE63, 0);
        let mut pc = 0x5DBE63u32;
        loop {
            match pc {
            0x5DBE63 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(ebp.wrapping_add(8));
                eax = self.m.r32(ecx.wrapping_add(8));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ecx.wrapping_add(0x10));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5DBE7B;
                continue;
            }
            0x5DBE78 => {
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = 0;
                pc = 0x5DBE7B;
                continue;
            }
            0x5DBE7B => {
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x5DBE78; continue; }
                pc = 0x5DBE7F;
                continue;
            }
            0x5DBE7F => {
                eax = ebx;
                eax = eax.wrapping_mul(0x204);
                eax = eax.wrapping_add(esi.wrapping_mul(1)).wrapping_add(0x144);
                { let v = 0x3F; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_sub(8), (eax));
                edx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5DBE94;
                continue;
            }
            0x5DBE94 => {
                self.m.w32(eax.wrapping_add(8), (eax));
                self.m.w32(eax.wrapping_add(4), (eax));
                let addo = 8;
                eax = eax.wrapping_add(8);
                fl_a = eax; fl_b = addo;
                edx = edx.wrapping_sub(1);
                fl_a = edx; fl_b = 0;
                if fl_a != 0 { pc = 0x5DBE94; continue; }
                pc = 0x5DBEA0;
                continue;
            }
            0x5DBEA0 => {
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ebx;
                { let v = 0x1000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = ((edi as u64) >> (32 - 15)) as u32 & 1;
                edi = edi.wrapping_shl(0xF & 31);
                fl_a = edi; fl_b = 0;
                let addo = self.m.r32(ecx.wrapping_add(0xC));
                edi = edi.wrapping_add(self.m.r32(ecx.wrapping_add(0xC)));
                fl_a = edi; fl_b = addo;
                { let v = 0x8000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A220);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DBEBB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5DBEBB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DBE63, 0x5DBEBB);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5DBEC7; continue; }
                pc = 0x5DBEBF;
                continue;
            }
            0x5DBEBF => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x5DBF64;
                continue;
            }
            0x5DBEC7 => {
                edx = edi.wrapping_add(0x7000);
                fl_a = edi; fl_b = edx;
                self.m.w32(ebp.wrapping_sub(4), (edx));
                if fl_a > fl_b { pc = 0x5DBF17; continue; }
                pc = 0x5DBED4;
                continue;
            }
            0x5DBED4 => {
                ecx = edx;
                fl_a = ecx; fl_b = edi;
                ecx = ecx.wrapping_sub(edi);
                fl_c = (ecx >> (12 - 1)) & 1;
                ecx = (ecx >> (0xC & 31));
                fl_a = ecx; fl_b = 0;
                eax = edi.wrapping_add(0x10);
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = 0;
                pc = 0x5DBEDF;
                continue;
            }
            0x5DBEDF => {
                { let v = (self.m.r32(eax.wrapping_sub(8)) | 0xFFFFFFFF); self.m.w32(eax.wrapping_sub(8), v); }
                fl_a = self.m.r32(eax.wrapping_sub(8)); fl_b = 0;
                { let v = (self.m.r32(eax.wrapping_add(0xFEC)) | 0xFFFFFFFF); self.m.w32(eax.wrapping_add(0xFEC), v); }
                fl_a = self.m.r32(eax.wrapping_add(0xFEC)); fl_b = 0;
                edx = eax.wrapping_add(0xFFC);
                self.m.w32(eax, (edx));
                edx = eax.wrapping_sub(0x1004);
                self.m.w32(eax.wrapping_sub(4), (0xFF0));
                self.m.w32(eax.wrapping_add(4), (edx));
                self.m.w32(eax.wrapping_add(0xFE8), (0xFF0));
                let addo = 0x1000;
                eax = eax.wrapping_add(0x1000);
                fl_a = eax; fl_b = addo;
                ecx = ecx.wrapping_sub(1);
                fl_a = ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x5DBEDF; continue; }
                pc = 0x5DBF14;
                continue;
            }
            0x5DBF14 => {
                edx = self.m.r32(ebp.wrapping_sub(4));
                pc = 0x5DBF17;
                continue;
            }
            0x5DBF17 => {
                eax = self.m.r32(ebp.wrapping_sub(8));
                let addo = 0x1F8;
                eax = eax.wrapping_add(0x1F8);
                fl_a = eax; fl_b = addo;
                ecx = edi.wrapping_add(0xC);
                self.m.w32(eax.wrapping_add(4), (ecx));
                self.m.w32(ecx.wrapping_add(8), (eax));
                ecx = edx.wrapping_add(0xC);
                self.m.w32(eax.wrapping_add(8), (ecx));
                self.m.w32(ecx.wrapping_add(4), (eax));
                { let v = (self.m.r32(esi.wrapping_add(ebx.wrapping_mul(4)).wrapping_add(0x44)) & 0); self.m.w32(esi.wrapping_add(ebx.wrapping_mul(4)).wrapping_add(0x44), v); }
                fl_a = self.m.r32(esi.wrapping_add(ebx.wrapping_mul(4)).wrapping_add(0x44)); fl_b = 0;
                edi = 0;
                fl_a = 0; fl_b = 0;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = 0;
                self.m.w32(esi.wrapping_add(ebx.wrapping_mul(4)).wrapping_add(0xC4), (edi));
                eax = (eax & !0xFF) | (((self.m.r8(esi.wrapping_add(0x43)) as u32)) & 0xFF);
                ecx = (ecx & !0xFF) | (((eax & 0xFF)) & 0xFF);
                ecx = (ecx & !0xFF) | (((ecx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                eax = self.m.r32(ebp.wrapping_add(8));
                self.m.w8(esi.wrapping_add(0x43), ((ecx & 0xFF)) as u8);
                if fl_a != 0 { pc = 0x5DBF54; continue; }
                pc = 0x5DBF51;
                continue;
            }
            0x5DBF51 => {
                { let v = (self.m.r32(eax.wrapping_add(4)) | edi); self.m.w32(eax.wrapping_add(4), v); }
                fl_a = self.m.r32(eax.wrapping_add(4)); fl_b = 0;
                pc = 0x5DBF54;
                continue;
            }
            0x5DBF54 => {
                edx = 0x80000000;
                ecx = ebx;
                edx = (edx >> ((ecx & 0xFF) & 31));
                fl_a = edx; fl_b = 0;
                edx = !edx;
                { let v = (self.m.r32(eax.wrapping_add(8)) & edx); self.m.w32(eax.wrapping_add(8), v); }
                fl_a = self.m.r32(eax.wrapping_add(8)); fl_b = 0;
                eax = ebx;
                pc = 0x5DBF64;
                continue;
            }
            0x5DBF64 => {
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

    /// WA 0x5dbf69 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5dbf69(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5DBF69, 0);
        let mut pc = 0x5DBF69u32;
        loop {
            match pc {
            0x5DBF69 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                fl_a = esp; fl_b = 0xC;
                esp = esp.wrapping_sub(0xC);
                ecx = self.m.r32(ebp.wrapping_add(8));
                eax = self.m.r32(ecx.wrapping_add(0x10));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ebp.wrapping_add(0x10));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(ebp.wrapping_add(0xC));
                edx = edi;
                fl_a = edx; fl_b = self.m.r32(ecx.wrapping_add(0xC));
                edx = edx.wrapping_sub(self.m.r32(ecx.wrapping_add(0xC)));
                let addo = 0x17;
                esi = esi.wrapping_add(0x17);
                fl_a = esi; fl_b = addo;
                fl_c = (edx >> (15 - 1)) & 1;
                edx = (edx >> (0xF & 31));
                fl_a = edx; fl_b = 0;
                ecx = edx;
                ecx = ecx.wrapping_mul(0x204);
                ecx = ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x144);
                self.m.w32(ebp.wrapping_sub(0xC), (ecx));
                ecx = self.m.r32(edi.wrapping_sub(4));
                esi = esi & 0xFFFFFFF0;
                fl_a = esi; fl_b = 0;
                ecx = ecx.wrapping_sub(1);
                fl_a = ecx; fl_b = 0;
                fl_a = esi; fl_b = ecx;
                edi = ecx.wrapping_add(edi.wrapping_mul(1)).wrapping_sub(4);
                ebx = self.m.r32(edi);
                self.m.w32(ebp.wrapping_add(0x10), (ecx));
                self.m.w32(ebp.wrapping_sub(4), (ebx));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5DC10B; continue; }
                pc = 0x5DBFB6;
                continue;
            }
            0x5DBFB6 => {
                fl_a = (((ebx & 0xFF) & 1) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5DC104; continue; }
                pc = 0x5DBFBF;
                continue;
            }
            0x5DBFBF => {
                let addo = ecx;
                ebx = ebx.wrapping_add(ecx);
                fl_a = ebx; fl_b = addo;
                fl_a = esi; fl_b = ebx;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5DC104; continue; }
                pc = 0x5DBFC9;
                continue;
            }
            0x5DBFC9 => {
                ecx = self.m.r32(ebp.wrapping_sub(4));
                fl_c = (((ecx as i32) >> (4 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (4 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                ecx = ecx.wrapping_sub(1);
                fl_a = ecx; fl_b = 0;
                fl_a = ecx; fl_b = 0x3F;
                self.m.w32(ebp.wrapping_sub(8), (ecx));
                if fl_a <= fl_b { pc = 0x5DBFDE; continue; }
                pc = 0x5DBFD8;
                continue;
            }
            0x5DBFD8 => {
                { let v = 0x3F; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ebp.wrapping_sub(8), (ecx));
                pc = 0x5DBFDE;
                continue;
            }
            0x5DBFDE => {
                ebx = self.m.r32(edi.wrapping_add(4));
                fl_a = ebx; fl_b = self.m.r32(edi.wrapping_add(8));
                if fl_a != fl_b { pc = 0x5DC029; continue; }
                pc = 0x5DBFE6;
                continue;
            }
            0x5DBFE6 => {
                fl_a = ecx; fl_b = 0x20;
                ebx = 0x80000000;
                if fl_a >= fl_b { pc = 0x5DC00A; continue; }
                pc = 0x5DBFF0;
                continue;
            }
            0x5DBFF0 => {
                ebx = (ebx >> ((ecx & 0xFF) & 31));
                fl_a = ebx; fl_b = 0;
                ecx = self.m.r32(ebp.wrapping_sub(8));
                ecx = ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(4);
                ebx = !ebx;
                { let v = (self.m.r32(eax.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x44)) & ebx); self.m.w32(eax.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x44), v); }
                fl_a = self.m.r32(eax.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x44)); fl_b = 0;
                { let v = ((self.m.r8(ecx) as u32).wrapping_sub(1)) as u8; self.m.w8(ecx, v); }
                fl_a = (((self.m.r8(ecx) as u32)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5DC029; continue; }
                pc = 0x5DC003;
                continue;
            }
            0x5DC003 => {
                ecx = self.m.r32(ebp.wrapping_add(8));
                { let v = (self.m.r32(ecx) & ebx); self.m.w32(ecx, v); }
                fl_a = self.m.r32(ecx); fl_b = 0;
                pc = 0x5DC029;
                continue;
            }
            0x5DC00A => {
                let addo = 0xFFFFFFE0;
                ecx = ecx.wrapping_add(0xFFFFFFE0);
                fl_a = ecx; fl_b = addo;
                ebx = (ebx >> ((ecx & 0xFF) & 31));
                fl_a = ebx; fl_b = 0;
                ecx = self.m.r32(ebp.wrapping_sub(8));
                ecx = ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(4);
                ebx = !ebx;
                { let v = (self.m.r32(eax.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0xC4)) & ebx); self.m.w32(eax.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0xC4), v); }
                fl_a = self.m.r32(eax.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0xC4)); fl_b = 0;
                { let v = ((self.m.r8(ecx) as u32).wrapping_sub(1)) as u8; self.m.w8(ecx, v); }
                fl_a = (((self.m.r8(ecx) as u32)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5DC029; continue; }
                pc = 0x5DC023;
                continue;
            }
            0x5DC023 => {
                ecx = self.m.r32(ebp.wrapping_add(8));
                { let v = (self.m.r32(ecx.wrapping_add(4)) & ebx); self.m.w32(ecx.wrapping_add(4), v); }
                fl_a = self.m.r32(ecx.wrapping_add(4)); fl_b = 0;
                pc = 0x5DC029;
                continue;
            }
            0x5DC029 => {
                ecx = self.m.r32(edi.wrapping_add(8));
                ebx = self.m.r32(edi.wrapping_add(4));
                self.m.w32(ecx.wrapping_add(4), (ebx));
                ecx = self.m.r32(edi.wrapping_add(4));
                edi = self.m.r32(edi.wrapping_add(8));
                self.m.w32(ecx.wrapping_add(8), (edi));
                ecx = self.m.r32(ebp.wrapping_add(0x10));
                fl_a = ecx; fl_b = esi;
                ecx = ecx.wrapping_sub(esi);
                let addo = ecx;
                { let v = (self.m.r32(ebp.wrapping_sub(4)).wrapping_add(ecx)); self.m.w32(ebp.wrapping_sub(4), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = addo;
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5DC0F2; continue; }
                pc = 0x5DC04D;
                continue;
            }
            0x5DC04D => {
                edi = self.m.r32(ebp.wrapping_sub(4));
                ecx = self.m.r32(ebp.wrapping_add(0xC));
                fl_c = (((edi as i32) >> (4 - 1)) as u32) & 1;
                edi = (((edi as i32) >> (4 & 31)) as u32);
                fl_a = edi; fl_b = 0;
                edi = edi.wrapping_sub(1);
                fl_a = edi; fl_b = 0;
                fl_a = edi; fl_b = 0x3F;
                ecx = ecx.wrapping_add(esi.wrapping_mul(1)).wrapping_sub(4);
                if fl_a <= fl_b { pc = 0x5DC063; continue; }
                pc = 0x5DC060;
                continue;
            }
            0x5DC060 => {
                { let v = 0x3F; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5DC063;
                continue;
            }
            0x5DC063 => {
                ebx = self.m.r32(ebp.wrapping_sub(0xC));
                ebx = ebx.wrapping_add(edi.wrapping_mul(8));
                self.m.w32(ebp.wrapping_add(0x10), (ebx));
                ebx = self.m.r32(ebx.wrapping_add(4));
                self.m.w32(ecx.wrapping_add(4), (ebx));
                ebx = self.m.r32(ebp.wrapping_add(0x10));
                self.m.w32(ecx.wrapping_add(8), (ebx));
                self.m.w32(ebx.wrapping_add(4), (ecx));
                ebx = self.m.r32(ecx.wrapping_add(4));
                self.m.w32(ebx.wrapping_add(8), (ecx));
                ebx = self.m.r32(ecx.wrapping_add(4));
                fl_a = ebx; fl_b = self.m.r32(ecx.wrapping_add(8));
                if fl_a != fl_b { pc = 0x5DC0E0; continue; }
                pc = 0x5DC089;
                continue;
            }
            0x5DC089 => {
                ecx = (ecx & !0xFF) | (((self.m.r8(edi.wrapping_add(eax.wrapping_mul(1)).wrapping_add(4)) as u32)) & 0xFF);
                self.m.w8(ebp.wrapping_add(0x13), ((ecx & 0xFF)) as u8);
                ecx = (ecx & !0xFF) | (((ecx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = edi; fl_b = 0x20;
                self.m.w8(edi.wrapping_add(eax.wrapping_mul(1)).wrapping_add(4), ((ecx & 0xFF)) as u8);
                if fl_a >= fl_b { pc = 0x5DC0B7; continue; }
                pc = 0x5DC09B;
                continue;
            }
            0x5DC09B => {
                fl_a = (((self.m.r8(ebp.wrapping_add(0x13)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x5DC0AF; continue; }
                pc = 0x5DC0A1;
                continue;
            }
            0x5DC0A1 => {
                ecx = edi;
                ebx = 0x80000000;
                ebx = (ebx >> ((ecx & 0xFF) & 31));
                fl_a = ebx; fl_b = 0;
                ecx = self.m.r32(ebp.wrapping_add(8));
                { let v = (self.m.r32(ecx) | ebx); self.m.w32(ecx, v); }
                fl_a = self.m.r32(ecx); fl_b = 0;
                pc = 0x5DC0AF;
                continue;
            }
            0x5DC0AF => {
                eax = eax.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x44);
                ecx = edi;
                pc = 0x5DC0D7;
                continue;
            }
            0x5DC0B7 => {
                fl_a = (((self.m.r8(ebp.wrapping_add(0x13)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x5DC0CD; continue; }
                pc = 0x5DC0BD;
                continue;
            }
            0x5DC0BD => {
                ecx = edi.wrapping_sub(0x20);
                ebx = 0x80000000;
                ebx = (ebx >> ((ecx & 0xFF) & 31));
                fl_a = ebx; fl_b = 0;
                ecx = self.m.r32(ebp.wrapping_add(8));
                { let v = (self.m.r32(ecx.wrapping_add(4)) | ebx); self.m.w32(ecx.wrapping_add(4), v); }
                fl_a = self.m.r32(ecx.wrapping_add(4)); fl_b = 0;
                pc = 0x5DC0CD;
                continue;
            }
            0x5DC0CD => {
                eax = eax.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0xC4);
                ecx = edi.wrapping_sub(0x20);
                pc = 0x5DC0D7;
                continue;
            }
            0x5DC0D7 => {
                edx = 0x80000000;
                edx = (edx >> ((ecx & 0xFF) & 31));
                fl_a = edx; fl_b = 0;
                { let v = (self.m.r32(eax) | edx); self.m.w32(eax, v); }
                fl_a = self.m.r32(eax); fl_b = 0;
                pc = 0x5DC0E0;
                continue;
            }
            0x5DC0E0 => {
                edx = self.m.r32(ebp.wrapping_add(0xC));
                ecx = self.m.r32(ebp.wrapping_sub(4));
                eax = edx.wrapping_add(esi.wrapping_mul(1)).wrapping_sub(4);
                self.m.w32(eax, (ecx));
                self.m.w32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(4), (ecx));
                pc = 0x5DC0F5;
                continue;
            }
            0x5DC0F2 => {
                edx = self.m.r32(ebp.wrapping_add(0xC));
                pc = 0x5DC0F5;
                continue;
            }
            0x5DC0F5 => {
                eax = esi.wrapping_add(1);
                self.m.w32(edx.wrapping_sub(4), (eax));
                self.m.w32(edx.wrapping_add(esi.wrapping_mul(1)).wrapping_sub(8), (eax));
                pc = 0x5DC240;
                continue;
            }
            0x5DC104 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5DC243;
                continue;
            }
            0x5DC10B => {
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5DC240; continue; }
                pc = 0x5DC111;
                continue;
            }
            0x5DC111 => {
                ebx = self.m.r32(ebp.wrapping_add(0xC));
                fl_a = self.m.r32(ebp.wrapping_add(0x10)); fl_b = esi;
                { let v = (self.m.r32(ebp.wrapping_add(0x10)).wrapping_sub(esi)); self.m.w32(ebp.wrapping_add(0x10), v); }
                ecx = esi.wrapping_add(1);
                self.m.w32(ebx.wrapping_sub(4), (ecx));
                ebx = ebx.wrapping_add(esi.wrapping_mul(1)).wrapping_sub(4);
                esi = self.m.r32(ebp.wrapping_add(0x10));
                fl_c = (((esi as i32) >> (4 - 1)) as u32) & 1;
                esi = (((esi as i32) >> (4 & 31)) as u32);
                fl_a = esi; fl_b = 0;
                esi = esi.wrapping_sub(1);
                fl_a = esi; fl_b = 0;
                fl_a = esi; fl_b = 0x3F;
                self.m.w32(ebp.wrapping_add(0xC), (ebx));
                self.m.w32(ebx.wrapping_sub(4), (ecx));
                if fl_a <= fl_b { pc = 0x5DC136; continue; }
                pc = 0x5DC133;
                continue;
            }
            0x5DC133 => {
                { let v = 0x3F; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5DC136;
                continue;
            }
            0x5DC136 => {
                fl_a = (((self.m.r8(ebp.wrapping_sub(4)) as u32) & 1) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5DC1C0; continue; }
                pc = 0x5DC140;
                continue;
            }
            0x5DC140 => {
                esi = self.m.r32(ebp.wrapping_sub(4));
                fl_c = (((esi as i32) >> (4 - 1)) as u32) & 1;
                esi = (((esi as i32) >> (4 & 31)) as u32);
                fl_a = esi; fl_b = 0;
                esi = esi.wrapping_sub(1);
                fl_a = esi; fl_b = 0;
                fl_a = esi; fl_b = 0x3F;
                if fl_a <= fl_b { pc = 0x5DC14F; continue; }
                pc = 0x5DC14C;
                continue;
            }
            0x5DC14C => {
                { let v = 0x3F; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5DC14F;
                continue;
            }
            0x5DC14F => {
                ecx = self.m.r32(edi.wrapping_add(4));
                fl_a = ecx; fl_b = self.m.r32(edi.wrapping_add(8));
                if fl_a != fl_b { pc = 0x5DC199; continue; }
                pc = 0x5DC157;
                continue;
            }
            0x5DC157 => {
                fl_a = esi; fl_b = 0x20;
                ebx = 0x80000000;
                if fl_a >= fl_b { pc = 0x5DC17A; continue; }
                pc = 0x5DC161;
                continue;
            }
            0x5DC161 => {
                ecx = esi;
                ebx = (ebx >> ((ecx & 0xFF) & 31));
                fl_a = ebx; fl_b = 0;
                esi = esi.wrapping_add(eax.wrapping_mul(1)).wrapping_add(4);
                ebx = !ebx;
                { let v = (self.m.r32(eax.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x44)) & ebx); self.m.w32(eax.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x44), v); }
                fl_a = self.m.r32(eax.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x44)); fl_b = 0;
                { let v = ((self.m.r8(esi) as u32).wrapping_sub(1)) as u8; self.m.w8(esi, v); }
                fl_a = (((self.m.r8(esi) as u32)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5DC196; continue; }
                pc = 0x5DC173;
                continue;
            }
            0x5DC173 => {
                ecx = self.m.r32(ebp.wrapping_add(8));
                { let v = (self.m.r32(ecx) & ebx); self.m.w32(ecx, v); }
                fl_a = self.m.r32(ecx); fl_b = 0;
                pc = 0x5DC196;
                continue;
            }
            0x5DC17A => {
                ecx = esi.wrapping_sub(0x20);
                ebx = (ebx >> ((ecx & 0xFF) & 31));
                fl_a = ebx; fl_b = 0;
                ecx = esi.wrapping_add(eax.wrapping_mul(1)).wrapping_add(4);
                ebx = !ebx;
                { let v = (self.m.r32(eax.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0xC4)) & ebx); self.m.w32(eax.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0xC4), v); }
                fl_a = self.m.r32(eax.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0xC4)); fl_b = 0;
                { let v = ((self.m.r8(ecx) as u32).wrapping_sub(1)) as u8; self.m.w8(ecx, v); }
                fl_a = (((self.m.r8(ecx) as u32)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5DC196; continue; }
                pc = 0x5DC190;
                continue;
            }
            0x5DC190 => {
                ecx = self.m.r32(ebp.wrapping_add(8));
                { let v = (self.m.r32(ecx.wrapping_add(4)) & ebx); self.m.w32(ecx.wrapping_add(4), v); }
                fl_a = self.m.r32(ecx.wrapping_add(4)); fl_b = 0;
                pc = 0x5DC196;
                continue;
            }
            0x5DC196 => {
                ebx = self.m.r32(ebp.wrapping_add(0xC));
                pc = 0x5DC199;
                continue;
            }
            0x5DC199 => {
                ecx = self.m.r32(edi.wrapping_add(8));
                esi = self.m.r32(edi.wrapping_add(4));
                self.m.w32(ecx.wrapping_add(4), (esi));
                esi = self.m.r32(edi.wrapping_add(8));
                ecx = self.m.r32(edi.wrapping_add(4));
                self.m.w32(ecx.wrapping_add(8), (esi));
                esi = self.m.r32(ebp.wrapping_add(0x10));
                let addo = self.m.r32(ebp.wrapping_sub(4));
                esi = esi.wrapping_add(self.m.r32(ebp.wrapping_sub(4)));
                fl_a = esi; fl_b = addo;
                self.m.w32(ebp.wrapping_add(0x10), (esi));
                fl_c = (((esi as i32) >> (4 - 1)) as u32) & 1;
                esi = (((esi as i32) >> (4 & 31)) as u32);
                fl_a = esi; fl_b = 0;
                esi = esi.wrapping_sub(1);
                fl_a = esi; fl_b = 0;
                fl_a = esi; fl_b = 0x3F;
                if fl_a <= fl_b { pc = 0x5DC1C0; continue; }
                pc = 0x5DC1BD;
                continue;
            }
            0x5DC1BD => {
                { let v = 0x3F; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5DC1C0;
                continue;
            }
            0x5DC1C0 => {
                ecx = self.m.r32(ebp.wrapping_sub(0xC));
                ecx = ecx.wrapping_add(esi.wrapping_mul(8));
                edi = self.m.r32(ecx.wrapping_add(4));
                self.m.w32(ebx.wrapping_add(8), (ecx));
                self.m.w32(ebx.wrapping_add(4), (edi));
                self.m.w32(ecx.wrapping_add(4), (ebx));
                ecx = self.m.r32(ebx.wrapping_add(4));
                self.m.w32(ecx.wrapping_add(8), (ebx));
                ecx = self.m.r32(ebx.wrapping_add(4));
                fl_a = ecx; fl_b = self.m.r32(ebx.wrapping_add(8));
                if fl_a != fl_b { pc = 0x5DC237; continue; }
                pc = 0x5DC1E0;
                continue;
            }
            0x5DC1E0 => {
                ecx = (ecx & !0xFF) | (((self.m.r8(esi.wrapping_add(eax.wrapping_mul(1)).wrapping_add(4)) as u32)) & 0xFF);
                self.m.w8(ebp.wrapping_add(0xF), ((ecx & 0xFF)) as u8);
                ecx = (ecx & !0xFF) | (((ecx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = esi; fl_b = 0x20;
                self.m.w8(esi.wrapping_add(eax.wrapping_mul(1)).wrapping_add(4), ((ecx & 0xFF)) as u8);
                if fl_a >= fl_b { pc = 0x5DC20E; continue; }
                pc = 0x5DC1F2;
                continue;
            }
            0x5DC1F2 => {
                fl_a = (((self.m.r8(ebp.wrapping_add(0xF)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x5DC206; continue; }
                pc = 0x5DC1F8;
                continue;
            }
            0x5DC1F8 => {
                ecx = esi;
                edi = 0x80000000;
                edi = (edi >> ((ecx & 0xFF) & 31));
                fl_a = edi; fl_b = 0;
                ecx = self.m.r32(ebp.wrapping_add(8));
                { let v = (self.m.r32(ecx) | edi); self.m.w32(ecx, v); }
                fl_a = self.m.r32(ecx); fl_b = 0;
                pc = 0x5DC206;
                continue;
            }
            0x5DC206 => {
                eax = eax.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x44);
                ecx = esi;
                pc = 0x5DC22E;
                continue;
            }
            0x5DC20E => {
                fl_a = (((self.m.r8(ebp.wrapping_add(0xF)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x5DC224; continue; }
                pc = 0x5DC214;
                continue;
            }
            0x5DC214 => {
                ecx = esi.wrapping_sub(0x20);
                edi = 0x80000000;
                edi = (edi >> ((ecx & 0xFF) & 31));
                fl_a = edi; fl_b = 0;
                ecx = self.m.r32(ebp.wrapping_add(8));
                { let v = (self.m.r32(ecx.wrapping_add(4)) | edi); self.m.w32(ecx.wrapping_add(4), v); }
                fl_a = self.m.r32(ecx.wrapping_add(4)); fl_b = 0;
                pc = 0x5DC224;
                continue;
            }
            0x5DC224 => {
                eax = eax.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0xC4);
                ecx = esi.wrapping_sub(0x20);
                pc = 0x5DC22E;
                continue;
            }
            0x5DC22E => {
                edx = 0x80000000;
                edx = (edx >> ((ecx & 0xFF) & 31));
                fl_a = edx; fl_b = 0;
                { let v = (self.m.r32(eax) | edx); self.m.w32(eax, v); }
                fl_a = self.m.r32(eax); fl_b = 0;
                pc = 0x5DC237;
                continue;
            }
            0x5DC237 => {
                eax = self.m.r32(ebp.wrapping_add(0x10));
                self.m.w32(ebx, (eax));
                self.m.w32(eax.wrapping_add(ebx.wrapping_mul(1)).wrapping_sub(4), (eax));
                pc = 0x5DC240;
                continue;
            }
            0x5DC240 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                pc = 0x5DC243;
                continue;
            }
            0x5DC243 => {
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

    /// WA 0x5d87a0: the hand-written shim `sh_fgets`, below the caller's stack (it may enter
    /// transliterated code again)
    pub(in crate::wa) fn f_5d87a0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let sp_save = self.gen_sp;
        self.gen_sp = r.esp;
        let res = self.sh_fgets(r);
        self.gen_sp = sp_save;
        res
    }

    /// WA 0x5d956b: the hand-written shim `sh_check_cookie`, below the caller's stack (it may enter
    /// transliterated code again)
    pub(in crate::wa) fn f_5d956b(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let sp_save = self.gen_sp;
        self.gen_sp = r.esp;
        let res = self.sh_check_cookie(r);
        self.gen_sp = sp_save;
        res
    }

    /// WA 0x5d9930: the hand-written shim `sh_memset`, below the caller's stack (it may enter
    /// transliterated code again)
    pub(in crate::wa) fn f_5d9930(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let sp_save = self.gen_sp;
        self.gen_sp = r.esp;
        let res = self.sh_memset(r);
        self.gen_sp = sp_save;
        res
    }

    /// WA 0x5db560: the hand-written shim `sh_ftol`, below the caller's stack (it may enter
    /// transliterated code again)
    pub(in crate::wa) fn f_5db560(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let sp_save = self.gen_sp;
        self.gen_sp = r.esp;
        let res = self.sh_ftol(r);
        self.gen_sp = sp_save;
        res
    }

    /// WA 0x5db650: the hand-written shim `sh_alldiv`, below the caller's stack (it may enter
    /// transliterated code again)
    pub(in crate::wa) fn f_5db650(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let sp_save = self.gen_sp;
        self.gen_sp = r.esp;
        let res = self.sh_alldiv(r);
        self.gen_sp = sp_save;
        res
    }

    /// WA 0x5db86e: the hand-written shim `sh_crt_lock`, below the caller's stack (it may enter
    /// transliterated code again)
    pub(in crate::wa) fn f_5db86e(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let sp_save = self.gen_sp;
        self.gen_sp = r.esp;
        let res = self.sh_crt_lock(r);
        self.gen_sp = sp_save;
        res
    }

    /// WA 0x5db946: the hand-written shim `sh_crt_lock`, below the caller's stack (it may enter
    /// transliterated code again)
    pub(in crate::wa) fn f_5db946(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let sp_save = self.gen_sp;
        self.gen_sp = r.esp;
        let res = self.sh_crt_lock(r);
        self.gen_sp = sp_save;
        res
    }

}
