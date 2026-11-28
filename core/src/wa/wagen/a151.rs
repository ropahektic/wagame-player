//! Part of wagen.rs (generated: do not edit).

use crate::wa::call::Regs;
use crate::wa::{Gap, Wa};

impl Wa {
    /// WA 0x5451f0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5451f0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5451F0, 0);
        let mut pc = 0x5451F0u32;
        loop {
            match pc {
            0x5451F0 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                fl_a = esp; fl_b = 0x414;
                esp = esp.wrapping_sub(0x414);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                eax = self.m.r32(edi.wrapping_add(0x300));
                esi = self.m.r32(eax.wrapping_add(4));
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x5454AE; continue; }
                pc = 0x545212;
                continue;
            }
            0x545212 => {
                fl_a = self.m.r32(ebp.wrapping_add(0xC)); fl_b = 0xC;
                if fl_a != fl_b { pc = 0x545482; continue; }
                pc = 0x54521C;
                continue;
            }
            0x54521C => {
                fl_a = esi; fl_b = 2;
                ecx = self.m.r32(ebp.wrapping_add(0x14));
                edx = (self.m.r8(ecx.wrapping_add(4)) as u32);
                ebx = self.m.r32(ecx);
                self.m.w32(esp.wrapping_add(0x10), (edx));
                if (fl_a as i32) > (fl_b as i32) { pc = 0x545235; continue; }
                pc = 0x54522E;
                continue;
            }
            0x54522E => {
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                self.m.w32(esp.wrapping_add(0x10), (edx));
                pc = 0x545235;
                continue;
            }
            0x545235 => {
                ecx = ecx | 0xFFFFFFFF;
                fl_a = ecx; fl_b = 0;
                fl_a = esi; fl_b = 1;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x545244; continue; }
                pc = 0x54523D;
                continue;
            }
            0x54523D => {
                ecx = 5;
                pc = 0x54525A;
                continue;
            }
            0x545244 => {
                fl_a = esi; fl_b = 3;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x545250; continue; }
                pc = 0x545249;
                continue;
            }
            0x545249 => {
                ecx = 7;
                pc = 0x54525A;
                continue;
            }
            0x545250 => {
                fl_a = esi; fl_b = 4;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x54525A; continue; }
                pc = 0x545255;
                continue;
            }
            0x545255 => {
                ecx = 8;
                pc = 0x54525A;
                continue;
            }
            0x54525A => {
                fl_a = edx; fl_b = ecx;
                if fl_a <= fl_b { pc = 0x545262; continue; }
                pc = 0x54525E;
                continue;
            }
            0x54525E => {
                self.m.w32(esp.wrapping_add(0x10), (ecx));
                pc = 0x545262;
                continue;
            }
            0x545262 => {
                ecx = self.m.r32(esp.wrapping_add(0x10));
                fl_a = ecx; fl_b = 9;
                if fl_a > fl_b { pc = 0x545482; continue; }
                pc = 0x54526F;
                continue;
            }
            0x54526F => {
                pc = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x54565C));
                continue;
            }
            0x545276 => {
                self.m.w32(ebp.wrapping_add(0xC), (0x54));
                pc = 0x545482;
                continue;
            }
            0x545282 => {
                eax = self.m.r32(edi.wrapping_add(0x2C));
                edx = self.m.r32(eax.wrapping_add(0x24));
                eax = (self.m.r8(edx.wrapping_add(0x44C)) as u32);
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 0xFFFFFFFF;
                ebx = ebx.wrapping_add(0xFFFFFFFF);
                fl_a = ebx; fl_b = addo;
                fl_a = ebx; fl_b = eax;
                if fl_a > fl_b { pc = 0x545482; continue; }
                pc = 0x54529D;
                continue;
            }
            0x54529D => {
                let addo = 0x21;
                ecx = ecx.wrapping_add(0x21);
                fl_a = ecx; fl_b = addo;
                self.m.w32(ebp.wrapping_add(0xC), (ecx));
                pc = 0x545482;
                continue;
            }
            0x5452A8 => {
                eax = (eax & !0xFF) | ((4) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = (((ecx & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF).wrapping_sub((ecx & 0xFF))) & 0xFF);
                fl_a = esi; fl_b = 1;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5452CE; continue; }
                pc = 0x5452B1;
                continue;
            }
            0x5452B1 => {
                ecx = self.m.r32(edi.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                self.m.w8(edx.wrapping_add(0xD944), ((eax & 0xFF)) as u8);
                ecx = self.m.r32(edi.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                self.m.w8(edx.wrapping_add(0xD946), ((eax & 0xFF)) as u8);
                pc = 0x545482;
                continue;
            }
            0x5452CE => {
                fl_a = esi; fl_b = 4;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5452D5; continue; }
                pc = 0x5452D3;
                continue;
            }
            0x5452D3 => {
                let addo = ebx;
                ebx = ebx.wrapping_add(ebx);
                fl_a = ebx; fl_b = addo;
                pc = 0x5452D5;
                continue;
            }
            0x5452D5 => {
                fl_a = ebx; fl_b = 0x23AC0;
                if fl_a != fl_b { pc = 0x5452EE; continue; }
                pc = 0x5452DD;
                continue;
            }
            0x5452DD => {
                ecx = self.m.r32(edi.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                self.m.w8(edx.wrapping_add(0xD944), ((eax & 0xFF)) as u8);
                pc = 0x545482;
                continue;
            }
            0x5452EE => {
                fl_a = ebx; fl_b = 0x23AC4;
                if fl_a != fl_b { pc = 0x545307; continue; }
                pc = 0x5452F6;
                continue;
            }
            0x5452F6 => {
                ecx = self.m.r32(edi.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                self.m.w8(edx.wrapping_add(0xD946), ((eax & 0xFF)) as u8);
                pc = 0x545482;
                continue;
            }
            0x545307 => {
                fl_a = ebx; fl_b = 0x1651;
                if fl_a != fl_b { pc = 0x545482; continue; }
                pc = 0x545313;
                continue;
            }
            0x545313 => {
                ecx = self.m.r32(edi.wrapping_add(0x2C));
                ecx = self.m.r32(ecx.wrapping_add(0x20));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(4));
                eax = (((eax & 0xFF) as u8 as i8 as i32) as u32);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x545324);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x545324); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5451F0, 0x545324);
                pc = 0x545482;
                continue;
            }
            0x545329 => {
                fl_a = self.m.r32(eax.wrapping_add(0x14)); fl_b = 0;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x545482; continue; }
                pc = 0x545333;
                continue;
            }
            0x545333 => {
                self.m.w32(eax.wrapping_add(0x14), (0));
                pc = 0x545482;
                continue;
            }
            0x54533F => {
                fl_a = esi; fl_b = 3;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x545373; continue; }
                pc = 0x545344;
                continue;
            }
            0x545344 => {
                { let v = 0x51C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0xFFFFDF48;
                ebx = ebx.wrapping_add(0xFFFFDF48);
                fl_a = ebx; fl_b = addo;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x545355);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d8786(&mut r) { self.gen_bt.push(0x545355); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5451F0, 0x545355);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                fl_a = edx & edx; fl_b = 0;
                if fl_a != 0 { pc = 0x545482; continue; }
                pc = 0x545360;
                continue;
            }
            0x545360 => {
                ecx = self.m.r32(edi.wrapping_add(0x300));
                fl_a = self.m.r32(ecx.wrapping_add(4)); fl_b = 2;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x54536F; continue; }
                pc = 0x54536C;
                continue;
            }
            0x54536C => {
                let addo = 0xFFFFFFFF;
                eax = eax.wrapping_add(0xFFFFFFFF);
                fl_a = eax; fl_b = addo;
                pc = 0x54536F;
                continue;
            }
            0x54536F => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x54537D;
                continue;
            }
            0x545373 => {
                eax = ebx;
                eax = eax & 0xFF;
                fl_a = eax; fl_b = 0;
                ecx = ((ebx >> 8) & 0xFF);
                pc = 0x54537D;
                continue;
            }
            0x54537D => {
                fl_a = eax; fl_b = 6;
                if fl_a >= fl_b { pc = 0x545482; continue; }
                pc = 0x545386;
                continue;
            }
            0x545386 => {
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x5453C1; continue; }
                pc = 0x54538A;
                continue;
            }
            0x54538A => {
                eax = eax.wrapping_mul(0x238);
                let addo = 0x65FC;
                eax = eax.wrapping_add(0x65FC);
                fl_a = eax; fl_b = addo;
                ecx = 0x42;
                edx = edx | 0xFFFFFFFF;
                fl_a = edx; fl_b = 0;
                pc = 0x5453A0;
                continue;
            }
            0x5453A0 => {
                esi = self.m.r32(edi.wrapping_add(0x2C));
                self.m.w32(esi.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x11C), (edx));
                esi = self.m.r32(edi.wrapping_add(0x2C));
                self.m.w32(eax.wrapping_add(esi.wrapping_mul(1)), (0));
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                fl_a = ecx; fl_b = 1;
                ecx = ecx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x5453A0; continue; }
                pc = 0x5453BC;
                continue;
            }
            0x5453BC => {
                pc = 0x545482;
                continue;
            }
            0x5453C1 => {
                edx = ecx.wrapping_sub(1);
                fl_a = edx; fl_b = 0x41;
                if fl_a > fl_b { pc = 0x545482; continue; }
                pc = 0x5453CD;
                continue;
            }
            0x5453CD => {
                eax = eax.wrapping_mul(0x8E);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                ecx = self.m.r32(edi.wrapping_add(0x2C));
                let addo = 1;
                { let v = (self.m.r32(ecx.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x64DC)).wrapping_add(1)); self.m.w32(ecx.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x64DC), v); }
                fl_a = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x64DC)); fl_b = addo;
                edx = self.m.r32(edi.wrapping_add(0x2C));
                ecx = ecx.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x64DC);
                self.m.w32(edx.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x65F8), (0));
                pc = 0x545482;
                continue;
            }
            0x5453FA => {
                fl_a = esi; fl_b = 3;
                eax = ebx;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x54540B; continue; }
                pc = 0x545401;
                continue;
            }
            0x545401 => {
                eax = eax & 0xFF;
                fl_a = eax; fl_b = 0;
                ecx = ((ebx >> 8) & 0xFF);
                pc = 0x545416;
                continue;
            }
            0x54540B => {
                ecx = ebx;
                fl_c = (ecx >> (4 - 1)) & 1;
                ecx = (ecx >> (4 & 31));
                fl_a = ecx; fl_b = 0;
                eax = eax & 0xF;
                fl_a = eax; fl_b = 0;
                ecx = ecx & 0xF;
                fl_a = ecx; fl_b = 0;
                pc = 0x545416;
                continue;
            }
            0x545416 => {
                fl_c = ((ecx as u64) >> (32 - 4)) as u32 & 1;
                ecx = ecx.wrapping_shl(4 & 31);
                fl_a = ecx; fl_b = 0;
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = 2;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x545426);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x545426); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5451F0, 0x545426);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x545482; continue; }
                pc = 0x54542A;
                continue;
            }
            0x54542A => {
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = 7;
                if fl_a != fl_b { pc = 0x54545F; continue; }
                pc = 0x545431;
                continue;
            }
            0x545431 => {
                edx = self.m.r32(edi.wrapping_add(0x2C));
                edx = self.m.r32(edx.wrapping_add(0x24));
                ecx = ebx;
                fl_c = (ecx >> (16 - 1)) & 1;
                ecx = (ecx >> (0x10 & 31));
                fl_a = ecx; fl_b = 0;
                ecx = (((ecx & 0xFF) as u8 as i8 as i32) as u32);
                fl_c = ((ecx as u64) >> (32 - 16)) as u32 & 1;
                ecx = ecx.wrapping_shl(0x10 & 31);
                fl_a = ecx; fl_b = 0;
                fl_a = ecx; fl_b = self.m.r32(edx.wrapping_add(0xD9A8));
                ecx = ecx.wrapping_sub(self.m.r32(edx.wrapping_add(0xD9A8)));
                fl_c = (ebx >> (24 - 1)) & 1;
                ebx = (ebx >> (0x18 & 31));
                fl_a = ebx; fl_b = 0;
                edx = (((ebx & 0xFF) as u8 as i8 as i32) as u32);
                fl_c = ((edx as u64) >> (32 - 16)) as u32 & 1;
                edx = edx.wrapping_shl(0x10 & 31);
                fl_a = edx; fl_b = 0;
                self.m.w32(eax.wrapping_add(0x90), (edx));
                self.m.w32(eax.wrapping_add(0x94), (ecx));
                pc = 0x545482;
                continue;
            }
            0x54545F => {
                ecx = self.m.r32(ebp.wrapping_add(0x14));
                edx = self.m.r32(eax);
                edx = self.m.r32(edx.wrapping_add(8));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = (ebx >> (8 - 1)) & 1;
                ebx = (ebx >> (8 & 31));
                fl_a = ebx; fl_b = 0;
                { let v = 0x408; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = ebx; fl_b = 0x3E8;
                ebx = ebx.wrapping_sub(0x3E8);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54547C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x54547C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5451F0, 0x54547C);
                pc = 0x545482;
                continue;
            }
            0x54547E => {
                { let v = (self.m.r32(eax.wrapping_add(0x24)) ^ 1); self.m.w32(eax.wrapping_add(0x24), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x24)); fl_b = 0;
                pc = 0x545482;
                continue;
            }
            0x545482 => {
                eax = self.m.r32(edi.wrapping_add(0x300));
                fl_a = self.m.r32(eax.wrapping_add(0x24)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5454AE; continue; }
                pc = 0x54548E;
                continue;
            }
            0x54548E => {
                ecx = self.m.r32(ebp.wrapping_add(0xC));
                edx = ecx.wrapping_sub(0x1E);
                fl_a = edx; fl_b = 0x15;
                if fl_a > fl_b { pc = 0x5454A0; continue; }
                pc = 0x545499;
                continue;
            }
            0x545499 => {
                self.m.w32(eax.wrapping_add(0x24), (0));
                pc = 0x5454A0;
                continue;
            }
            0x5454A0 => {
                fl_a = ecx; fl_b = 3;
                if fl_a == fl_b { pc = 0x5454AE; continue; }
                pc = 0x5454A5;
                continue;
            }
            0x5454A5 => {
                fl_a = ecx; fl_b = 4;
                if fl_a != fl_b { pc = 0x545650; continue; }
                pc = 0x5454AE;
                continue;
            }
            0x5454AE => {
                ecx = self.m.r32(edi.wrapping_add(0x300));
                eax = self.m.r32(ecx.wrapping_add(8));
                fl_a = eax & eax; fl_b = 0;
                esi = 0x27;
                if fl_a == 0 { pc = 0x54551E; continue; }
                pc = 0x5454C0;
                continue;
            }
            0x5454C0 => {
                edx = self.m.r32(ecx.wrapping_add(0x14));
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x54551E; continue; }
                pc = 0x5454C7;
                continue;
            }
            0x5454C7 => {
                ebx = self.m.r32(ebp.wrapping_add(0xC));
                fl_a = ebx; fl_b = 0x34;
                if fl_a != fl_b { pc = 0x5454D9; continue; }
                pc = 0x5454CF;
                continue;
            }
            0x5454CF => {
                fl_a = eax; fl_b = 2;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x54551E; continue; }
                pc = 0x5454D4;
                continue;
            }
            0x5454D4 => {
                self.m.w32(ecx.wrapping_add(0x14), (esi));
                pc = 0x54551E;
                continue;
            }
            0x5454D9 => {
                fl_a = ebx; fl_b = 0x33;
                if fl_a != fl_b { pc = 0x54551E; continue; }
                pc = 0x5454DE;
                continue;
            }
            0x5454DE => {
                ebx = self.m.r32(ebp.wrapping_add(0x14));
                fl_a = self.m.r32(ebx.wrapping_add(0xC)); fl_b = 0;
                if fl_a != fl_b { pc = 0x545512; continue; }
                pc = 0x5454E7;
                continue;
            }
            0x5454E7 => {
                fl_a = eax; fl_b = 1;
                ecx = (ecx & !0xFF) | ((((fl_a as i32) <= (fl_b as i32)) as u32) & 0xFF);
                fl_a = eax; fl_b = 3;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x545503; continue; }
                pc = 0x5454F2;
                continue;
            }
            0x5454F2 => {
                fl_a = self.m.r32(ebx.wrapping_add(8)); fl_b = 0x28;
                eax = (eax & !0xFF) | (((fl_a == fl_b) as u32) & 0xFF);
                fl_a = edx; fl_b = 0x3F;
                ecx = (ecx & !0xFF) | (((fl_a == fl_b) as u32) & 0xFF);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x545512; continue; }
                pc = 0x545503;
                continue;
            }
            0x545503 => {
                fl_a = (((ecx & 0xFF) & (ecx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x54550F; continue; }
                pc = 0x545507;
                continue;
            }
            0x545507 => {
                let addo = 0xFFFFFFDB;
                edx = edx.wrapping_add(0xFFFFFFDB);
                fl_a = edx; fl_b = addo;
                fl_a = edx; fl_b = 2;
                if fl_a > fl_b { pc = 0x545512; continue; }
                pc = 0x54550F;
                continue;
            }
            0x54550F => {
                self.m.w32(ebx.wrapping_add(8), (esi));
                pc = 0x545512;
                continue;
            }
            0x545512 => {
                eax = self.m.r32(edi.wrapping_add(0x300));
                ecx = self.m.r32(ebx.wrapping_add(8));
                self.m.w32(eax.wrapping_add(0x14), (ecx));
                pc = 0x54551E;
                continue;
            }
            0x54551E => {
                eax = self.m.r32(edi.wrapping_add(0x300));
                ecx = self.m.r32(eax.wrapping_add(0xC));
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx; fl_b = ebx;
                if fl_a == fl_b { pc = 0x545639; continue; }
                pc = 0x545531;
                continue;
            }
            0x545531 => {
                edx = self.m.r32(ebp.wrapping_add(0xC));
                let addo = 0xFFFFFFFE;
                edx = edx.wrapping_add(0xFFFFFFFE);
                fl_a = edx; fl_b = addo;
                fl_a = edx; fl_b = 0x48;
                if fl_a > fl_b { pc = 0x545639; continue; }
                pc = 0x545540;
                continue;
            }
            0x545540 => {
                edx = (self.m.r8(edx.wrapping_add(0x545698)) as u32);
                pc = self.m.r32(edx.wrapping_mul(4).wrapping_add(0x545684));
                continue;
            }
            0x54554E => {
                let addo = 0xFFFFFFFF;
                { let v = (self.m.r32(eax.wrapping_add(0x20)).wrapping_add(0xFFFFFFFF)); self.m.w32(eax.wrapping_add(0x20), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x20)); fl_b = addo;
                pc = 0x545639;
                continue;
            }
            0x545557 => {
                let addo = 1;
                { let v = (self.m.r32(eax.wrapping_add(0x20)).wrapping_add(1)); self.m.w32(eax.wrapping_add(0x20), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x20)); fl_b = addo;
                pc = 0x545639;
                continue;
            }
            0x545560 => {
                fl_a = ecx; fl_b = 2;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x545579; continue; }
                pc = 0x545565;
                continue;
            }
            0x545565 => {
                ecx = self.m.r32(eax.wrapping_add(0x20));
                self.m.w32(eax.wrapping_add(0x1C), (ecx));
                edx = self.m.r32(edi.wrapping_add(0x300));
                self.m.w32(edx.wrapping_add(0x20), (ebx));
                pc = 0x545639;
                continue;
            }
            0x545579 => {
                esi = edi.wrapping_add(8);
                edx = esp.wrapping_add(0x14);
                ecx = esp.wrapping_add(0x10);
                self.m.w32(eax.wrapping_add(0x1C), (ebx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54558C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5456f0(&mut r) { self.gen_bt.push(0x54558C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5451F0, 0x54558C);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x545639; continue; }
                pc = 0x545594;
                continue;
            }
            0x545594 => {
                eax = self.m.r32(esp.wrapping_add(0x10));
                fl_a = self.m.r32(eax.wrapping_add(0x20)); fl_b = 0xA;
                if fl_a != fl_b { pc = 0x5455A6; continue; }
                pc = 0x54559E;
                continue;
            }
            0x54559E => {
                fl_a = self.m.r32(eax.wrapping_add(0x48)); fl_b = 0;
                ebx = eax;
                if fl_a != fl_b { pc = 0x5455BC; continue; }
                pc = 0x5455A6;
                continue;
            }
            0x5455A6 => {
                edx = esp.wrapping_add(0x14);
                ecx = esp.wrapping_add(0x10);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5455B3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_545730(&mut r) { self.gen_bt.push(0x5455B3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5451F0, 0x5455B3);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x545594; continue; }
                pc = 0x5455B7;
                continue;
            }
            0x5455B7 => {
                pc = 0x545639;
                continue;
            }
            0x5455BC => {
                esi = eax.wrapping_add(8);
                edx = esp.wrapping_add(0x14);
                ecx = esp.wrapping_add(0x10);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5455CC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5456f0(&mut r) { self.gen_bt.push(0x5455CC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5451F0, 0x5455CC);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x545639; continue; }
                pc = 0x5455D0;
                continue;
            }
            0x5455D0 => {
                ebx = self.m.r32(ebx.wrapping_add(0x48));
                pc = 0x5455D3;
                continue;
            }
            0x5455D3 => {
                eax = self.m.r32(esp.wrapping_add(0x10));
                fl_a = self.m.r32(eax.wrapping_add(0x100)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x5455F2; continue; }
                pc = 0x5455DF;
                continue;
            }
            0x5455DF => {
                edx = esp.wrapping_add(0x14);
                ecx = esp.wrapping_add(0x10);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5455EC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_545730(&mut r) { self.gen_bt.push(0x5455EC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5451F0, 0x5455EC);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5455D3; continue; }
                pc = 0x5455F0;
                continue;
            }
            0x5455F0 => {
                pc = 0x545639;
                continue;
            }
            0x5455F2 => {
                ecx = self.m.r32(eax.wrapping_add(0x1E0));
                fl_a = ecx; fl_b = self.m.r32(eax.wrapping_add(0x1DC));
                ecx = ecx.wrapping_sub(self.m.r32(eax.wrapping_add(0x1DC)));
                edx = self.m.r32(edi.wrapping_add(0x300));
                self.m.w32(edx.wrapping_add(0x1C), (ecx));
                pc = 0x545639;
                continue;
            }
            0x545609 => {
                ecx = self.m.r32(ebp.wrapping_add(0x14));
                fl_a = self.m.r32(ecx.wrapping_add(8)); fl_b = 0x42;
                if fl_a != fl_b { pc = 0x545639; continue; }
                pc = 0x545612;
                continue;
            }
            0x545612 => {
                edx = self.m.r32(eax.wrapping_add(0x1C));
                edx = edx.wrapping_mul(0x4924);
                eax = esp.wrapping_add(0x18);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x54; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                self.m.w32(esp.wrapping_add(0x28), (edx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x545630);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_55dc00(&mut r) { self.gen_bt.push(0x545630); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5451F0, 0x545630);
                ecx = self.m.r32(edi.wrapping_add(0x300));
                self.m.w32(ecx.wrapping_add(0x14), (esi));
                pc = 0x545639;
                continue;
            }
            0x545639 => {
                edx = self.m.r32(ebp.wrapping_add(0x14));
                eax = self.m.r32(ebp.wrapping_add(0x10));
                ecx = self.m.r32(ebp.wrapping_add(0xC));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(ebp.wrapping_add(8));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x545650);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_55dc00(&mut r) { self.gen_bt.push(0x545650); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5451F0, 0x545650);
                pc = 0x545650;
                continue;
            }
            0x545650 => {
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

    /// WA 0x5456f0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5456f0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5456F0, 0);
        let mut pc = 0x5456F0u32;
        loop {
            match pc {
            0x5456F0 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esi.wrapping_add(8));
                self.m.w32(edx, (0));
                self.m.w32(ecx, (0));
                pc = 0x545701;
                continue;
            }
            0x545701 => {
                eax = self.m.r32(edx);
                fl_a = eax; fl_b = edi;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x545718; continue; }
                pc = 0x545707;
                continue;
            }
            0x545707 => {
                ebx = self.m.r32(esi.wrapping_add(0xC));
                ebx = self.m.r32(ebx.wrapping_add(eax.wrapping_mul(4)));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = ebx & ebx; fl_b = 0;
                self.m.w32(ecx, (ebx));
                self.m.w32(edx, (eax));
                if fl_a == 0 { pc = 0x545701; continue; }
                pc = 0x545718;
                continue;
            }
            0x545718 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ecx); fl_b = eax;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = (eax & !0xFF) | (((fl_a != fl_b) as u32) & 0xFF);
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

    /// WA 0x545730 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_545730(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x545730, 0);
        let mut pc = 0x545730u32;
        loop {
            match pc {
            0x545730 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esi.wrapping_add(8));
                self.m.w32(ecx, (0));
                pc = 0x545740;
                continue;
            }
            0x545740 => {
                eax = self.m.r32(edx);
                fl_a = eax; fl_b = edi;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x545757; continue; }
                pc = 0x545746;
                continue;
            }
            0x545746 => {
                ebx = self.m.r32(esi.wrapping_add(0xC));
                ebx = self.m.r32(ebx.wrapping_add(eax.wrapping_mul(4)));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = ebx & ebx; fl_b = 0;
                self.m.w32(ecx, (ebx));
                self.m.w32(edx, (eax));
                if fl_a == 0 { pc = 0x545740; continue; }
                pc = 0x545757;
                continue;
            }
            0x545757 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ecx); fl_b = eax;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = (eax & !0xFF) | (((fl_a != fl_b) as u32) & 0xFF);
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

    /// WA 0x545780 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_545780(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x545780, 0);
        let mut pc = 0x545780u32;
        loop {
            match pc {
            0x545780 => {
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

    /// WA 0x545790 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_545790(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x545790, 0);
        let mut pc = 0x545790u32;
        loop {
            match pc {
            0x545790 => {
                fl_a = (((self.m.r8(esp.wrapping_add(4)) as u32) & 1) & 0xFF); fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                self.m.w32(esi, (0x669C58));
                if fl_a == 0 { pc = 0x5457A9; continue; }
                pc = 0x5457A0;
                continue;
            }
            0x5457A0 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5457A6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x5457A6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x545790, 0x5457A6);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x5457A9;
                continue;
            }
            0x5457A9 => {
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

    /// WA 0x5457b0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5457b0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5457B0, 0);
        let mut pc = 0x5457B0u32;
        loop {
            match pc {
            0x5457B0 => {
                eax = self.m.r32(ecx.wrapping_add(4));
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5457c0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5457c0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5457C0, 0);
        let mut pc = 0x5457C0u32;
        loop {
            match pc {
            0x5457C0 => {
                eax = self.m.r32(ecx.wrapping_add(0xC));
                ecx = self.m.r32(esp.wrapping_add(4));
                eax = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(4)));
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5457d0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5457d0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5457D0, 0);
        let mut pc = 0x5457D0u32;
        loop {
            match pc {
            0x5457D0 => {
                eax = 0;
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x609EB8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x14));
                self.m.w32(esp.wrapping_add(0xC), (0));
                { let v = 0x38; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi, (0x669C90));
                self.m.w32(esi.wrapping_add(4), (0));
                self.m.w32(esi.wrapping_add(8), (6));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54580D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x54580D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5457D0, 0x54580D);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                ecx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(eax, (ecx));
                self.m.w32(eax.wrapping_add(4), (ecx));
                self.m.w32(eax.wrapping_add(8), (ecx));
                self.m.w32(eax.wrapping_add(0xC), (ecx));
                self.m.w32(eax.wrapping_add(0x10), (ecx));
                self.m.w32(eax.wrapping_add(0x14), (ecx));
                ecx = self.m.r32(esp.wrapping_add(4));
                self.m.w32(esi.wrapping_add(0xC), (eax));
                eax = esi;
                esi = self.m.r32(esp);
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

    /// WA 0x545840 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_545840(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x545840, 0);
        let mut pc = 0x545840u32;
        loop {
            match pc {
            0x545840 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                eax = self.m.r32(esi.wrapping_add(0xC));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi, (0x669C90));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x545852);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x545852); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x545840, 0x545852);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                fl_a = (((self.m.r8(esp.wrapping_add(8)) as u32) & 1) & 0xFF); fl_b = 0;
                self.m.w32(esi, (0x669C58));
                if fl_a == 0 { pc = 0x54586B; continue; }
                pc = 0x545862;
                continue;
            }
            0x545862 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x545868);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x545868); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x545840, 0x545868);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x54586B;
                continue;
            }
            0x54586B => {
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

    /// WA 0x545880 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_545880(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x545880, 0);
        let mut pc = 0x545880u32;
        loop {
            match pc {
            0x545880 => {
                edx = self.m.r32(esp.wrapping_add(8));
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edx; fl_b = self.m.r32(ecx.wrapping_add(8));
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5458C8; continue; }
                pc = 0x54588B;
                continue;
            }
            0x54588B => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = esi | 0xFFFFFFFF;
                fl_a = esi; fl_b = 0;
                fl_a = edx; fl_b = eax;
                self.m.w32(ecx.wrapping_add(0x10), (esi));
                self.m.w32(ecx.wrapping_add(0x14), (eax));
                self.m.w32(ecx.wrapping_add(0x18), (eax));
                self.m.w32(ecx.wrapping_add(0x1C), (esi));
                self.m.w32(ecx.wrapping_add(0x20), (eax));
                self.m.w32(ecx.wrapping_add(0x24), (eax));
                self.m.w32(ecx.wrapping_add(0x28), (eax));
                self.m.w32(ecx.wrapping_add(4), (edx));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5458C2; continue; }
                pc = 0x5458AB;
                continue;
            }
            0x5458AB => {
                edx = self.m.r32(esp.wrapping_add(8));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5458B0;
                continue;
            }
            0x5458B0 => {
                edi = self.m.r32(edx.wrapping_add(eax.wrapping_mul(4)));
                esi = self.m.r32(ecx.wrapping_add(0xC));
                self.m.w32(esi.wrapping_add(eax.wrapping_mul(4)), (edi));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = self.m.r32(ecx.wrapping_add(4));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5458B0; continue; }
                pc = 0x5458C1;
                continue;
            }
            0x5458C1 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5458C2;
                continue;
            }
            0x5458C2 => {
                eax = 1;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5458C8;
                continue;
            }
            0x5458C8 => {
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5458f0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5458f0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5458F0, 0);
        let mut pc = 0x5458F0u32;
        loop {
            match pc {
            0x5458F0 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                ebx = 0;
                fl_a = 0; fl_b = 0;
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(4)); fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x545915; continue; }
                pc = 0x5458FE;
                continue;
            }
            0x5458FE => {
                pc = 0x545900;
                continue;
            }
            0x545900 => {
                eax = self.m.r32(esi.wrapping_add(0xC));
                ecx = self.m.r32(eax.wrapping_add(edi.wrapping_mul(4)));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x10));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54590D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x54590D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5458F0, 0x54590D);
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = edi; fl_b = self.m.r32(esi.wrapping_add(4));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x545900; continue; }
                pc = 0x545915;
                continue;
            }
            0x545915 => {
                eax = self.m.r32(esi.wrapping_add(0x10));
                fl_a = eax; fl_b = ebx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x54594E; continue; }
                pc = 0x54591C;
                continue;
            }
            0x54591C => {
                let addo = 0xF5C;
                { let v = (self.m.r32(esi.wrapping_add(0x14)).wrapping_add(0xF5C)); self.m.w32(esi.wrapping_add(0x14), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x14)); fl_b = addo;
                fl_a = self.m.r32(esi.wrapping_add(0x14)); fl_b = 0x10000;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x54594E; continue; }
                pc = 0x54592C;
                continue;
            }
            0x54592C => {
                ecx = self.m.r32(esi.wrapping_add(0xC));
                edx = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(4)).wrapping_add(4));
                eax = ecx.wrapping_add(eax.wrapping_mul(4));
                ecx = self.m.r32(eax);
                self.m.w32(eax, (edx));
                eax = self.m.r32(esi.wrapping_add(0x10));
                edx = self.m.r32(esi.wrapping_add(0xC));
                self.m.w32(edx.wrapping_add(eax.wrapping_mul(4)).wrapping_add(4), (ecx));
                self.m.w32(esi.wrapping_add(0x10), (0xFFFFFFFF));
                self.m.w32(esi.wrapping_add(0x14), (ebx));
                pc = 0x54594E;
                continue;
            }
            0x54594E => {
                eax = self.m.r32(esi.wrapping_add(0x18));
                fl_a = eax; fl_b = ebx;
                eax = eax.wrapping_sub(ebx);
                if fl_a == fl_b { pc = 0x545A0E; continue; }
                pc = 0x545959;
                continue;
            }
            0x545959 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                if fl_a == fl_b { pc = 0x5459EB; continue; }
                pc = 0x545962;
                continue;
            }
            0x545962 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x545A0E; continue; }
                pc = 0x54596B;
                continue;
            }
            0x54596B => {
                let addo = 0x20C;
                { let v = (self.m.r32(esi.wrapping_add(0x24)).wrapping_add(0x20C)); self.m.w32(esi.wrapping_add(0x24), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x24)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0x24));
                let addo = eax;
                { let v = (self.m.r32(esi.wrapping_add(0x20)).wrapping_add(eax)); self.m.w32(esi.wrapping_add(0x20), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x20)); fl_b = addo;
                fl_a = self.m.r32(esi.wrapping_add(0x20)); fl_b = 0x10000;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x545A0E; continue; }
                pc = 0x545985;
                continue;
            }
            0x545985 => {
                fl_a = self.m.r32(esi.wrapping_add(0x28)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x5459A4; continue; }
                pc = 0x54598A;
                continue;
            }
            0x54598A => {
                ecx = self.m.r32(esi.wrapping_add(0x1C));
                fl_a = ecx; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5459A4; continue; }
                pc = 0x545991;
                continue;
            }
            0x545991 => {
                edx = self.m.r32(esi.wrapping_add(0xC));
                ecx = self.m.r32(edx.wrapping_add(ecx.wrapping_mul(4)));
                edi = self.m.r32(ecx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edi.wrapping_add(0x2C));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5459A4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5459A4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5458F0, 0x5459A4);
                pc = 0x5459A4;
                continue;
            }
            0x5459A4 => {
                ecx = self.m.r32(esi.wrapping_add(0x24));
                eax = ecx.wrapping_mul(4);
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 3;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_c = (((eax as i32) >> (2 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (2 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x24), (eax));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = eax; fl_b = 0x28F;
                self.m.w32(esi.wrapping_add(0x20), (0x10000));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5459D7; continue; }
                pc = 0x5459D1;
                continue;
            }
            0x5459D1 => {
                fl_a = self.m.r32(esi.wrapping_add(0x28)); fl_b = 1;
                if fl_a != fl_b { pc = 0x545A0E; continue; }
                pc = 0x5459D7;
                continue;
            }
            0x5459D7 => {
                edx = self.m.r32(esi);
                eax = self.m.r32(esi.wrapping_add(0x1C));
                edx = self.m.r32(edx.wrapping_add(0x3C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5459E4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5459E4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5458F0, 0x5459E4);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(esi.wrapping_add(0x18), (ebx));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5459EB => {
                let addo = 0x20C;
                { let v = (self.m.r32(esi.wrapping_add(0x24)).wrapping_add(0x20C)); self.m.w32(esi.wrapping_add(0x24), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x24)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0x24));
                let addo = eax;
                { let v = (self.m.r32(esi.wrapping_add(0x20)).wrapping_add(eax)); self.m.w32(esi.wrapping_add(0x20), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x20)); fl_b = addo;
                fl_a = self.m.r32(esi.wrapping_add(0x20)); fl_b = 0x10000;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x545A0E; continue; }
                pc = 0x545A01;
                continue;
            }
            0x545A01 => {
                self.m.w32(esi.wrapping_add(0x18), (2));
                self.m.w32(esi.wrapping_add(0x20), (ebx));
                self.m.w32(esi.wrapping_add(0x24), (ebx));
                pc = 0x545A0E;
                continue;
            }
            0x545A0E => {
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

    /// WA 0x545a20 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_545a20(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x545A20, 0);
        let mut pc = 0x545A20u32;
        loop {
            match pc {
            0x545A20 => {
                eax = self.m.r32(esp.wrapping_add(4));
                self.m.w32(ecx.wrapping_add(0x28), (eax));
                eax = 1;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x545a30 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_545a30(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x545A30, 0);
        let mut pc = 0x545A30u32;
        loop {
            match pc {
            0x545A30 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                fl_a = esp; fl_b = 0xC;
                esp = esp.wrapping_sub(0xC);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(4)); fl_b = edi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x545A60; continue; }
                pc = 0x545A45;
                continue;
            }
            0x545A45 => {
                eax = self.m.r32(esi.wrapping_add(0xC));
                ecx = self.m.r32(eax.wrapping_add(edi.wrapping_mul(4)));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x545A52);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x545A52); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x545A30, 0x545A52);
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                let addo = eax;
                { let v = (self.m.r32(ebp.wrapping_add(0xC)).wrapping_add(eax)); self.m.w32(ebp.wrapping_add(0xC), v); }
                fl_a = self.m.r32(ebp.wrapping_add(0xC)); fl_b = addo;
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = edi; fl_b = self.m.r32(esi.wrapping_add(4));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x545A45; continue; }
                pc = 0x545A60;
                continue;
            }
            0x545A60 => {
                edx = self.m.r32(esi);
                eax = self.m.r32(edx.wrapping_add(0xC));
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x545A69);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x545A69); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x545A30, 0x545A69);
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                let addo = eax;
                { let v = (self.m.r32(ebp.wrapping_add(0xC)).wrapping_add(eax)); self.m.w32(ebp.wrapping_add(0xC), v); }
                fl_a = self.m.r32(ebp.wrapping_add(0xC)); fl_b = addo;
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(4)); fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x545C10; continue; }
                pc = 0x545A7A;
                continue;
            }
            0x545A7A => {
                ecx = self.m.r32(esi.wrapping_add(0xC));
                ecx = self.m.r32(ecx.wrapping_add(ebx.wrapping_mul(4)));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x545A87);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x545A87); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x545A30, 0x545A87);
                eax = eax.wrapping_mul(0xFFFF0000);
                let addo = eax;
                { let v = (self.m.r32(ebp.wrapping_add(0xC)).wrapping_add(eax)); self.m.w32(ebp.wrapping_add(0xC), v); }
                fl_a = self.m.r32(ebp.wrapping_add(0xC)); fl_b = addo;
                ecx = self.m.r32(esi.wrapping_add(0x10));
                eax = 0;
                fl_a = 0; fl_b = 0;
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x545B95; continue; }
                pc = 0x545A9F;
                continue;
            }
            0x545A9F => {
                fl_a = ebx; fl_b = ecx;
                if fl_a != fl_b { pc = 0x545B17; continue; }
                pc = 0x545AA3;
                continue;
            }
            0x545AA3 => {
                ecx = self.m.r32(esi.wrapping_add(0xC));
                ecx = self.m.r32(ecx.wrapping_add(ebx.wrapping_mul(4)).wrapping_add(4));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(8));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x545AB1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x545AB1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x545A30, 0x545AB1);
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                fl_a = (((self.m.r8(esi.wrapping_add(0x10)) as u32) & 1) & 0xFF); fl_b = 0;
                self.m.w32(esp.wrapping_add(0x10), (eax));
                if fl_a == 0 { pc = 0x545AC0; continue; }
                pc = 0x545ABE;
                continue;
            }
            0x545ABE => {
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                pc = 0x545AC0;
                continue;
            }
            0x545AC0 => {
                self.m.w32(esp.wrapping_add(0x14), (eax));
                eax = self.m.r32(esi.wrapping_add(0x14));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                ecx = eax;
                fl_c = (((eax as i32) >> (6 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (6 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                eax = eax & 0x3FF;
                fl_a = eax; fl_b = 0;
                edi = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x6A1860));
                eax = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x6A1864));
                fl_a = eax; fl_b = edi;
                eax = eax.wrapping_sub(edi);
                ecx = ecx & 0x3F;
                fl_a = ecx; fl_b = 0;
                fl_c = ((ecx as u64) >> (32 - 10)) as u32 & 1;
                ecx = ecx.wrapping_shl(0xA & 31);
                fl_a = ecx; fl_b = 0;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = edi;
                eax = eax.wrapping_add(edi);
                fl_a = eax; fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let p = (eax as i32 as i64) * (self.m.r32(esp.wrapping_add(0x14)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                edi = eax;
                eax = self.m.r32(esp.wrapping_add(0x10));
                edi = (edi >> 16) | (edx.wrapping_shl(16));
                fl_a = edi; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let p = (eax as i32 as i64) * (self.m.r32(esi.wrapping_add(0x14)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                pc = 0x545BAD;
                continue;
            }
            0x545B17 => {
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = ebx; fl_b = ecx;
                if fl_a != fl_b { pc = 0x545BAD; continue; }
                pc = 0x545B22;
                continue;
            }
            0x545B22 => {
                ecx = self.m.r32(esi.wrapping_add(0xC));
                ecx = self.m.r32(ecx.wrapping_add(ebx.wrapping_mul(4)).wrapping_sub(4));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(8));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x545B30);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x545B30); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x545A30, 0x545B30);
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                fl_a = (((self.m.r8(esi.wrapping_add(0x10)) as u32) & 1) & 0xFF); fl_b = 0;
                self.m.w32(esp.wrapping_add(0x10), (eax));
                if fl_a != 0 { pc = 0x545B3F; continue; }
                pc = 0x545B3D;
                continue;
            }
            0x545B3D => {
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                pc = 0x545B3F;
                continue;
            }
            0x545B3F => {
                self.m.w32(esp.wrapping_add(0x14), (eax));
                eax = self.m.r32(esi.wrapping_add(0x14));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                ecx = eax;
                fl_c = (((eax as i32) >> (6 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (6 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                eax = eax & 0x3FF;
                fl_a = eax; fl_b = 0;
                edi = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x6A1860));
                eax = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x6A1864));
                fl_a = eax; fl_b = edi;
                eax = eax.wrapping_sub(edi);
                ecx = ecx & 0x3F;
                fl_a = ecx; fl_b = 0;
                fl_c = ((ecx as u64) >> (32 - 10)) as u32 & 1;
                ecx = ecx.wrapping_shl(0xA & 31);
                fl_a = ecx; fl_b = 0;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = edi;
                eax = eax.wrapping_add(edi);
                fl_a = eax; fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let p = (eax as i32 as i64) * (self.m.r32(esp.wrapping_add(0x14)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                edi = eax;
                eax = self.m.r32(esp.wrapping_add(0x10));
                edi = (edi >> 16) | (edx.wrapping_shl(16));
                fl_a = edi; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let p = (eax as i32 as i64) * (self.m.r32(esi.wrapping_add(0x14)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                pc = 0x545BAD;
                continue;
            }
            0x545B95 => {
                ecx = self.m.r32(esi.wrapping_add(0x18));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x545BAD; continue; }
                pc = 0x545B9C;
                continue;
            }
            0x545B9C => {
                fl_a = ebx; fl_b = self.m.r32(esi.wrapping_add(0x1C));
                if fl_a != fl_b { pc = 0x545BAD; continue; }
                pc = 0x545BA1;
                continue;
            }
            0x545BA1 => {
                fl_a = ecx; fl_b = 1;
                if fl_a != fl_b { pc = 0x545BAD; continue; }
                pc = 0x545BA6;
                continue;
            }
            0x545BA6 => {
                eax = self.m.r32(esi.wrapping_add(0x20));
                eax = eax.wrapping_mul(self.m.r32(ebp.wrapping_add(0x14)));
                pc = 0x545BAD;
                continue;
            }
            0x545BAD => {
                fl_a = self.m.r32(esi.wrapping_add(0x18)); fl_b = 2;
                if fl_a != fl_b { pc = 0x545BB8; continue; }
                pc = 0x545BB3;
                continue;
            }
            0x545BB3 => {
                fl_a = ebx; fl_b = self.m.r32(esi.wrapping_add(0x1C));
                if fl_a == fl_b { pc = 0x545BE1; continue; }
                pc = 0x545BB8;
                continue;
            }
            0x545BB8 => {
                ecx = self.m.r32(esi.wrapping_add(0xC));
                ecx = self.m.r32(ecx.wrapping_add(ebx.wrapping_mul(4)));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x14));
                self.m.w32(esp.wrapping_add(0x14), (ecx));
                ecx = self.m.r32(ebp.wrapping_add(0x14));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(ebp.wrapping_add(0x10));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(ebp.wrapping_add(0xC));
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_add(8));
                let addo = eax;
                edi = edi.wrapping_add(eax);
                fl_a = edi; fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x545BE1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x545BE1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x545A30, 0x545BE1);
                pc = 0x545BE1;
                continue;
            }
            0x545BE1 => {
                eax = self.m.r32(esi.wrapping_add(0xC));
                ecx = self.m.r32(eax.wrapping_add(ebx.wrapping_mul(4)));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(8));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x545BEE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x545BEE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x545A30, 0x545BEE);
                ecx = self.m.r32(esi.wrapping_add(0xC));
                ecx = self.m.r32(ecx.wrapping_add(ebx.wrapping_mul(4)));
                edx = self.m.r32(ecx);
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                let addo = eax;
                { let v = (self.m.r32(ebp.wrapping_add(0xC)).wrapping_add(eax)); self.m.w32(ebp.wrapping_add(0xC), v); }
                fl_a = self.m.r32(ebp.wrapping_add(0xC)); fl_b = addo;
                eax = self.m.r32(edx.wrapping_add(8));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x545C01);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x545C01); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x545A30, 0x545C01);
                fl_a = self.m.r32(ebp.wrapping_add(0x14)); fl_b = eax;
                { let v = (self.m.r32(ebp.wrapping_add(0x14)).wrapping_sub(eax)); self.m.w32(ebp.wrapping_add(0x14), v); }
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                fl_a = ebx; fl_b = self.m.r32(esi.wrapping_add(4));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x545A7A; continue; }
                pc = 0x545C10;
                continue;
            }
            0x545C10 => {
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

    /// WA 0x545c20 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_545c20(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x545C20, 0);
        let mut pc = 0x545C20u32;
        loop {
            match pc {
            0x545C20 => {
                eax = self.m.r32(esp.wrapping_add(4));
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x545C5D; continue; }
                pc = 0x545C28;
                continue;
            }
            0x545C28 => {
                edx = self.m.r32(ecx.wrapping_add(4));
                fl_a = eax; fl_b = edx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x545C5D; continue; }
                pc = 0x545C2F;
                continue;
            }
            0x545C2F => {
                let addo = 0xFFFFFFFF;
                edx = edx.wrapping_add(0xFFFFFFFF);
                fl_a = edx; fl_b = addo;
                fl_a = eax; fl_b = edx;
                self.m.w32(ecx.wrapping_add(4), (edx));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x545C55; continue; }
                pc = 0x545C39;
                continue;
            }
            0x545C39 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x545C40;
                continue;
            }
            0x545C40 => {
                edx = self.m.r32(ecx.wrapping_add(0xC));
                esi = self.m.r32(edx.wrapping_add(eax.wrapping_mul(4)).wrapping_add(4));
                edx = edx.wrapping_add(eax.wrapping_mul(4));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                self.m.w32(edx, (esi));
                fl_a = eax; fl_b = self.m.r32(ecx.wrapping_add(4));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x545C40; continue; }
                pc = 0x545C54;
                continue;
            }
            0x545C54 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x545C55;
                continue;
            }
            0x545C55 => {
                eax = 1;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x545C5D => {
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

    /// WA 0x545c70 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_545c70(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x545C70, 0);
        let mut pc = 0x545C70u32;
        loop {
            match pc {
            0x545C70 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                ebx = 0;
                fl_a = 0; fl_b = 0;
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(edi.wrapping_add(4)); fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x545C97; continue; }
                pc = 0x545C7E;
                continue;
            }
            0x545C7E => {
                pc = 0x545C80;
                continue;
            }
            0x545C80 => {
                eax = self.m.r32(edi.wrapping_add(0xC));
                ecx = self.m.r32(eax.wrapping_add(esi.wrapping_mul(4)));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(4));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x545C8D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x545C8D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x545C70, 0x545C8D);
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                let addo = eax;
                ebx = ebx.wrapping_add(eax);
                fl_a = ebx; fl_b = addo;
                fl_a = esi; fl_b = self.m.r32(edi.wrapping_add(4));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x545C80; continue; }
                pc = 0x545C97;
                continue;
            }
            0x545C97 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = ebx;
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

    /// WA 0x545ca0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_545ca0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x545CA0, 0);
        let mut pc = 0x545CA0u32;
        loop {
            match pc {
            0x545CA0 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                ebx = 0;
                fl_a = 0; fl_b = 0;
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(edi.wrapping_add(4)); fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x545CC7; continue; }
                pc = 0x545CAE;
                continue;
            }
            0x545CAE => {
                pc = 0x545CB0;
                continue;
            }
            0x545CB0 => {
                eax = self.m.r32(edi.wrapping_add(0xC));
                ecx = self.m.r32(eax.wrapping_add(esi.wrapping_mul(4)));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(8));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x545CBD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x545CBD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x545CA0, 0x545CBD);
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                let addo = eax;
                ebx = ebx.wrapping_add(eax);
                fl_a = ebx; fl_b = addo;
                fl_a = esi; fl_b = self.m.r32(edi.wrapping_add(4));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x545CB0; continue; }
                pc = 0x545CC7;
                continue;
            }
            0x545CC7 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = ebx;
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

    /// WA 0x545cd0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_545cd0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x545CD0, 0);
        let mut pc = 0x545CD0u32;
        loop {
            match pc {
            0x545CD0 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                fl_a = self.m.r32(esi.wrapping_add(0x18)); fl_b = 2;
                if fl_a == fl_b { pc = 0x545CDD; continue; }
                pc = 0x545CD9;
                continue;
            }
            0x545CD9 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x545CDD => {
                eax = self.m.r32(esi.wrapping_add(0x1C));
                ecx = self.m.r32(esi.wrapping_add(0xC));
                ecx = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(4)));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(8));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x545CED);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x545CED); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x545CD0, 0x545CED);
                { let p = (eax as i32 as i64) * (self.m.r32(esi.wrapping_add(0x20)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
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

    /// WA 0x545d00 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_545d00(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x545D00, 0);
        let mut pc = 0x545D00u32;
        loop {
            match pc {
            0x545D00 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                eax = self.m.r32(edi.wrapping_add(4));
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x545D41; continue; }
                pc = 0x545D12;
                continue;
            }
            0x545D12 => {
                ecx = self.m.r32(edi.wrapping_add(0xC));
                ebx = self.m.r32(ecx.wrapping_add(esi.wrapping_mul(4)).wrapping_add(4));
                edx = ecx;
                ecx = self.m.r32(edx.wrapping_add(esi.wrapping_mul(4)));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(4));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x545D25);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x545D25); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x545D00, 0x545D25);
                ebp = eax;
                eax = self.m.r32(ebx);
                edx = self.m.r32(eax.wrapping_add(4));
                ecx = ebx;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x545D30);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x545D30); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x545D00, 0x545D30);
                fl_a = ebp; fl_b = eax;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x545D48; continue; }
                pc = 0x545D34;
                continue;
            }
            0x545D34 => {
                eax = self.m.r32(edi.wrapping_add(4));
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                fl_a = esi; fl_b = eax;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x545D12; continue; }
                pc = 0x545D41;
                continue;
            }
            0x545D41 => {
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
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x545D48 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

    /// WA 0x545d60 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_545d60(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x545D60, 0);
        let mut pc = 0x545D60u32;
        loop {
            match pc {
            0x545D60 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                fl_a = self.m.r32(esi.wrapping_add(0x18)); fl_b = 0;
                if fl_a == fl_b { pc = 0x545D6D; continue; }
                pc = 0x545D69;
                continue;
            }
            0x545D69 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x545D6D => {
                fl_a = self.m.r32(esi.wrapping_add(0x10)); fl_b = 0;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x545D7A; continue; }
                pc = 0x545D73;
                continue;
            }
            0x545D73 => {
                eax = 1;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x545D7A => {
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x18));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x545D81);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x545D81); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x545D60, 0x545D81);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x545D69; continue; }
                pc = 0x545D85;
                continue;
            }
            0x545D85 => {
                eax = self.m.r32(esi.wrapping_add(4));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x545DC4; continue; }
                pc = 0x545D94;
                continue;
            }
            0x545D94 => {
                ecx = self.m.r32(esi.wrapping_add(0xC));
                ecx = self.m.r32(ecx.wrapping_add(edi.wrapping_mul(4)).wrapping_add(4));
                edx = self.m.r32(esi.wrapping_add(0xC));
                eax = self.m.r32(ecx);
                ebx = self.m.r32(edx.wrapping_add(edi.wrapping_mul(4)));
                edx = self.m.r32(eax.wrapping_add(4));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x545DA8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x545DA8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x545D60, 0x545DA8);
                ebp = eax;
                eax = self.m.r32(ebx);
                edx = self.m.r32(eax.wrapping_add(4));
                ecx = ebx;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x545DB3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x545DB3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x545D60, 0x545DB3);
                fl_a = eax; fl_b = ebp;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x545DCB; continue; }
                pc = 0x545DB7;
                continue;
            }
            0x545DB7 => {
                eax = self.m.r32(esi.wrapping_add(4));
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                fl_a = edi; fl_b = eax;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x545D94; continue; }
                pc = 0x545DC4;
                continue;
            }
            0x545DC4 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x545DCB => {
                self.m.w32(esi.wrapping_add(0x10), (edi));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(esi.wrapping_add(0x14), (0));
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

    /// WA 0x545de0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_545de0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x545DE0, 0);
        let mut pc = 0x545DE0u32;
        loop {
            match pc {
            0x545DE0 => {
                fl_a = self.m.r32(ecx.wrapping_add(4)); fl_b = 0;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x545DE9; continue; }
                pc = 0x545DE6;
                continue;
            }
            0x545DE6 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x545DE9 => {
                eax = self.m.r32(ecx.wrapping_add(4));
                ecx = self.m.r32(ecx.wrapping_add(0xC));
                ecx = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(4)).wrapping_sub(4));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(4));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x545DFA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x545DFA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x545DE0, 0x545DFA);
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                eax = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x545e10 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_545e10(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x545E10, 0);
        let mut pc = 0x545E10u32;
        loop {
            match pc {
            0x545E10 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                fl_a = self.m.r32(esi.wrapping_add(0x10)); fl_b = 0;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x545E1D; continue; }
                pc = 0x545E19;
                continue;
            }
            0x545E19 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x545E1D => {
                fl_a = self.m.r32(esi.wrapping_add(0x18)); fl_b = 0;
                if fl_a != fl_b { pc = 0x545E5B; continue; }
                pc = 0x545E23;
                continue;
            }
            0x545E23 => {
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x20));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x545E2A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x545E2A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x545E10, 0x545E2A);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x545E19; continue; }
                pc = 0x545E2E;
                continue;
            }
            0x545E2E => {
                eax = self.m.r32(esi.wrapping_add(4));
                ecx = self.m.r32(esi.wrapping_add(0xC));
                let addo = 0xFFFFFFFF;
                eax = eax.wrapping_add(0xFFFFFFFF);
                fl_a = eax; fl_b = addo;
                self.m.w32(esi.wrapping_add(0x1C), (eax));
                self.m.w32(esi.wrapping_add(0x20), (0));
                self.m.w32(esi.wrapping_add(0x24), (0));
                self.m.w32(esi.wrapping_add(0x18), (1));
                eax = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(4)));
                edx = self.m.r32(eax);
                ecx = eax;
                eax = self.m.r32(edx.wrapping_add(0x28));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x545E5B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x545E5B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x545E10, 0x545E5B);
                pc = 0x545E5B;
                continue;
            }
            0x545E5B => {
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

    /// WA 0x545e70 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_545e70(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x545E70, 0);
        let mut pc = 0x545E70u32;
        loop {
            match pc {
            0x545E70 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(edi.wrapping_add(4)); fl_b = esi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x545E99; continue; }
                pc = 0x545E7B;
                continue;
            }
            0x545E7B => {
                pc = 0x545E80;
                continue;
            }
            0x545E80 => {
                eax = self.m.r32(edi.wrapping_add(0xC));
                ecx = self.m.r32(eax.wrapping_add(esi.wrapping_mul(4)));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x18));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x545E8D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x545E8D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x545E70, 0x545E8D);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x545E9E; continue; }
                pc = 0x545E91;
                continue;
            }
            0x545E91 => {
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = esi; fl_b = self.m.r32(edi.wrapping_add(4));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x545E80; continue; }
                pc = 0x545E99;
                continue;
            }
            0x545E99 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x545E9E => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

    /// WA 0x545eb0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_545eb0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x545EB0, 0);
        let mut pc = 0x545EB0u32;
        loop {
            match pc {
            0x545EB0 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(edi.wrapping_add(4)); fl_b = esi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x545ED9; continue; }
                pc = 0x545EBB;
                continue;
            }
            0x545EBB => {
                pc = 0x545EC0;
                continue;
            }
            0x545EC0 => {
                eax = self.m.r32(edi.wrapping_add(0xC));
                ecx = self.m.r32(eax.wrapping_add(esi.wrapping_mul(4)));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x1C));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x545ECD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x545ECD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x545EB0, 0x545ECD);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x545EDE; continue; }
                pc = 0x545ED1;
                continue;
            }
            0x545ED1 => {
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = esi; fl_b = self.m.r32(edi.wrapping_add(4));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x545EC0; continue; }
                pc = 0x545ED9;
                continue;
            }
            0x545ED9 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x545EDE => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

    /// WA 0x545ef0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_545ef0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x545EF0, 0);
        let mut pc = 0x545EF0u32;
        loop {
            match pc {
            0x545EF0 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                esi = self.m.r32(edi.wrapping_add(4));
                fl_a = esi; fl_b = 1;
                esi = esi.wrapping_sub(1);
                if (fl_a.wrapping_sub(fl_b) as i32) < 0 { pc = 0x545F16; continue; }
                pc = 0x545EFC;
                continue;
            }
            0x545EFC => {
                pc = 0x545F00;
                continue;
            }
            0x545F00 => {
                eax = self.m.r32(edi.wrapping_add(0xC));
                ecx = self.m.r32(eax.wrapping_add(esi.wrapping_mul(4)));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x20));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x545F0D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x545F0D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x545EF0, 0x545F0D);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x545F1B; continue; }
                pc = 0x545F11;
                continue;
            }
            0x545F11 => {
                fl_a = esi; fl_b = 1;
                esi = esi.wrapping_sub(1);
                if (fl_a.wrapping_sub(fl_b) as i32) >= 0 { pc = 0x545F00; continue; }
                pc = 0x545F16;
                continue;
            }
            0x545F16 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x545F1B => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

    /// WA 0x545f30 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_545f30(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x545F30, 0);
        let mut pc = 0x545F30u32;
        loop {
            match pc {
            0x545F30 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                esi = self.m.r32(edi.wrapping_add(4));
                fl_a = esi; fl_b = 1;
                esi = esi.wrapping_sub(1);
                if (fl_a.wrapping_sub(fl_b) as i32) < 0 { pc = 0x545F56; continue; }
                pc = 0x545F3C;
                continue;
            }
            0x545F3C => {
                pc = 0x545F40;
                continue;
            }
            0x545F40 => {
                eax = self.m.r32(edi.wrapping_add(0xC));
                ecx = self.m.r32(eax.wrapping_add(esi.wrapping_mul(4)));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x24));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x545F4D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x545F4D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x545F30, 0x545F4D);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x545F5B; continue; }
                pc = 0x545F51;
                continue;
            }
            0x545F51 => {
                fl_a = esi; fl_b = 1;
                esi = esi.wrapping_sub(1);
                if (fl_a.wrapping_sub(fl_b) as i32) >= 0 { pc = 0x545F40; continue; }
                pc = 0x545F56;
                continue;
            }
            0x545F56 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x545F5B => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

    /// WA 0x545f70 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_545f70(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x545F70, 0);
        let mut pc = 0x545F70u32;
        loop {
            match pc {
            0x545F70 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x50));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x545F7A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x545F7A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x545F70, 0x545F7A);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x545F85; continue; }
                pc = 0x545F7E;
                continue;
            }
            0x545F7E => {
                eax = 1;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x545F85 => {
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x40));
                ecx = esi;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = edx;
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x545f90 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_545f90(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x545F90, 0);
        let mut pc = 0x545F90u32;
        loop {
            match pc {
            0x545F90 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x54));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x545F9A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x545F9A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x545F90, 0x545F9A);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x545FA5; continue; }
                pc = 0x545F9E;
                continue;
            }
            0x545F9E => {
                eax = 1;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x545FA5 => {
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x44));
                ecx = esi;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = edx;
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x545fb0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_545fb0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x545FB0, 0);
        let mut pc = 0x545FB0u32;
        loop {
            match pc {
            0x545FB0 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x58));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x545FBA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x545FBA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x545FB0, 0x545FBA);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x545FC5; continue; }
                pc = 0x545FBE;
                continue;
            }
            0x545FBE => {
                eax = 1;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x545FC5 => {
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x48));
                ecx = esi;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = edx;
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x545fd0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_545fd0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x545FD0, 0);
        let mut pc = 0x545FD0u32;
        loop {
            match pc {
            0x545FD0 => {
                eax = 0;
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60A1F8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x18));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                fl_a = 0; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x1C));
                ecx = ebx.wrapping_add(3);
                ecx = ecx & 0xFFFFFFFC;
                fl_a = ecx; fl_b = 0;
                self.m.w32(esi.wrapping_add(0xC), (eax));
                self.m.w32(esi.wrapping_add(8), (eax));
                eax = self.m.r32(esp.wrapping_add(0x24));
                let addo = 0x20;
                ecx = ecx.wrapping_add(0x20);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(4), (ebx));
                self.m.w32(esi.wrapping_add(0x10), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x546011);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x546011); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x545FD0, 0x546011);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = 0;
                fl_a = 0; fl_b = 0;
                ebp = eax;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54601D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x54601D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x545FD0, 0x54601D);
                self.m.w32(esi, (ebp));
                edx = self.m.r32(esp.wrapping_add(0x34));
                eax = edi.wrapping_add(3);
                eax = eax & 0xFFFFFFFC;
                fl_a = eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x24), (ebx));
                let addo = 0x20;
                eax = eax.wrapping_add(0x20);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x20), (ebx));
                self.m.w32(esi.wrapping_add(0x1C), (ebx));
                self.m.w32(esi.wrapping_add(0x18), (edi));
                self.m.w32(esi.wrapping_add(0x24), (edx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x546042);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x546042); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x545FD0, 0x546042);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = eax;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54604C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x54604C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x545FD0, 0x54604C);
                ecx = self.m.r32(esp.wrapping_add(0x2C));
                let addo = 0x20;
                esp = esp.wrapping_add(0x20);
                fl_a = esp; fl_b = addo;
                self.m.w32(esi.wrapping_add(0x14), (ebp));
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

    /// WA 0x546070 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_546070(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x546070, 0);
        let mut pc = 0x546070u32;
        loop {
            match pc {
            0x546070 => {
                ecx = 1;
                fl_a = (((self.m.r8(eax.wrapping_add(0xC)) as u32) & (ecx & 0xFF)) & 0xFF); fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == 0 { pc = 0x546091; continue; }
                pc = 0x54607B;
                continue;
            }
            0x54607B => {
                pc = 0x546080;
                continue;
            }
            0x546080 => {
                esi = self.m.r32(eax.wrapping_add(0xC));
                edx = self.m.r32(eax);
                self.m.w8(edx.wrapping_add(esi.wrapping_mul(1)), (0xFF) as u8);
                let addo = ecx;
                { let v = (self.m.r32(eax.wrapping_add(0xC)).wrapping_add(ecx)); self.m.w32(eax.wrapping_add(0xC), v); }
                fl_a = self.m.r32(eax.wrapping_add(0xC)); fl_b = addo;
                fl_a = (((self.m.r8(eax.wrapping_add(0xC)) as u32) & (ecx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x546080; continue; }
                pc = 0x546091;
                continue;
            }
            0x546091 => {
                ecx = self.m.r32(eax);
                edx = self.m.r32(eax.wrapping_add(0xC));
                esi = (esi & !0xFFFF) | (((self.m.r16(esp.wrapping_add(8)) as u32)) & 0xFFFF);
                self.m.w16(ecx.wrapping_add(edx.wrapping_mul(1)), ((esi & 0xFFFF)) as u16);
                let addo = 2;
                { let v = (self.m.r32(eax.wrapping_add(0xC)).wrapping_add(2)); self.m.w32(eax.wrapping_add(0xC), v); }
                fl_a = self.m.r32(eax.wrapping_add(0xC)); fl_b = addo;
                ecx = self.m.r32(eax.wrapping_add(0xC));
                self.m.w32(eax.wrapping_add(8), (ecx));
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

    /// WA 0x5460b0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5460b0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5460B0, 0);
        let mut pc = 0x5460B0u32;
        loop {
            match pc {
            0x5460B0 => {
                ecx = (ecx & !0xFF) | ((3) & 0xFF);
                fl_a = (((self.m.r8(eax.wrapping_add(0xC)) as u32) & (ecx & 0xFF)) & 0xFF); fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == 0 { pc = 0x5460D2; continue; }
                pc = 0x5460B8;
                continue;
            }
            0x5460B8 => {
                edx = 1;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5460C0;
                continue;
            }
            0x5460C0 => {
                edi = self.m.r32(eax.wrapping_add(0xC));
                esi = self.m.r32(eax);
                self.m.w8(esi.wrapping_add(edi.wrapping_mul(1)), (0xFF) as u8);
                let addo = edx;
                { let v = (self.m.r32(eax.wrapping_add(0xC)).wrapping_add(edx)); self.m.w32(eax.wrapping_add(0xC), v); }
                fl_a = self.m.r32(eax.wrapping_add(0xC)); fl_b = addo;
                fl_a = (((self.m.r8(eax.wrapping_add(0xC)) as u32) & (ecx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5460C0; continue; }
                pc = 0x5460D1;
                continue;
            }
            0x5460D1 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5460D2;
                continue;
            }
            0x5460D2 => {
                ecx = self.m.r32(eax);
                edx = self.m.r32(eax.wrapping_add(0xC));
                esi = self.m.r32(esp.wrapping_add(8));
                self.m.w32(ecx.wrapping_add(edx.wrapping_mul(1)), (esi));
                let addo = 4;
                { let v = (self.m.r32(eax.wrapping_add(0xC)).wrapping_add(4)); self.m.w32(eax.wrapping_add(0xC), v); }
                fl_a = self.m.r32(eax.wrapping_add(0xC)); fl_b = addo;
                ecx = self.m.r32(eax.wrapping_add(0xC));
                self.m.w32(eax.wrapping_add(8), (ecx));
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

    /// WA 0x5460f0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5460f0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5460F0, 0);
        let mut pc = 0x5460F0u32;
        loop {
            match pc {
            0x5460F0 => {
                eax = (eax & !0xFF) | ((3) & 0xFF);
                fl_a = (((self.m.r8(esi.wrapping_add(0xC)) as u32) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x546112; continue; }
                pc = 0x5460F7;
                continue;
            }
            0x5460F7 => {
                ecx = 1;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x546100;
                continue;
            }
            0x546100 => {
                ebx = self.m.r32(esi.wrapping_add(0xC));
                edx = self.m.r32(esi);
                self.m.w8(edx.wrapping_add(ebx.wrapping_mul(1)), (0xFF) as u8);
                let addo = ecx;
                { let v = (self.m.r32(esi.wrapping_add(0xC)).wrapping_add(ecx)); self.m.w32(esi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = addo;
                fl_a = (((self.m.r8(esi.wrapping_add(0xC)) as u32) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x546100; continue; }
                pc = 0x546111;
                continue;
            }
            0x546111 => {
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x546112;
                continue;
            }
            0x546112 => {
                ecx = self.m.r32(esi);
                eax = self.m.r32(esp.wrapping_add(4));
                let addo = self.m.r32(esi.wrapping_add(0xC));
                ecx = ecx.wrapping_add(self.m.r32(esi.wrapping_add(0xC)));
                fl_a = ecx; fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x546123);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x546123); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5460F0, 0x546123);
                let addo = edi;
                { let v = (self.m.r32(esi.wrapping_add(0xC)).wrapping_add(edi)); self.m.w32(esi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0xC));
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esi.wrapping_add(8), (eax));
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x546140 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_546140(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x546140, 0);
        let mut pc = 0x546140u32;
        loop {
            match pc {
            0x546140 => {
                ecx = self.m.r32(edx.wrapping_add(0xC));
                edx = self.m.r32(edx);
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x546163; continue; }
                pc = 0x54614B;
                continue;
            }
            0x54614B => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x546150;
                continue;
            }
            0x546150 => {
                esi = (self.m.r8(edx) as u32);
                eax = eax.rotate_left(3 & 31);
                fl_a = eax; fl_b = 0;
                fl_a = ecx; fl_b = 1;
                ecx = ecx.wrapping_sub(1);
                let addo = esi;
                eax = eax.wrapping_add(esi);
                fl_a = eax; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) > 0 { pc = 0x546150; continue; }
                pc = 0x546162;
                continue;
            }
            0x546162 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x546163;
                continue;
            }
            0x546163 => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x546170 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_546170(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x546170, 0);
        let mut pc = 0x546170u32;
        loop {
            match pc {
            0x546170 => {
                edx = self.m.r32(esp.wrapping_add(4));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                fl_a = 0; fl_b = 0;
                esi = 0;
                fl_a = 0; fl_b = 0;
                ecx = 0;
                fl_a = 0; fl_b = 0;
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esp.wrapping_add(0x1C)); fl_b = eax;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x54621F; continue; }
                pc = 0x546189;
                continue;
            }
            0x546189 => {
                edi = self.m.r32(edx);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x546190;
                continue;
            }
            0x546190 => {
                edx = self.m.r32(esp.wrapping_add(0x20));
                ebp = self.m.r32(edx.wrapping_add(ebx.wrapping_mul(8)));
                fl_a = eax; fl_b = ebp;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5461B5; continue; }
                pc = 0x54619B;
                continue;
            }
            0x54619B => {
                pc = 0x5461A0;
                continue;
            }
            0x5461A0 => {
                edx = (self.m.r8(edi.wrapping_add(eax.wrapping_mul(1))) as u32);
                esi = esi.rotate_left(3 & 31);
                fl_a = esi; fl_b = 0;
                let addo = edx;
                esi = esi.wrapping_add(edx);
                fl_a = esi; fl_b = addo;
                ecx = ecx.rotate_left(3 & 31);
                fl_a = ecx; fl_b = 0;
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                fl_a = eax; fl_b = ebp;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5461A0; continue; }
                pc = 0x5461B5;
                continue;
            }
            0x5461B5 => {
                edx = self.m.r32(esp.wrapping_add(0x20));
                edx = self.m.r32(edx.wrapping_add(ebx.wrapping_mul(8)).wrapping_add(4));
                ecx = ecx.rotate_left(3 & 31);
                fl_a = ecx; fl_b = 0;
                ebp = (edx & 0xFF);
                let addo = ebp;
                ecx = ecx.wrapping_add(ebp);
                fl_a = ecx; fl_b = addo;
                fl_c = (edx >> (8 - 1)) & 1;
                edx = (edx >> (8 & 31));
                fl_a = edx; fl_b = 0;
                ecx = ecx.rotate_left(3 & 31);
                fl_a = ecx; fl_b = 0;
                ebp = (edx & 0xFF);
                let addo = ebp;
                ecx = ecx.wrapping_add(ebp);
                fl_a = ecx; fl_b = addo;
                fl_c = (edx >> (8 - 1)) & 1;
                edx = (edx >> (8 & 31));
                fl_a = edx; fl_b = 0;
                ecx = ecx.rotate_left(3 & 31);
                fl_a = ecx; fl_b = 0;
                ebp = (edx & 0xFF);
                let addo = ebp;
                ecx = ecx.wrapping_add(ebp);
                fl_a = ecx; fl_b = addo;
                ebp = (self.m.r8(edi.wrapping_add(eax.wrapping_mul(1))) as u32);
                esi = esi.rotate_left(3 & 31);
                fl_a = esi; fl_b = 0;
                let addo = ebp;
                esi = esi.wrapping_add(ebp);
                fl_a = esi; fl_b = addo;
                ebp = (self.m.r8(edi.wrapping_add(eax.wrapping_mul(1)).wrapping_add(1)) as u32);
                esi = esi.rotate_left(3 & 31);
                fl_a = esi; fl_b = 0;
                let addo = ebp;
                esi = esi.wrapping_add(ebp);
                fl_a = esi; fl_b = addo;
                ebp = (self.m.r8(edi.wrapping_add(eax.wrapping_mul(1)).wrapping_add(2)) as u32);
                esi = esi.rotate_left(3 & 31);
                fl_a = esi; fl_b = 0;
                let addo = ebp;
                esi = esi.wrapping_add(ebp);
                fl_a = esi; fl_b = addo;
                ebp = (self.m.r8(edi.wrapping_add(eax.wrapping_mul(1)).wrapping_add(3)) as u32);
                esi = esi.rotate_left(3 & 31);
                fl_a = esi; fl_b = 0;
                let addo = ebp;
                esi = esi.wrapping_add(ebp);
                fl_a = esi; fl_b = addo;
                edx = ((edx >> 8) & 0xFF);
                ecx = ecx.rotate_left(3 & 31);
                fl_a = ecx; fl_b = 0;
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                fl_a = ebx; fl_b = self.m.r32(esp.wrapping_add(0x24));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x546190; continue; }
                pc = 0x54621A;
                continue;
            }
            0x54621A => {
                edx = self.m.r32(esp.wrapping_add(0x14));
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x54621F;
                continue;
            }
            0x54621F => {
                edi = self.m.r32(edx.wrapping_add(0xC));
                fl_a = eax; fl_b = edi;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x546245; continue; }
                pc = 0x546226;
                continue;
            }
            0x546226 => {
                ebx = self.m.r32(edx);
                pc = 0x546230;
                continue;
            }
            0x546230 => {
                edx = (self.m.r8(ebx.wrapping_add(eax.wrapping_mul(1))) as u32);
                esi = esi.rotate_left(3 & 31);
                fl_a = esi; fl_b = 0;
                let addo = edx;
                esi = esi.wrapping_add(edx);
                fl_a = esi; fl_b = addo;
                ecx = ecx.rotate_left(3 & 31);
                fl_a = ecx; fl_b = 0;
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                fl_a = eax; fl_b = edi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x546230; continue; }
                pc = 0x546245;
                continue;
            }
            0x546245 => {
                eax = self.m.r32(esp.wrapping_add(0x14));
                edx = self.m.r32(esp.wrapping_add(0x18));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(eax, (esi));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(edx, (ecx));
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

    /// WA 0x546260 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_546260(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x546260, 0);
        let mut pc = 0x546260u32;
        loop {
            match pc {
            0x546260 => {
                let addo = 1;
                { let v = (self.m.r32(eax.wrapping_add(0x600)).wrapping_add(1)); self.m.w32(eax.wrapping_add(0x600), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x600)); fl_b = addo;
                ecx = self.m.r32(eax.wrapping_add(0x600));
                edx = ecx;
                edx = edx & 0x3F;
                fl_a = edx; fl_b = 0;
                edx = edx.wrapping_add(edx.wrapping_mul(2));
                fl_a = self.m.r32(eax.wrapping_add(edx.wrapping_mul(8)).wrapping_add(0x14)); fl_b = 0;
                if fl_a != fl_b { pc = 0x546260; continue; }
                pc = 0x54627C;
                continue;
            }
            0x54627C => {
                edx = self.m.r32(esp.wrapping_add(4));
                ecx = ecx & 0x3F;
                fl_a = ecx; fl_b = 0;
                ecx = ecx.wrapping_add(ecx.wrapping_mul(2));
                self.m.w32(eax.wrapping_add(ecx.wrapping_mul(8)).wrapping_add(4), (edx));
                ecx = self.m.r32(eax.wrapping_add(0x600));
                edx = self.m.r32(esp.wrapping_add(8));
                ecx = ecx & 0x3F;
                fl_a = ecx; fl_b = 0;
                ecx = ecx.wrapping_add(ecx.wrapping_mul(2));
                self.m.w32(eax.wrapping_add(ecx.wrapping_mul(8)).wrapping_add(8), (edx));
                ecx = self.m.r32(eax.wrapping_add(0x600));
                ecx = ecx & 0x3F;
                fl_a = ecx; fl_b = 0;
                ecx = ecx.wrapping_add(ecx.wrapping_mul(2));
                self.m.w32(eax.wrapping_add(ecx.wrapping_mul(8)), (esi));
                ecx = self.m.r32(eax.wrapping_add(0x600));
                ecx = ecx & 0x3F;
                fl_a = ecx; fl_b = 0;
                edx = ecx.wrapping_add(ecx.wrapping_mul(2));
                ecx = self.m.r32(esp.wrapping_add(0xC));
                self.m.w32(eax.wrapping_add(edx.wrapping_mul(8)).wrapping_add(0xC), (ecx));
                edx = self.m.r32(eax.wrapping_add(0x600));
                ecx = edx;
                ecx = ecx & 0x3F;
                fl_a = ecx; fl_b = 0;
                ecx = ecx.wrapping_add(ecx.wrapping_mul(2));
                self.m.w32(eax.wrapping_add(ecx.wrapping_mul(8)).wrapping_add(0x10), (edx));
                ecx = self.m.r32(eax.wrapping_add(0x600));
                ecx = ecx & 0x3F;
                fl_a = ecx; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = ecx.wrapping_add(ecx.wrapping_mul(2));
                ecx = self.m.r32(esp.wrapping_add(0x10));
                self.m.w32(eax.wrapping_add(edx.wrapping_mul(8)).wrapping_add(0x14), (ecx));
                if fl_a == 0 { pc = 0x5462EF; continue; }
                pc = 0x5462EB;
                continue;
            }
            0x5462EB => {
                let addo = 1;
                { let v = (self.m.r32(esi.wrapping_add(8)).wrapping_add(1)); self.m.w32(esi.wrapping_add(8), v); }
                fl_a = self.m.r32(esi.wrapping_add(8)); fl_b = addo;
                pc = 0x5462EF;
                continue;
            }
            0x5462EF => {
                eax = self.m.r32(eax.wrapping_add(0x600));
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x546300 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_546300(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x546300, 0);
        let mut pc = 0x546300u32;
        loop {
            match pc {
            0x546300 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(8));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(eax.wrapping_add(0x604));
                esi = self.m.r32(esi.wrapping_add(0x24));
                fl_a = self.m.r32(esi.wrapping_add(0xF38C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x54634D; continue; }
                pc = 0x546318;
                continue;
            }
            0x546318 => {
                eax = self.m.r32(eax.wrapping_add(0x604));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(eax.wrapping_add(0x24));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(ecx.wrapping_add(0xF38C));
                ecx = self.m.r32(eax.wrapping_add(0x77B8));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x20));
                fl_c = ((ecx as u64) >> (32 - 16)) as u32 & 1;
                ecx = ecx.wrapping_shl(0x10 & 31);
                fl_a = ecx; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x20));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x8CEC;
                eax = eax.wrapping_add(0x8CEC);
                fl_a = eax; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x546348);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5430f0(&mut r) { self.gen_bt.push(0x546348); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x546300, 0x546348);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x54634D => {
                self.m.w32(edx, (0x10000));
                self.m.w32(ecx, (0));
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

    /// WA 0x546360 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_546360(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x546360, 0);
        let mut pc = 0x546360u32;
        loop {
            match pc {
            0x546360 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                fl_a = esi; fl_b = 0x10000;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x54637A; continue; }
                pc = 0x546375;
                continue;
            }
            0x546375 => {
                esi = 0x10000;
                pc = 0x54637A;
                continue;
            }
            0x54637A => {
                eax = self.m.r32(ebp.wrapping_add(0x14));
                ecx = self.m.r32(ebp.wrapping_add(0x10));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x14);
                edx = esp.wrapping_add(0x18);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x546390);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546300(&mut r) { self.gen_bt.push(0x546390); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x546360, 0x546390);
                eax = self.m.r32(esp.wrapping_add(8));
                edx = self.m.r32(edi.wrapping_add(0x604));
                ecx = self.m.r32(edx.wrapping_add(8));
                ebx = self.m.r32(ecx);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                { let p = (eax as i32 as i64) * (self.m.r32(esp.wrapping_add(0x10)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_add(8));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = self.m.r32(ebp.wrapping_add(0xC));
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(ebx.wrapping_add(0x10));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5463C0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5463C0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x546360, 0x5463C0);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5463CC; continue; }
                pc = 0x5463C4;
                continue;
            }
            0x5463C4 => {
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
            0x5463CC => {
                ecx = self.m.r32(ebp.wrapping_add(0x10));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_add(0x14));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ebp.wrapping_add(0x18));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5463E0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546260(&mut r) { self.gen_bt.push(0x5463E0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x546360, 0x5463E0);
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

    /// WA 0x5463f0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5463f0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5463F0, 0);
        let mut pc = 0x5463F0u32;
        loop {
            match pc {
            0x5463F0 => {
                eax = self.m.r32(esi);
                eax = self.m.r32(eax);
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                ecx = esp;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(8);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x546404);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x546404); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5463F0, 0x546404);
                ecx = self.m.r32(esp);
                edx = self.m.r32(esp.wrapping_add(4));
                eax = self.m.r32(esp.wrapping_add(0x10));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x14));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x24));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x546421);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546360(&mut r) { self.gen_bt.push(0x546421); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5463F0, 0x546421);
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                eax = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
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

    /// WA 0x546430 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_546430(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x546430, 0);
        let mut pc = 0x546430u32;
        loop {
            match pc {
            0x546430 => {
                edx = self.m.r32(esp.wrapping_add(8));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0xC));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x20));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x546447);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546360(&mut r) { self.gen_bt.push(0x546447); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x546430, 0x546447);
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                eax = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x546450 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_546450(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x546450, 0);
        let mut pc = 0x546450u32;
        loop {
            match pc {
            0x546450 => {
                eax = self.m.r32(esi);
                eax = self.m.r32(eax);
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                ecx = esp;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(8);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x546464);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x546464); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x546450, 0x546464);
                ecx = self.m.r32(esp);
                edx = self.m.r32(esp.wrapping_add(4));
                eax = self.m.r32(esp.wrapping_add(0x10));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x14));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x24));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x546481);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546360(&mut r) { self.gen_bt.push(0x546481); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x546450, 0x546481);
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

    /// WA 0x546490 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_546490(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x546490, 0);
        let mut pc = 0x546490u32;
        loop {
            match pc {
            0x546490 => {
                eax = edx;
                eax = eax & 0x3F;
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_add(eax.wrapping_mul(2));
                fl_a = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(8)).wrapping_add(0x10)); fl_b = edx;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx.wrapping_add(eax.wrapping_mul(8));
                if fl_a != fl_b { pc = 0x5464D8; continue; }
                pc = 0x5464A2;
                continue;
            }
            0x5464A2 => {
                eax = self.m.r32(esi.wrapping_add(0x14));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5464D8; continue; }
                pc = 0x5464A9;
                continue;
            }
            0x5464A9 => {
                ecx = self.m.r32(ecx.wrapping_add(0x604));
                ecx = self.m.r32(ecx.wrapping_add(8));
                edx = self.m.r32(ecx);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(0x28));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5464BA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5464BA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x546490, 0x5464BA);
                self.m.w32(esi.wrapping_add(0x14), (0));
                eax = self.m.r32(esi);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5464D1; continue; }
                pc = 0x5464C7;
                continue;
            }
            0x5464C7 => {
                let addo = 0xFFFFFFFF;
                { let v = (self.m.r32(eax.wrapping_add(8)).wrapping_add(0xFFFFFFFF)); self.m.w32(eax.wrapping_add(8), v); }
                fl_a = self.m.r32(eax.wrapping_add(8)); fl_b = addo;
                self.m.w32(esi, (0));
                pc = 0x5464D1;
                continue;
            }
            0x5464D1 => {
                eax = 1;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5464D8 => {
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

    /// WA 0x5464e0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5464e0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5464E0, 0);
        let mut pc = 0x5464E0u32;
        loop {
            match pc {
            0x5464E0 => {
                fl_a = esp; fl_b = 0x14;
                esp = esp.wrapping_sub(0x14);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x1C));
                eax = self.m.r32(ebp.wrapping_add(0x604));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(eax.wrapping_add(8));
                esi = ebp.wrapping_add(0x14);
                self.m.w32(esp.wrapping_add(0x10), (0x40));
                pc = 0x546500;
                continue;
            }
            0x546500 => {
                eax = self.m.r32(esi);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x546599; continue; }
                pc = 0x54650A;
                continue;
            }
            0x54650A => {
                edx = self.m.r32(edi);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(0x24));
                ecx = edi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x546514);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x546514); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5464E0, 0x546514);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x54653E; continue; }
                pc = 0x546518;
                continue;
            }
            0x546518 => {
                edx = self.m.r32(edi);
                eax = self.m.r32(esi);
                edx = self.m.r32(edx.wrapping_add(0x28));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x546524);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x546524); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5464E0, 0x546524);
                self.m.w32(esi, (0));
                eax = self.m.r32(esi.wrapping_sub(0x14));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x546599; continue; }
                pc = 0x546531;
                continue;
            }
            0x546531 => {
                let addo = 0xFFFFFFFF;
                { let v = (self.m.r32(eax.wrapping_add(8)).wrapping_add(0xFFFFFFFF)); self.m.w32(eax.wrapping_add(8), v); }
                fl_a = self.m.r32(eax.wrapping_add(8)); fl_b = addo;
                self.m.w32(esi.wrapping_sub(0x14), (0));
                pc = 0x546599;
                continue;
            }
            0x54653E => {
                ecx = self.m.r32(esi.wrapping_sub(0x14));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x546557; continue; }
                pc = 0x546545;
                continue;
            }
            0x546545 => {
                edx = self.m.r32(ecx);
                eax = esi.wrapping_sub(0x10);
                ebp = eax.wrapping_add(4);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx);
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x546553);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x546553); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5464E0, 0x546553);
                ebp = self.m.r32(esp.wrapping_add(0x24));
                pc = 0x546557;
                continue;
            }
            0x546557 => {
                ecx = self.m.r32(esi.wrapping_sub(0xC));
                edx = self.m.r32(esi.wrapping_sub(0x10));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x28);
                edx = esp.wrapping_add(0x20);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54656D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546300(&mut r) { self.gen_bt.push(0x54656D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5464E0, 0x54656D);
                eax = self.m.r32(esi.wrapping_sub(8));
                { let p = (eax as i32 as i64) * (self.m.r32(esp.wrapping_add(0x14)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edi);
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = self.m.r32(eax.wrapping_add(0x20));
                ecx = edi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x546588);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x546588); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5464E0, 0x546588);
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                eax = self.m.r32(edi);
                edx = self.m.r32(esi);
                eax = self.m.r32(eax.wrapping_add(0x14));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x546599);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x546599); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5464E0, 0x546599);
                pc = 0x546599;
                continue;
            }
            0x546599 => {
                let addo = 0x18;
                esi = esi.wrapping_add(0x18);
                fl_a = esi; fl_b = addo;
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x10)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(0x10), v); }
                if fl_a != fl_b { pc = 0x546500; continue; }
                pc = 0x5465A7;
                continue;
            }
            0x5465A7 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5465b0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5465b0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5465B0, 0);
        let mut pc = 0x5465B0u32;
        loop {
            match pc {
            0x5465B0 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = 0;
                fl_a = 0; fl_b = 0;
                edi = edi | 0xFFFFFFFF;
                fl_a = edi; fl_b = 0;
                fl_a = self.m.r32(ecx.wrapping_add(8)); fl_b = ebx;
                self.m.w32(ecx, (0x669CF4));
                if fl_a == fl_b { pc = 0x546631; continue; }
                pc = 0x5465C3;
                continue;
            }
            0x5465C3 => {
                eax = self.m.r32(ecx.wrapping_add(4));
                eax = self.m.r32(eax.wrapping_add(0xC));
                let addo = 0x18;
                eax = eax.wrapping_add(0x18);
                fl_a = eax; fl_b = addo;
                esi = edi.wrapping_add(0x11);
                pc = 0x5465D0;
                continue;
            }
            0x5465D0 => {
                fl_a = self.m.r32(eax.wrapping_sub(4)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x5465E7; continue; }
                pc = 0x5465D5;
                continue;
            }
            0x5465D5 => {
                fl_a = self.m.r32(eax.wrapping_sub(0x18)); fl_b = ecx;
                if fl_a != fl_b { pc = 0x5465E7; continue; }
                pc = 0x5465DA;
                continue;
            }
            0x5465DA => {
                edx = self.m.r32(eax.wrapping_sub(0x18));
                fl_a = edx; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5465E7; continue; }
                pc = 0x5465E1;
                continue;
            }
            0x5465E1 => {
                let addo = edi;
                { let v = (self.m.r32(edx.wrapping_add(8)).wrapping_add(edi)); self.m.w32(edx.wrapping_add(8), v); }
                fl_a = self.m.r32(edx.wrapping_add(8)); fl_b = addo;
                self.m.w32(eax.wrapping_sub(0x18), (ebx));
                pc = 0x5465E7;
                continue;
            }
            0x5465E7 => {
                fl_a = self.m.r32(eax.wrapping_add(0x14)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x5465FB; continue; }
                pc = 0x5465EC;
                continue;
            }
            0x5465EC => {
                fl_a = self.m.r32(eax); fl_b = ecx;
                if fl_a != fl_b { pc = 0x5465FB; continue; }
                pc = 0x5465F0;
                continue;
            }
            0x5465F0 => {
                edx = self.m.r32(eax);
                fl_a = edx; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5465FB; continue; }
                pc = 0x5465F6;
                continue;
            }
            0x5465F6 => {
                let addo = edi;
                { let v = (self.m.r32(edx.wrapping_add(8)).wrapping_add(edi)); self.m.w32(edx.wrapping_add(8), v); }
                fl_a = self.m.r32(edx.wrapping_add(8)); fl_b = addo;
                self.m.w32(eax, (ebx));
                pc = 0x5465FB;
                continue;
            }
            0x5465FB => {
                fl_a = self.m.r32(eax.wrapping_add(0x2C)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x546612; continue; }
                pc = 0x546600;
                continue;
            }
            0x546600 => {
                fl_a = self.m.r32(eax.wrapping_add(0x18)); fl_b = ecx;
                if fl_a != fl_b { pc = 0x546612; continue; }
                pc = 0x546605;
                continue;
            }
            0x546605 => {
                edx = self.m.r32(eax.wrapping_add(0x18));
                fl_a = edx; fl_b = ebx;
                if fl_a == fl_b { pc = 0x546612; continue; }
                pc = 0x54660C;
                continue;
            }
            0x54660C => {
                let addo = edi;
                { let v = (self.m.r32(edx.wrapping_add(8)).wrapping_add(edi)); self.m.w32(edx.wrapping_add(8), v); }
                fl_a = self.m.r32(edx.wrapping_add(8)); fl_b = addo;
                self.m.w32(eax.wrapping_add(0x18), (ebx));
                pc = 0x546612;
                continue;
            }
            0x546612 => {
                fl_a = self.m.r32(eax.wrapping_add(0x44)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x546629; continue; }
                pc = 0x546617;
                continue;
            }
            0x546617 => {
                fl_a = self.m.r32(eax.wrapping_add(0x30)); fl_b = ecx;
                if fl_a != fl_b { pc = 0x546629; continue; }
                pc = 0x54661C;
                continue;
            }
            0x54661C => {
                edx = self.m.r32(eax.wrapping_add(0x30));
                fl_a = edx; fl_b = ebx;
                if fl_a == fl_b { pc = 0x546629; continue; }
                pc = 0x546623;
                continue;
            }
            0x546623 => {
                let addo = edi;
                { let v = (self.m.r32(edx.wrapping_add(8)).wrapping_add(edi)); self.m.w32(edx.wrapping_add(8), v); }
                fl_a = self.m.r32(edx.wrapping_add(8)); fl_b = addo;
                self.m.w32(eax.wrapping_add(0x30), (ebx));
                pc = 0x546629;
                continue;
            }
            0x546629 => {
                let addo = 0x60;
                eax = eax.wrapping_add(0x60);
                fl_a = eax; fl_b = addo;
                fl_a = esi; fl_b = 1;
                esi = esi.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x5465D0; continue; }
                pc = 0x546631;
                continue;
            }
            0x546631 => {
                fl_a = self.m.r32(ecx.wrapping_add(0xC)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x546675; continue; }
                pc = 0x546636;
                continue;
            }
            0x546636 => {
                edx = self.m.r32(ecx.wrapping_add(4));
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(edx.wrapping_add(0x8140)); fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x546675; continue; }
                pc = 0x546643;
                continue;
            }
            0x546643 => {
                eax = 0x7F20;
                pc = 0x546650;
                continue;
            }
            0x546650 => {
                edx = self.m.r32(ecx.wrapping_add(4));
                fl_a = (((self.m.r8(eax.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(0xC)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x546664; continue; }
                pc = 0x546659;
                continue;
            }
            0x546659 => {
                fl_a = self.m.r32(eax.wrapping_add(edx.wrapping_mul(1))); fl_b = ecx;
                if fl_a != fl_b { pc = 0x546664; continue; }
                pc = 0x54665E;
                continue;
            }
            0x54665E => {
                self.m.w32(eax.wrapping_add(edx.wrapping_mul(1)), (ebx));
                let addo = edi;
                { let v = (self.m.r32(ecx.wrapping_add(0xC)).wrapping_add(edi)); self.m.w32(ecx.wrapping_add(0xC), v); }
                fl_a = self.m.r32(ecx.wrapping_add(0xC)); fl_b = addo;
                pc = 0x546664;
                continue;
            }
            0x546664 => {
                edx = self.m.r32(ecx.wrapping_add(4));
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                let addo = 0x24;
                eax = eax.wrapping_add(0x24);
                fl_a = eax; fl_b = addo;
                fl_a = esi; fl_b = self.m.r32(edx.wrapping_add(0x8140));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x546650; continue; }
                pc = 0x546675;
                continue;
            }
            0x546675 => {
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

    /// WA 0x546680 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_546680(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x546680, 0);
        let mut pc = 0x546680u32;
        loop {
            match pc {
            0x546680 => {
                eax = self.m.r32(ecx.wrapping_add(0x10));
                ecx = self.m.r32(eax.wrapping_add(0x84));
                edx = self.m.r32(esp.wrapping_add(4));
                self.m.w32(edx, (ecx));
                eax = self.m.r32(eax.wrapping_add(0x88));
                ecx = self.m.r32(esp.wrapping_add(8));
                self.m.w32(ecx, (eax));
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5466a0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5466a0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5466A0, 0);
        let mut pc = 0x5466A0u32;
        loop {
            match pc {
            0x5466A0 => {
                eax = self.m.r32(ecx.wrapping_add(0x10));
                edx = self.m.r32(eax.wrapping_add(0x38));
                eax = self.m.r32(esp.wrapping_add(4));
                self.m.w32(eax, (edx));
                ecx = self.m.r32(ecx.wrapping_add(0x10));
                edx = self.m.r32(ecx.wrapping_add(0x3C));
                eax = self.m.r32(esp.wrapping_add(8));
                self.m.w32(eax, (edx));
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5466c0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5466c0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5466C0, 0);
        let mut pc = 0x5466C0u32;
        loop {
            match pc {
            0x5466C0 => {
                eax = 0;
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60ABD8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x14));
                ecx = self.m.r32(eax.wrapping_add(0x2C));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x18));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5466EB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5625a0(&mut r) { self.gen_bt.push(0x5466EB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5466C0, 0x5466EB);
                ebx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (ebx));
                edi = self.m.r32(esi.wrapping_add(0x24));
                { let v = 0x30; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi, (0x669D00));
                self.m.w32(esi.wrapping_add(0x20), (0xD));
                self.m.w32(esi.wrapping_add(0xB30), (ebx));
                self.m.w32(esi.wrapping_add(0x1C), (0x1A));
                self.m.w32(esi.wrapping_add(0x18), (ebx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x546718);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x546718); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5466C0, 0x546718);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                ecx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(eax, (ecx));
                self.m.w32(eax.wrapping_add(4), (ecx));
                self.m.w32(eax.wrapping_add(8), (ecx));
                self.m.w32(eax.wrapping_add(0xC), (ecx));
                edx = self.m.r32(edi.wrapping_add(0x68));
                ecx = self.m.r32(esp.wrapping_add(0xC));
                self.m.w32(eax.wrapping_add(8), (ebx));
                self.m.w32(eax.wrapping_add(0xC), (esi));
                self.m.w32(eax, (edx));
                self.m.w32(eax.wrapping_add(4), (0x1A));
                self.m.w32(edi.wrapping_add(0x68), (eax));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = esi;
                esi = self.m.r32(esp);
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

    /// HandleMessage (vtable slot 2; the viewer's render message 3)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_546760(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x546760, 0);
        let mut pc = 0x546760u32;
        loop {
            match pc {
            0x546760 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                eax = self.m.r32(ebp.wrapping_add(0xC));
                fl_a = esp; fl_b = 0xC;
                esp = esp.wrapping_sub(0xC);
                fl_a = eax; fl_b = 3;
                eax = eax.wrapping_sub(3);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = ecx;
                if fl_a == fl_b { pc = 0x5468F4; continue; }
                pc = 0x54677A;
                continue;
            }
            0x54677A => {
                fl_a = eax; fl_b = 2;
                eax = eax.wrapping_sub(2);
                if fl_a == fl_b { pc = 0x546859; continue; }
                pc = 0x546783;
                continue;
            }
            0x546783 => {
                fl_a = eax; fl_b = 0x51;
                eax = eax.wrapping_sub(0x51);
                if fl_a != fl_b { pc = 0x54697D; continue; }
                pc = 0x54678C;
                continue;
            }
            0x54678C => {
                ecx = self.m.r32(ebx.wrapping_add(0xB30));
                fl_a = ecx; fl_b = 0x40;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x54697D; continue; }
                pc = 0x54679B;
                continue;
            }
            0x54679B => {
                eax = self.m.r32(ebp.wrapping_add(0x14));
                ecx = ecx.wrapping_mul(0x2C);
                edx = self.m.r32(eax);
                self.m.w32(ecx.wrapping_add(ebx.wrapping_mul(1)).wrapping_add(0x30), (edx));
                ecx = self.m.r32(ebx.wrapping_add(0xB30));
                edx = self.m.r32(eax.wrapping_add(4));
                ecx = ecx.wrapping_mul(0x2C);
                self.m.w32(ecx.wrapping_add(ebx.wrapping_mul(1)).wrapping_add(0x34), (edx));
                ecx = self.m.r32(ebx.wrapping_add(0xB30));
                edx = self.m.r32(eax.wrapping_add(8));
                ecx = ecx.wrapping_mul(0x2C);
                self.m.w32(ecx.wrapping_add(ebx.wrapping_mul(1)).wrapping_add(0x38), (edx));
                ecx = self.m.r32(ebx.wrapping_add(0xB30));
                edx = self.m.r32(eax.wrapping_add(0xC));
                ecx = ecx.wrapping_mul(0x2C);
                self.m.w32(ecx.wrapping_add(ebx.wrapping_mul(1)).wrapping_add(0x3C), (edx));
                ecx = self.m.r32(ebx.wrapping_add(0xB30));
                edx = self.m.r32(eax.wrapping_add(0x10));
                ecx = ecx.wrapping_mul(0x2C);
                self.m.w32(ecx.wrapping_add(ebx.wrapping_mul(1)).wrapping_add(0x40), (edx));
                ecx = self.m.r32(ebx.wrapping_add(0xB30));
                edx = self.m.r32(eax.wrapping_add(0x14));
                ecx = ecx.wrapping_mul(0x2C);
                self.m.w32(ecx.wrapping_add(ebx.wrapping_mul(1)).wrapping_add(0x44), (edx));
                ecx = self.m.r32(ebx.wrapping_add(0xB30));
                edx = self.m.r32(eax.wrapping_add(0x18));
                ecx = ecx.wrapping_mul(0x2C);
                self.m.w32(ecx.wrapping_add(ebx.wrapping_mul(1)).wrapping_add(0x48), (edx));
                ecx = self.m.r32(ebx.wrapping_add(0xB30));
                edx = self.m.r32(eax.wrapping_add(0x20));
                ecx = ecx.wrapping_mul(0x2C);
                self.m.w32(ecx.wrapping_add(ebx.wrapping_mul(1)).wrapping_add(0x4C), (edx));
                ecx = self.m.r32(ebx.wrapping_add(0xB30));
                edx = self.m.r32(eax.wrapping_add(0x24));
                ecx = ecx.wrapping_mul(0x2C);
                self.m.w32(ecx.wrapping_add(ebx.wrapping_mul(1)).wrapping_add(0x50), (edx));
                ecx = self.m.r32(ebx.wrapping_add(0xB30));
                edx = self.m.r32(eax.wrapping_add(0x28));
                ecx = ecx.wrapping_mul(0x2C);
                self.m.w32(ecx.wrapping_add(ebx.wrapping_mul(1)).wrapping_add(0x54), (edx));
                ecx = self.m.r32(ebx.wrapping_add(0xB30));
                edx = self.m.r32(eax.wrapping_add(0x1C));
                let addo = 2;
                ecx = ecx.wrapping_add(2);
                fl_a = ecx; fl_b = addo;
                ecx = ecx.wrapping_mul(0x2C);
                self.m.w32(ecx.wrapping_add(ebx.wrapping_mul(1)), (edx));
                let addo = 1;
                { let v = (self.m.r32(ebx.wrapping_add(0xB30)).wrapping_add(1)); self.m.w32(ebx.wrapping_add(0xB30), v); }
                fl_a = self.m.r32(ebx.wrapping_add(0xB30)); fl_b = addo;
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
            0x546859 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ebx.wrapping_add(0xB30)); fl_b = esi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x546895; continue; }
                pc = 0x546863;
                continue;
            }
            0x546863 => {
                eax = ebx.wrapping_add(0x4C);
                pc = 0x546866;
                continue;
            }
            0x546866 => {
                ecx = self.m.r32(eax.wrapping_add(8));
                let addo = ecx;
                { let v = (self.m.r32(eax).wrapping_add(ecx)); self.m.w32(eax, v); }
                fl_a = self.m.r32(eax); fl_b = addo;
                ecx = self.m.r32(eax.wrapping_sub(0x10));
                let addo = ecx;
                { let v = (self.m.r32(eax.wrapping_sub(0x18)).wrapping_add(ecx)); self.m.w32(eax.wrapping_sub(0x18), v); }
                fl_a = self.m.r32(eax.wrapping_sub(0x18)); fl_b = addo;
                edi = self.m.r32(eax.wrapping_sub(8));
                edx = self.m.r32(eax.wrapping_sub(0xC));
                let addo = edx;
                { let v = (self.m.r32(eax.wrapping_sub(0x14)).wrapping_add(edx)); self.m.w32(eax.wrapping_sub(0x14), v); }
                fl_a = self.m.r32(eax.wrapping_sub(0x14)); fl_b = addo;
                let addo = ecx;
                edi = edi.wrapping_add(ecx);
                fl_a = edi; fl_b = addo;
                ecx = self.m.r32(eax.wrapping_sub(4));
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                self.m.w32(eax.wrapping_sub(0x10), (edi));
                self.m.w32(eax.wrapping_sub(0xC), (ecx));
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                let addo = 0x2C;
                eax = eax.wrapping_add(0x2C);
                fl_a = eax; fl_b = addo;
                fl_a = esi; fl_b = self.m.r32(ebx.wrapping_add(0xB30));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x546866; continue; }
                pc = 0x546895;
                continue;
            }
            0x546895 => {
                fl_a = self.m.r32(ebx.wrapping_add(0xB30)); fl_b = 0;
                self.m.w32(esp.wrapping_add(0x10), (0));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x54697D; continue; }
                pc = 0x5468AA;
                continue;
            }
            0x5468AA => {
                edx = ebx.wrapping_add(0x4C);
                pc = 0x5468B0;
                continue;
            }
            0x5468B0 => {
                eax = self.m.r32(edx);
                fl_a = eax; fl_b = self.m.r32(edx.wrapping_add(4));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5468D7; continue; }
                pc = 0x5468B7;
                continue;
            }
            0x5468B7 => {
                let addo = 0xFFFFFFFF;
                { let v = (self.m.r32(ebx.wrapping_add(0xB30)).wrapping_add(0xFFFFFFFF)); self.m.w32(ebx.wrapping_add(0xB30), v); }
                fl_a = self.m.r32(ebx.wrapping_add(0xB30)); fl_b = addo;
                eax = self.m.r32(ebx.wrapping_add(0xB30));
                eax = eax.wrapping_mul(0x2C);
                esi = eax.wrapping_add(ebx.wrapping_mul(1)).wrapping_add(0x30);
                edi = edx.wrapping_sub(0x1C);
                ecx = 0xB;
                { let n = ecx.wrapping_mul(4); if edi != esi && edi.wrapping_sub(esi) < n { while ecx != 0 { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); ecx -= 1; } } else { self.m.copy(edi, esi, n); esi = esi.wrapping_add(n); edi = edi.wrapping_add(n); ecx = 0; } }
                pc = 0x5468DF;
                continue;
            }
            0x5468D7 => {
                let addo = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x10)).wrapping_add(1)); self.m.w32(esp.wrapping_add(0x10), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = addo;
                let addo = 0x2C;
                edx = edx.wrapping_add(0x2C);
                fl_a = edx; fl_b = addo;
                pc = 0x5468DF;
                continue;
            }
            0x5468DF => {
                ecx = self.m.r32(esp.wrapping_add(0x10));
                fl_a = ecx; fl_b = self.m.r32(ebx.wrapping_add(0xB30));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5468B0; continue; }
                pc = 0x5468EB;
                continue;
            }
            0x5468EB => {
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
            0x5468F4 => {
                fl_a = self.m.r32(ebx.wrapping_add(0xB30)); fl_b = 0;
                self.m.w32(esp.wrapping_add(0x10), (0));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x54697D; continue; }
                pc = 0x546905;
                continue;
            }
            0x546905 => {
                esi = ebx.wrapping_add(0x4C);
                pc = 0x546910;
                continue;
            }
            0x546910 => {
                edi = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(edi.wrapping_add(0x8154));
                eax = self.m.r32(esi.wrapping_add(8));
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = self.m.r32(esi);
                eax = eax.wrapping_add(self.m.r32(esi));
                fl_a = eax; fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(4));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x546967; continue; }
                pc = 0x54692C;
                continue;
            }
            0x54692C => {
                edx = self.m.r32(esi.wrapping_add(0xC));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_sub(0xC));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = self.m.r32(esi.wrapping_sub(0x14));
                eax = eax.wrapping_add(self.m.r32(esi.wrapping_sub(0x14)));
                fl_a = eax; fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                eax = self.m.r32(esi.wrapping_sub(0x10));
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                ecx = self.m.r32(edi.wrapping_add(0x524));
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = self.m.r32(esi.wrapping_sub(0x18));
                eax = eax.wrapping_add(self.m.r32(esi.wrapping_sub(0x18)));
                fl_a = eax; fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_sub(0x1C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x24));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x546967);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_542060(&mut r) { self.gen_bt.push(0x546967); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x546760, 0x546967);
                pc = 0x546967;
                continue;
            }
            0x546967 => {
                eax = self.m.r32(esp.wrapping_add(0x10));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = 0x2C;
                esi = esi.wrapping_add(0x2C);
                fl_a = esi; fl_b = addo;
                fl_a = eax; fl_b = self.m.r32(ebx.wrapping_add(0xB30));
                self.m.w32(esp.wrapping_add(0x10), (eax));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x546910; continue; }
                pc = 0x54697D;
                continue;
            }
            0x54697D => {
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

    /// WA 0x546990 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_546990(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x546990, 0);
        let mut pc = 0x546990u32;
        loop {
            match pc {
            0x546990 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                self.m.w32(esi, (0x669D1C));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54699E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_562820(&mut r) { self.gen_bt.push(0x54699E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x546990, 0x54699E);
                fl_a = (((self.m.r8(esp.wrapping_add(8)) as u32) & 1) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5469AE; continue; }
                pc = 0x5469A5;
                continue;
            }
            0x5469A5 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5469AB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x5469AB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x546990, 0x5469AB);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x5469AE;
                continue;
            }
            0x5469AE => {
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

    /// WA 0x5469c0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5469c0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5469C0, 0);
        let mut pc = 0x5469C0u32;
        loop {
            match pc {
            0x5469C0 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                eax = self.m.r32(ebp.wrapping_add(8));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(ebp.wrapping_add(0xC));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5469D8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_562640(&mut r) { self.gen_bt.push(0x5469D8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5469C0, 0x5469D8);
                self.m.w32(esi, (0x669D1C));
                let addo = 1;
                { let v = (self.m.r32(edi.wrapping_add(0xC)).wrapping_add(1)); self.m.w32(edi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(edi.wrapping_add(0xC)); fl_b = addo;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = esi;
                esi = self.m.r32(esp);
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

    /// WA 0x5469f0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5469f0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5469F0, 0);
        let mut pc = 0x5469F0u32;
        loop {
            match pc {
            0x5469F0 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(8));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5469FB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_562710(&mut r) { self.gen_bt.push(0x5469FB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5469F0, 0x5469FB);
                eax = self.m.r32(esi);
                ecx = self.m.r32(esi.wrapping_add(0xC));
                self.m.w8(eax.wrapping_add(ecx.wrapping_mul(1)), (2) as u8);
                let addo = 1;
                { let v = (self.m.r32(esi.wrapping_add(0xC)).wrapping_add(1)); self.m.w32(esi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0xC));
                self.m.w32(esi.wrapping_add(8), (eax));
                eax = 1;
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

    /// WA 0x546a30 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_546a30(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x546A30, 0);
        let mut pc = 0x546A30u32;
        loop {
            match pc {
            0x546A30 => {
                edx = self.m.r32(ecx.wrapping_add(0x2C));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(8));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(edx.wrapping_add(0x24));
                ecx = (self.m.r8(edi.wrapping_add(0x44C)) as u32);
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x546A75; continue; }
                pc = 0x546A4A;
                continue;
            }
            0x546A4A => {
                esi = edx.wrapping_add(0x4B3C);
                edx = edi.wrapping_add(0x450);
                pc = 0x546A56;
                continue;
            }
            0x546A56 => {
                edi = (((self.m.r8(edx) as u32) as u8 as i8 as i32) as u32);
                fl_a = edi; fl_b = ebx;
                if fl_a != fl_b { pc = 0x546A62; continue; }
                pc = 0x546A5D;
                continue;
            }
            0x546A5D => {
                fl_a = self.m.r32(esi); fl_b = 0;
                if fl_a != fl_b { pc = 0x546A7D; continue; }
                pc = 0x546A62;
                continue;
            }
            0x546A62 => {
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = 0xBB8;
                edx = edx.wrapping_add(0xBB8);
                fl_a = edx; fl_b = addo;
                let addo = 0x51C;
                esi = esi.wrapping_add(0x51C);
                fl_a = esi; fl_b = addo;
                fl_a = eax; fl_b = ecx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x546A56; continue; }
                pc = 0x546A75;
                continue;
            }
            0x546A75 => {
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
            0x546A7D => {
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
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x546a90 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_546a90(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x546A90, 0);
        let mut pc = 0x546A90u32;
        loop {
            match pc {
            0x546A90 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0xC));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0xC));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(ebp);
                ecx = ebx;
                fl_a = ecx; fl_b = edi;
                ecx = ecx.wrapping_sub(edi);
                eax = ecx;
                edx = 0x1999;
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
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
                fl_a = eax; fl_b = esi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x546AC0; continue; }
                pc = 0x546ABE;
                continue;
            }
            0x546ABE => {
                esi = eax;
                pc = 0x546AC0;
                continue;
            }
            0x546AC0 => {
                eax = ecx;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = eax; fl_b = esi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x546ADD; continue; }
                pc = 0x546ACB;
                continue;
            }
            0x546ACB => {
                fl_a = ebx; fl_b = edi;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x546AD1; continue; }
                pc = 0x546ACF;
                continue;
            }
            0x546ACF => {
                fl_a = 0; fl_b = esi;
                esi = 0u32.wrapping_sub(esi);
                pc = 0x546AD1;
                continue;
            }
            0x546AD1 => {
                let addo = esi;
                edi = edi.wrapping_add(esi);
                fl_a = edi; fl_b = addo;
                self.m.w32(ebp, (edi));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x546ADD => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ebp, (ebx));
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

    /// WA 0x546af0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_546af0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x546AF0, 0);
        let mut pc = 0x546AF0u32;
        loop {
            match pc {
            0x546AF0 => {
                ecx = self.m.r32(eax.wrapping_add(0x2C));
                fl_a = self.m.r32(ecx.wrapping_add(0x98AC)); fl_b = 0;
                if fl_a == fl_b { pc = 0x546AFF; continue; }
                pc = 0x546AFC;
                continue;
            }
            0x546AFC => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x546AFF => {
                edx = ecx;
                self.m.w32(edx.wrapping_add(0x98A4), (0));
                ecx = self.m.r32(eax.wrapping_add(0x2C));
                eax = 1;
                self.m.w32(ecx.wrapping_add(0x98A0), (eax));
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x546b20 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_546b20(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x546B20, 0);
        let mut pc = 0x546B20u32;
        loop {
            match pc {
            0x546B20 => {
                eax = self.m.r32(eax.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(0x98A4)); fl_b = 0;
                if fl_a != fl_b { pc = 0x546B45; continue; }
                pc = 0x546B2C;
                continue;
            }
            0x546B2C => {
                fl_a = self.m.r32(eax.wrapping_add(0x98AC)); fl_b = 0;
                if fl_a != fl_b { pc = 0x546B45; continue; }
                pc = 0x546B35;
                continue;
            }
            0x546B35 => {
                self.m.w32(eax.wrapping_add(0x98A0), (1));
                eax = 1;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x546B45 => {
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

    /// WA 0x546b50 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_546b50(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x546B50, 0);
        let mut pc = 0x546B50u32;
        loop {
            match pc {
            0x546B50 => {
                eax = self.m.r32(edx.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = (((self.m.r8(ecx.wrapping_add(0xF348)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x546B6F; continue; }
                pc = 0x546B5F;
                continue;
            }
            0x546B5F => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(eax.wrapping_add(0x5CC));
                fl_a = esi; fl_b = self.m.r32(ecx.wrapping_add(0xF344));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x546B75; continue; }
                pc = 0x546B6F;
                continue;
            }
            0x546B6F => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x546B75 => {
                fl_a = self.m.r32(eax.wrapping_add(0x98B0)); fl_b = 0;
                if fl_a != fl_b { pc = 0x546B6F; continue; }
                pc = 0x546B7E;
                continue;
            }
            0x546B7E => {
                fl_a = self.m.r32(eax.wrapping_add(8)); fl_b = 0;
                if fl_a != fl_b { pc = 0x546B89; continue; }
                pc = 0x546B84;
                continue;
            }
            0x546B84 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x546B89 => {
                ecx = self.m.r32(eax.wrapping_add(8));
                eax = self.m.r32(esp.wrapping_add(0xC));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x10));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x10));
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x14));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x546BA9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x546BA9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x546B50, 0x546BA9);
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x546bb0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_546bb0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x546BB0, 0);
        let mut pc = 0x546BB0u32;
        loop {
            match pc {
            0x546BB0 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(eax.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = (((self.m.r8(ecx.wrapping_add(0xF348)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a != fl_b { pc = 0x546BCF; continue; }
                pc = 0x546BC1;
                continue;
            }
            0x546BC1 => {
                edx = self.m.r32(eax.wrapping_add(0x5CC));
                fl_a = edx; fl_b = self.m.r32(ecx.wrapping_add(0xF344));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x546BD7; continue; }
                pc = 0x546BCF;
                continue;
            }
            0x546BCF => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x18);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x546BD7 => {
                fl_a = self.m.r32(eax.wrapping_add(0x98B0)); fl_b = 0;
                if fl_a != fl_b { pc = 0x546BCF; continue; }
                pc = 0x546BE0;
                continue;
            }
            0x546BE0 => {
                edi = self.m.r32(eax.wrapping_add(0xC));
                fl_a = edi & edi; fl_b = 0;
                if fl_a != 0 { pc = 0x546BEE; continue; }
                pc = 0x546BE7;
                continue;
            }
            0x546BE7 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x18);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x546BEE => {
                eax = self.m.r32(esp.wrapping_add(0x1C));
                ecx = self.m.r32(esp.wrapping_add(0x18));
                edx = self.m.r32(esp.wrapping_add(0x10));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x14));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x28));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x546C0D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546360(&mut r) { self.gen_bt.push(0x546C0D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x546BB0, 0x546C0D);
                eax = eax | 0x40000000;
                fl_a = eax; fl_b = 0;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x18);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x546c20 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_546c20(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x546C20, 0);
        let mut pc = 0x546C20u32;
        loop {
            match pc {
            0x546C20 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(eax.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = (((self.m.r8(ecx.wrapping_add(0xF348)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a != fl_b { pc = 0x546C3F; continue; }
                pc = 0x546C31;
                continue;
            }
            0x546C31 => {
                edx = self.m.r32(eax.wrapping_add(0x5CC));
                fl_a = edx; fl_b = self.m.r32(ecx.wrapping_add(0xF344));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x546C47; continue; }
                pc = 0x546C3F;
                continue;
            }
            0x546C3F => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x546C47 => {
                fl_a = self.m.r32(eax.wrapping_add(0x98B0)); fl_b = 0;
                if fl_a != fl_b { pc = 0x546C3F; continue; }
                pc = 0x546C50;
                continue;
            }
            0x546C50 => {
                eax = self.m.r32(eax.wrapping_add(0xC));
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x546C5C; continue; }
                pc = 0x546C57;
                continue;
            }
            0x546C57 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x546C5C => {
                ecx = self.m.r32(esp.wrapping_add(0x14));
                edx = self.m.r32(esp.wrapping_add(0x10));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x10));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x546C72);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546450(&mut r) { self.gen_bt.push(0x546C72); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x546C20, 0x546C72);
                eax = eax | 0x40000000;
                fl_a = eax; fl_b = 0;
                edi = self.m.r32(esp);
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

    /// WA 0x546c80 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_546c80(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x546C80, 0);
        let mut pc = 0x546C80u32;
        loop {
            match pc {
            0x546C80 => {
                edx = self.m.r32(ecx.wrapping_add(0x2C));
                fl_a = self.m.r32(edx.wrapping_add(8)); fl_b = 0;
                if fl_a != fl_b { pc = 0x546C8C; continue; }
                pc = 0x546C89;
                continue;
            }
            0x546C89 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x546C8C => {
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x546C89; continue; }
                pc = 0x546C90;
                continue;
            }
            0x546C90 => {
                fl_a = eax & 0x40000000; fl_b = 0;
                if fl_a == 0 { pc = 0x546CBF; continue; }
                pc = 0x546C97;
                continue;
            }
            0x546C97 => {
                edx = self.m.r32(edx.wrapping_add(0xC));
                eax = eax & 0xBFFFFFFF;
                fl_a = eax; fl_b = 0;
                ecx = eax;
                eax = eax & 0x3F;
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_add(eax.wrapping_mul(2));
                fl_a = self.m.r32(edx.wrapping_add(eax.wrapping_mul(8)).wrapping_add(0x10)); fl_b = ecx;
                eax = edx.wrapping_add(eax.wrapping_mul(8));
                if fl_a != fl_b { pc = 0x546C89; continue; }
                pc = 0x546CB0;
                continue;
            }
            0x546CB0 => {
                fl_a = self.m.r32(eax.wrapping_add(0x14)); fl_b = 0;
                if fl_a == fl_b { pc = 0x546C89; continue; }
                pc = 0x546CB6;
                continue;
            }
            0x546CB6 => {
                self.m.w32(eax.wrapping_add(0xC), (esi));
                eax = 1;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x546CBF => {
                ecx = edx;
                ecx = self.m.r32(ecx.wrapping_add(8));
                edx = self.m.r32(ecx);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(0x20));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x546CCD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x546CCD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x546C80, 0x546CCD);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x546cd0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_546cd0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x546CD0, 0);
        let mut pc = 0x546CD0u32;
        loop {
            match pc {
            0x546CD0 => {
                edx = self.m.r32(ecx.wrapping_add(0x2C));
                fl_a = self.m.r32(edx.wrapping_add(8)); fl_b = 0;
                if fl_a != fl_b { pc = 0x546CDC; continue; }
                pc = 0x546CD9;
                continue;
            }
            0x546CD9 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x546CDC => {
                fl_a = eax & 0x40000000; fl_b = 0;
                if fl_a == 0 { pc = 0x546D08; continue; }
                pc = 0x546CE3;
                continue;
            }
            0x546CE3 => {
                edx = self.m.r32(edx.wrapping_add(0xC));
                eax = eax & 0xBFFFFFFF;
                fl_a = eax; fl_b = 0;
                ecx = eax;
                eax = eax & 0x3F;
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_add(eax.wrapping_mul(2));
                fl_a = self.m.r32(edx.wrapping_add(eax.wrapping_mul(8)).wrapping_add(0x10)); fl_b = ecx;
                eax = edx.wrapping_add(eax.wrapping_mul(8));
                if fl_a != fl_b { pc = 0x546D02; continue; }
                pc = 0x546CFC;
                continue;
            }
            0x546CFC => {
                fl_a = self.m.r32(eax.wrapping_add(0x14)); fl_b = 0;
                if fl_a != fl_b { pc = 0x546CD9; continue; }
                pc = 0x546D02;
                continue;
            }
            0x546D02 => {
                eax = 1;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x546D08 => {
                ecx = edx;
                ecx = self.m.r32(ecx.wrapping_add(8));
                edx = self.m.r32(ecx);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(0x24));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x546D15);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x546D15); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x546CD0, 0x546D15);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x546d20 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_546d20(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x546D20, 0);
        let mut pc = 0x546D20u32;
        loop {
            match pc {
            0x546490 => {
                eax = edx;
                eax = eax & 0x3F;
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_add(eax.wrapping_mul(2));
                fl_a = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(8)).wrapping_add(0x10)); fl_b = edx;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx.wrapping_add(eax.wrapping_mul(8));
                if fl_a != fl_b { pc = 0x5464D8; continue; }
                pc = 0x5464A2;
                continue;
            }
            0x5464A2 => {
                eax = self.m.r32(esi.wrapping_add(0x14));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5464D8; continue; }
                pc = 0x5464A9;
                continue;
            }
            0x5464A9 => {
                ecx = self.m.r32(ecx.wrapping_add(0x604));
                ecx = self.m.r32(ecx.wrapping_add(8));
                edx = self.m.r32(ecx);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(0x28));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5464BA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5464BA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x546D20, 0x5464BA);
                self.m.w32(esi.wrapping_add(0x14), (0));
                eax = self.m.r32(esi);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5464D1; continue; }
                pc = 0x5464C7;
                continue;
            }
            0x5464C7 => {
                let addo = 0xFFFFFFFF;
                { let v = (self.m.r32(eax.wrapping_add(8)).wrapping_add(0xFFFFFFFF)); self.m.w32(eax.wrapping_add(8), v); }
                fl_a = self.m.r32(eax.wrapping_add(8)); fl_b = addo;
                self.m.w32(esi, (0));
                pc = 0x5464D1;
                continue;
            }
            0x5464D1 => {
                eax = 1;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5464D8 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x546D20 => {
                eax = self.m.r32(ecx.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(8)); fl_b = 0;
                if fl_a != fl_b { pc = 0x546D2C; continue; }
                pc = 0x546D29;
                continue;
            }
            0x546D29 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x546D2C => {
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x546D29; continue; }
                pc = 0x546D30;
                continue;
            }
            0x546D30 => {
                fl_a = edx & 0x40000000; fl_b = 0;
                if fl_a == 0 { pc = 0x546D46; continue; }
                pc = 0x546D38;
                continue;
            }
            0x546D38 => {
                edx = edx & 0xBFFFFFFF;
                fl_a = edx; fl_b = 0;
                ecx = self.m.r32(eax.wrapping_add(0xC));
                pc = 0x546490;
                continue;
            }
            0x546D46 => {
                ecx = self.m.r32(eax.wrapping_add(8));
                eax = self.m.r32(ecx);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(eax.wrapping_add(0x28));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x546D51);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x546D51); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x546D20, 0x546D51);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x546d60 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_546d60(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x546D60, 0);
        let mut pc = 0x546D60u32;
        loop {
            match pc {
            0x546D60 => {
                eax = self.m.r32(edx.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = (((self.m.r8(ecx.wrapping_add(0xF348)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x546D7F; continue; }
                pc = 0x546D6F;
                continue;
            }
            0x546D6F => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(eax.wrapping_add(0x5CC));
                fl_a = esi; fl_b = self.m.r32(ecx.wrapping_add(0xF344));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x546D85; continue; }
                pc = 0x546D7F;
                continue;
            }
            0x546D7F => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x546D85 => {
                fl_a = self.m.r32(eax.wrapping_add(8)); fl_b = 0;
                if fl_a != fl_b { pc = 0x546D90; continue; }
                pc = 0x546D8B;
                continue;
            }
            0x546D8B => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x546D90 => {
                ecx = self.m.r32(eax.wrapping_add(8));
                edx = self.m.r32(ecx);
                eax = self.m.r32(esp.wrapping_add(4));
                edx = self.m.r32(edx.wrapping_add(0xC));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x546DAD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x546DAD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x546D60, 0x546DAD);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x546db0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_546db0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x546DB0, 0);
        let mut pc = 0x546DB0u32;
        loop {
            match pc {
            0x546DB0 => {
                eax = self.m.r32(eax.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = (((self.m.r8(ecx.wrapping_add(0xF348)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a != fl_b { pc = 0x546DCE; continue; }
                pc = 0x546DC0;
                continue;
            }
            0x546DC0 => {
                edx = self.m.r32(eax.wrapping_add(0x5CC));
                fl_a = edx; fl_b = self.m.r32(ecx.wrapping_add(0xF344));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x546DD5; continue; }
                pc = 0x546DCE;
                continue;
            }
            0x546DCE => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x546DD5 => {
                edi = self.m.r32(eax.wrapping_add(0xC));
                fl_a = edi & edi; fl_b = 0;
                if fl_a != 0 { pc = 0x546DE2; continue; }
                pc = 0x546DDC;
                continue;
            }
            0x546DDC => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x546DE2 => {
                eax = self.m.r32(esp.wrapping_add(0x14));
                ecx = self.m.r32(esp.wrapping_add(0x10));
                edx = self.m.r32(esp.wrapping_add(0xC));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x10));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x10000;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x546E02);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546360(&mut r) { self.gen_bt.push(0x546E02); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x546DB0, 0x546E02);
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                eax = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                eax = eax | 0x40000000;
                fl_a = eax; fl_b = 0;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x546e20 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_546e20(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x546E20, 0);
        let mut pc = 0x546E20u32;
        loop {
            match pc {
            0x546E20 => {
                edx = self.m.r32(ecx.wrapping_add(0x2C));
                eax = self.m.r32(edx.wrapping_add(0x8140));
                fl_a = eax; fl_b = 0x10;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x546E33; continue; }
                pc = 0x546E2E;
                continue;
            }
            0x546E2E => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x546E33 => {
                fl_a = self.m.r32(edx.wrapping_add(8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x546E2E; continue; }
                pc = 0x546E39;
                continue;
            }
            0x546E39 => {
                eax = eax.wrapping_add(eax.wrapping_mul(8));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(8));
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                self.m.w32(eax.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x7F00), (esi));
                edx = self.m.r32(ecx.wrapping_add(0x2C));
                esi = self.m.r32(esp.wrapping_add(0xC));
                self.m.w32(eax.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x7F04), (esi));
                edx = self.m.r32(ecx.wrapping_add(0x2C));
                esi = self.m.r32(esp.wrapping_add(0x10));
                self.m.w32(eax.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x7F08), (esi));
                edx = self.m.r32(ecx.wrapping_add(0x2C));
                esi = self.m.r32(esp.wrapping_add(0x14));
                self.m.w32(eax.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x7F0C), (esi));
                edx = self.m.r32(ecx.wrapping_add(0x2C));
                self.m.w32(eax.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x7F10), (0));
                edx = self.m.r32(ecx.wrapping_add(0x2C));
                self.m.w8(eax.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x7F14), (0) as u8);
                ecx = self.m.r32(ecx.wrapping_add(0x2C));
                eax = 1;
                let addo = eax;
                { let v = (self.m.r32(ecx.wrapping_add(0x8140)).wrapping_add(eax)); self.m.w32(ecx.wrapping_add(0x8140), v); }
                fl_a = self.m.r32(ecx.wrapping_add(0x8140)); fl_b = addo;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x546eb0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_546eb0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x546EB0, 0);
        let mut pc = 0x546EB0u32;
        loop {
            match pc {
            0x546EB0 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(edx.wrapping_add(0x2C));
                eax = self.m.r32(esi.wrapping_add(0x8140));
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                ecx = eax.wrapping_add(eax.wrapping_mul(8));
                let addo = ecx;
                ecx = ecx.wrapping_add(ecx);
                fl_a = ecx; fl_b = addo;
                let addo = ecx;
                ecx = ecx.wrapping_add(ecx);
                fl_a = ecx; fl_b = addo;
                self.m.w8(ecx.wrapping_add(esi.wrapping_mul(1)).wrapping_add(0x7F14), (1) as u8);
                esi = self.m.r32(edx.wrapping_add(0x2C));
                eax = eax.wrapping_add(eax.wrapping_mul(8)).wrapping_add(0x1FC8);
                self.m.w32(esi.wrapping_add(eax.wrapping_mul(4)), (0));
                eax = self.m.r32(edx.wrapping_add(0x2C));
                esi = self.m.r32(esp.wrapping_add(8));
                self.m.w32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x7F18), (esi));
                eax = self.m.r32(esp.wrapping_add(0xC));
                edx = self.m.r32(edx.wrapping_add(0x2C));
                self.m.w32(ecx.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x7F1C), (eax));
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

    /// WA 0x546f10 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_546f10(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x546F10, 0);
        let mut pc = 0x546F10u32;
        loop {
            match pc {
            0x546F10 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(edx.wrapping_add(0x2C));
                eax = self.m.r32(edi.wrapping_add(0x8140));
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                ecx = eax.wrapping_add(eax.wrapping_mul(8));
                let addo = ecx;
                ecx = ecx.wrapping_add(ecx);
                fl_a = ecx; fl_b = addo;
                let addo = ecx;
                ecx = ecx.wrapping_add(ecx);
                fl_a = ecx; fl_b = addo;
                self.m.w8(ecx.wrapping_add(edi.wrapping_mul(1)).wrapping_add(0x7F14), (1) as u8);
                edi = self.m.r32(edx.wrapping_add(0x2C));
                eax = eax.wrapping_add(eax.wrapping_mul(8)).wrapping_add(0x1FC8);
                self.m.w32(edi.wrapping_add(eax.wrapping_mul(4)), (esi));
                edx = self.m.r32(edx.wrapping_add(0x2C));
                eax = ecx.wrapping_add(edx.wrapping_mul(1));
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
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x546F54);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x546F54); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x546F10, 0x546F54);
                let addo = 1;
                { let v = (self.m.r32(esi.wrapping_add(0xC)).wrapping_add(1)); self.m.w32(esi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = addo;
                eax = 1;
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

    /// WA 0x546f70 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_546f70(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x546F70, 0);
        let mut pc = 0x546F70u32;
        loop {
            match pc {
            0x546F70 => {
                fl_a = esp; fl_b = 0x42C;
                esp = esp.wrapping_sub(0x42C);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x438));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0;
                fl_a = 0; fl_b = 0;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx.wrapping_add(0x13);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x546F8C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x546F8C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x546F70, 0x546F8C);
                self.m.w32(esp.wrapping_add(0x28), (eax));
                eax = self.m.r32(esp.wrapping_add(0x450));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                esi = 0;
                fl_a = 0; fl_b = 0;
                ecx = eax;
                fl_c = (((ecx as i32) >> (1 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (1 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (esi));
                self.m.w32(esp.wrapping_add(0x24), (ecx));
                self.m.w32(esp.wrapping_add(0x18), (esi));
                self.m.w32(esp.wrapping_add(0x20), (6));
                pc = 0x546FC4;
                continue;
            }
            0x546FC0 => {
                ecx = self.m.r32(esp.wrapping_add(0x24));
                pc = 0x546FC4;
                continue;
            }
            0x546FC4 => {
                eax = 0x66666667;
                { let p = (eax as i32 as i64) * (self.m.r32(esp.wrapping_add(0x18)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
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
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                ecx = self.m.r32(esp.wrapping_add(0x44C));
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = eax;
                ecx = eax;
                edi = eax;
                fl_c = (((eax as i32) >> (6 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (6 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                eax = eax & 0x3FF;
                fl_a = eax; fl_b = 0;
                let addo = 0x100;
                eax = eax.wrapping_add(0x100);
                fl_a = eax; fl_b = addo;
                ebx = eax;
                edx = edx & 0x3F;
                fl_a = edx; fl_b = 0;
                fl_c = (((ecx as i32) >> (6 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (6 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                fl_c = ((edx as u64) >> (32 - 10)) as u32 & 1;
                edx = edx.wrapping_shl(0xA & 31);
                fl_a = edx; fl_b = 0;
                ecx = ecx & 0x3FF;
                fl_a = ecx; fl_b = 0;
                esi = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x6A1860));
                eax = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x6A1864));
                ecx = self.m.r32(ebx.wrapping_mul(4).wrapping_add(0x6A1860));
                fl_a = eax; fl_b = esi;
                eax = eax.wrapping_sub(esi);
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x1C), (esi));
                esi = eax;
                eax = self.m.r32(ebx.wrapping_mul(4).wrapping_add(0x6A1864));
                let addo = self.m.r32(esp.wrapping_add(0x1C));
                esi = esi.wrapping_add(self.m.r32(esp.wrapping_add(0x1C)));
                fl_a = esi; fl_b = addo;
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                esi = esi.wrapping_mul(self.m.r32(esp.wrapping_add(0x454)));
                edi = edi & 0x3F;
                fl_a = edi; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                fl_c = ((edi as u64) >> (32 - 10)) as u32 & 1;
                edi = edi.wrapping_shl(0xA & 31);
                fl_a = edi; fl_b = 0;
                { let p = (eax as i32 as i64) * (edi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                let addo = self.m.r32(esp.wrapping_add(0x444));
                esi = esi.wrapping_add(self.m.r32(esp.wrapping_add(0x444)));
                fl_a = esi; fl_b = addo;
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                edi = eax;
                eax = self.m.r32(esp.wrapping_add(0x448));
                let addo = ecx;
                edi = edi.wrapping_add(ecx);
                fl_a = edi; fl_b = addo;
                edi = edi.wrapping_mul(self.m.r32(esp.wrapping_add(0x454)));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = self.m.r32(ebp.wrapping_add(0x2C));
                ecx = self.m.r32(edx.wrapping_add(0x20));
                edx = self.m.r32(ecx);
                fl_a = eax; fl_b = edi;
                eax = eax.wrapping_sub(edi);
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(0x1C));
                fl_c = (((esi as i32) >> (16 - 1)) as u32) & 1;
                esi = (((esi as i32) >> (0x10 & 31)) as u32);
                fl_a = esi; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x547080);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x547080); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x546F70, 0x547080);
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x2C), (eax));
                if fl_a == 0 { pc = 0x547187; continue; }
                pc = 0x54708C;
                continue;
            }
            0x54708C => {
                eax = self.m.r32(ebp.wrapping_add(0x2C));
                edi = self.m.r32(eax.wrapping_add(0x5CC));
                let addo = self.m.r32(eax.wrapping_add(0x45EC));
                edi = edi.wrapping_add(self.m.r32(eax.wrapping_add(0x45EC)));
                fl_a = edi; fl_b = addo;
                ecx = self.m.r32(esp.wrapping_add(0x44C));
                edi = edi.wrapping_mul(0x19660D);
                edx = self.m.r32(esp.wrapping_add(0x444));
                let addo = 0x3C6EF35F;
                edi = edi.wrapping_add(0x3C6EF35F);
                fl_a = edi; fl_b = addo;
                self.m.w32(eax.wrapping_add(0x45EC), (edi));
                eax = self.m.r32(ebp.wrapping_add(0x2C));
                ebx = self.m.r32(eax.wrapping_add(0x5CC));
                let addo = self.m.r32(eax.wrapping_add(0x45EC));
                ebx = ebx.wrapping_add(self.m.r32(eax.wrapping_add(0x45EC)));
                fl_a = ebx; fl_b = addo;
                esi = ecx;
                ebx = ebx.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                ebx = ebx.wrapping_add(0x3C6EF35F);
                fl_a = ebx; fl_b = addo;
                self.m.w32(eax.wrapping_add(0x45EC), (ebx));
                eax = self.m.r32(esp.wrapping_add(0x448));
                self.m.w32(esp.wrapping_add(0x34), (eax));
                self.m.w32(esp.wrapping_add(0x30), (edx));
                fl_c = (((ecx as i32) >> (6 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (6 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                ecx = ecx & 0x3FF;
                fl_a = ecx; fl_b = 0;
                edx = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x6A1860));
                eax = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x6A1864));
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                self.m.w32(esp.wrapping_add(0x1C), (edx));
                esi = esi & 0x3F;
                fl_a = esi; fl_b = 0;
                fl_c = ((esi as u64) >> (32 - 10)) as u32 & 1;
                esi = esi.wrapping_shl(0xA & 31);
                fl_a = esi; fl_b = 0;
                { let p = (eax as i32 as i64) * (esi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = self.m.r32(esp.wrapping_add(0x1C));
                eax = eax.wrapping_add(self.m.r32(esp.wrapping_add(0x1C)));
                fl_a = eax; fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = eax.wrapping_add(eax.wrapping_mul(4));
                edi = edi & 0xFFFF;
                fl_a = edi; fl_b = 0;
                eax = edi.wrapping_add(edi.wrapping_mul(1)).wrapping_sub(0x10000);
                edi = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x6A1C60));
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                self.m.w32(esp.wrapping_add(0x38), (eax));
                eax = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x6A1C64));
                fl_a = eax; fl_b = edi;
                eax = eax.wrapping_sub(edi);
                { let p = (eax as i32 as i64) * (esi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = edi;
                eax = eax.wrapping_add(edi);
                fl_a = eax; fl_b = addo;
                ecx = eax.wrapping_add(eax.wrapping_mul(4));
                eax = self.m.r32(esp.wrapping_add(0x2C));
                self.m.w32(esp.wrapping_add(0x40), (eax));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = esp.wrapping_add(0x30);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = ebx & 0xFFFF;
                fl_a = ebx; fl_b = 0;
                edx = ecx.wrapping_add(ebx.wrapping_mul(2)).wrapping_sub(0x10000);
                ecx = self.m.r32(esp.wrapping_add(0x2C));
                { let v = 0x408; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x44), (edx));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(8));
                { let v = 0x57; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x547182);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x547182); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x546F70, 0x547182);
                let addo = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x14)).wrapping_add(1)); self.m.w32(esp.wrapping_add(0x14), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = addo;
                pc = 0x547187;
                continue;
            }
            0x547187 => {
                eax = self.m.r32(esp.wrapping_add(0x450));
                let addo = eax;
                { let v = (self.m.r32(esp.wrapping_add(0x18)).wrapping_add(eax)); self.m.w32(esp.wrapping_add(0x18), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x18)); fl_b = addo;
                fl_a = self.m.r32(esp.wrapping_add(0x20)); fl_b = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x20)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(0x20), v); }
                if fl_a != fl_b { pc = 0x546FC0; continue; }
                pc = 0x54719D;
                continue;
            }
            0x54719D => {
                eax = self.m.r32(esp.wrapping_add(0x14));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x42C;
                esp = esp.wrapping_add(0x42C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x1C);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5471b0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5471b0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5471B0, 0);
        let mut pc = 0x5471B0u32;
        loop {
            match pc {
            0x5471B0 => {
                eax = 0;
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60B748; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x10));
                eax = self.m.r32(eax.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(0x72F4)); fl_b = 0x60;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x547213; continue; }
                pc = 0x5471D6;
                continue;
            }
            0x5471D6 => {
                ecx = (((self.m.r16(edi.wrapping_add(6)) as u32) as u16 as i16 as i32) as u32);
                fl_a = ecx; fl_b = self.m.r32(eax.wrapping_add(0x5E0));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x547213; continue; }
                pc = 0x5471E2;
                continue;
            }
            0x5471E2 => {
                { let v = 0x70; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5471E9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x5471E9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5471B0, 0x5471E9);
                { let v = 0x50; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5471F5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x5471F5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5471B0, 0x5471F5);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x14), (esi));
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0xC), (0));
                if fl_a == 0 { pc = 0x547213; continue; }
                pc = 0x547208;
                continue;
            }
            0x547208 => {
                eax = self.m.r32(esp.wrapping_add(0x18));
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x547213);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_554fe0(&mut r) { self.gen_bt.push(0x547213); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5471B0, 0x547213);
                pc = 0x547213;
                continue;
            }
            0x547213 => {
                ecx = self.m.r32(esp.wrapping_add(4));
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

    /// WA 0x547230 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_547230(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x547230, 0);
        let mut pc = 0x547230u32;
        loop {
            match pc {
            0x547230 => {
                eax = 0;
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60B748; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x10));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0;
                fl_a = 0; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx.wrapping_add(0x18);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x547256);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x547256); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x547230, 0x547256);
                { let v = 0x7C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54725F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x54725F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x547230, 0x54725F);
                { let v = 0x5C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54726B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x54726B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x547230, 0x54726B);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x18), (esi));
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x10), (0));
                if fl_a == 0 { pc = 0x54729E; continue; }
                pc = 0x54727E;
                continue;
            }
            0x54727E => {
                ecx = self.m.r32(esp.wrapping_add(0x2C));
                edx = self.m.r32(esp.wrapping_add(0x28));
                eax = self.m.r32(esp.wrapping_add(0x24));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x24));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x24));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54729E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_554ca0(&mut r) { self.gen_bt.push(0x54729E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x547230, 0x54729E);
                pc = 0x54729E;
                continue;
            }
            0x54729E => {
                ecx = self.m.r32(esp.wrapping_add(8));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x1C);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5472c0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5472c0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5472C0, 0);
        let mut pc = 0x5472C0u32;
        loop {
            match pc {
            0x5472C0 => {
                fl_a = esp; fl_b = 0x14;
                esp = esp.wrapping_sub(0x14);
                edx = self.m.r32(esp.wrapping_add(0x18));
                self.m.w32(esp.wrapping_add(4), (ecx));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(4), (eax));
                eax = self.m.r32(esp.wrapping_add(0x20));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0xC), (edx));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx.wrapping_add(0x18);
                self.m.w32(esp.wrapping_add(0x14), (0));
                self.m.w32(esp.wrapping_add(0x18), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5472EF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x5472EF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5472C0, 0x5472EF);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = esp.wrapping_add(0xC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5472FA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5471b0(&mut r) { self.gen_bt.push(0x5472FA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5472C0, 0x5472FA);
                edi = self.m.r32(esp);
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

    /// WA 0x547310 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_547310(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x547310, 0);
        let mut pc = 0x547310u32;
        loop {
            match pc {
            0x547310 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60B708; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esp; fl_b = 0x20;
                esp = esp.wrapping_sub(0x20);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x34));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x44));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0;
                fl_a = 0; fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx.wrapping_add(0x18);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x547341);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x547341); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x547310, 0x547341);
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x40), (eax));
                if (fl_a as i32) <= 0 { pc = 0x547479; continue; }
                pc = 0x54734D;
                continue;
            }
            0x54734D => {
                self.m.w32(esp.wrapping_add(0x4C), (esi));
                pc = 0x547351;
                continue;
            }
            0x547351 => {
                ecx = self.m.r32(esp.wrapping_add(0x48));
                eax = self.m.r32(esp.wrapping_add(0x44));
                self.m.w32(esp.wrapping_add(0x18), (eax));
                self.m.w32(esp.wrapping_add(0x1C), (ecx));
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                eax = self.m.r32(ecx.wrapping_add(0x45F0));
                eax = eax.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                eax = eax.wrapping_add(0x3C6EF35F);
                fl_a = eax; fl_b = addo;
                self.m.w32(ecx.wrapping_add(0x45F0), (eax));
                eax = eax & 0xFFFF;
                fl_a = eax; fl_b = 0;
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                fl_a = eax; fl_b = 0x8000;
                eax = eax.wrapping_sub(0x8000);
                { let p = (eax as i32 as i64) * (ebp as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x20), (eax));
                eax = self.m.r32(ecx.wrapping_add(0x45F0));
                eax = eax.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                eax = eax.wrapping_add(0x3C6EF35F);
                fl_a = eax; fl_b = addo;
                self.m.w32(ecx.wrapping_add(0x45F0), (eax));
                eax = eax & 0xFFFF;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = 0x18000;
                eax = eax.wrapping_sub(0x18000);
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let p = (eax as i32 as i64) * (ebp as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x24), (eax));
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x45F0));
                ecx = ecx.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                ecx = ecx.wrapping_add(0x3C6EF35F);
                fl_a = ecx; fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                self.m.w32(eax.wrapping_add(0x45F0), (ecx));
                edx = (ecx & 0xFFFF);
                fl_a = edx; fl_b = 0x8000;
                eax = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                eax = eax & 0x40000;
                fl_a = eax; fl_b = 0;
                let addo = 0x54;
                eax = eax.wrapping_add(0x54);
                fl_a = eax; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x28), (eax));
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x45F0));
                ecx = ecx.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                ecx = ecx.wrapping_add(0x3C6EF35F);
                fl_a = ecx; fl_b = addo;
                self.m.w32(eax.wrapping_add(0x45F0), (ecx));
                ecx = (ecx & 0xFFFF);
                eax = 0xCCCCCCCD;
                { let p = (eax as u64) * (ecx as u64); eax = p as u32; edx = (p >> 32) as u32; fl_a = (edx != 0) as u32; fl_b = 0; }
                fl_c = (edx >> (5 - 1)) & 1;
                edx = (edx >> (5 & 31));
                fl_a = edx; fl_b = 0;
                let addo = 0x28F;
                edx = edx.wrapping_add(0x28F);
                fl_a = edx; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x2C), (edx));
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                fl_a = self.m.r32(edx.wrapping_add(0x72F8)); fl_b = 0x18;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x54746E; continue; }
                pc = 0x547433;
                continue;
            }
            0x547433 => {
                { let v = 0x74; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54743A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x54743A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x547310, 0x54743A);
                { let v = 0x54; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x547446);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x547446); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x547310, 0x547446);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x14), (esi));
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x38), (0));
                if fl_a == 0 { pc = 0x547466; continue; }
                pc = 0x547459;
                continue;
            }
            0x547459 => {
                eax = self.m.r32(esp.wrapping_add(0x40));
                edi = esp.wrapping_add(0x18);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x547466);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54f0f0(&mut r) { self.gen_bt.push(0x547466); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x547310, 0x547466);
                pc = 0x547466;
                continue;
            }
            0x547466 => {
                self.m.w32(esp.wrapping_add(0x38), (0xFFFFFFFF));
                pc = 0x54746E;
                continue;
            }
            0x54746E => {
                fl_a = self.m.r32(esp.wrapping_add(0x4C)); fl_b = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x4C)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(0x4C), v); }
                if fl_a != fl_b { pc = 0x547351; continue; }
                pc = 0x547479;
                continue;
            }
            0x547479 => {
                ecx = self.m.r32(esp.wrapping_add(0x30));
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
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x547490 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_547490(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x547490, 0);
        let mut pc = 0x547490u32;
        loop {
            match pc {
            0x547490 => {
                eax = 0;
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60B748; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x10));
                ecx = self.m.r32(eax.wrapping_add(0x2C));
                fl_a = self.m.r32(ecx.wrapping_add(0x72FC)); fl_b = 0x30;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5474F1; continue; }
                pc = 0x5474B7;
                continue;
            }
            0x5474B7 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx.wrapping_add(0x18);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5474C2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x5474C2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x547490, 0x5474C2);
                { let v = 0x78; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5474CB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x5474CB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x547490, 0x5474CB);
                { let v = 0x58; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5474D7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x5474D7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x547490, 0x5474D7);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x18), (esi));
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x10), (0));
                if fl_a == 0 { pc = 0x5474F1; continue; }
                pc = 0x5474EA;
                continue;
            }
            0x5474EA => {
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5474F1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5551d0(&mut r) { self.gen_bt.push(0x5474F1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x547490, 0x5474F1);
                pc = 0x5474F1;
                continue;
            }
            0x5474F1 => {
                ecx = self.m.r32(esp.wrapping_add(8));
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

    /// WA 0x547510 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_547510(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x547510, 0);
        let mut pc = 0x547510u32;
        loop {
            match pc {
            0x547510 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60AC06; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esp; fl_b = 0x850;
                esp = esp.wrapping_sub(0x850);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ebp.wrapping_add(8));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0;
                fl_a = 0; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx.wrapping_add(0x18);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x547542);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x547542); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x547510, 0x547542);
                ebx = self.m.r32(ebp.wrapping_add(0x18));
                fl_a = ebx; fl_b = 0x2D;
                self.m.w32(esp.wrapping_add(0x28), (eax));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x547558; continue; }
                pc = 0x54754E;
                continue;
            }
            0x54754E => {
                self.m.w32(esp.wrapping_add(0xC), (2));
                pc = 0x547564;
                continue;
            }
            0x547558 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ebx; fl_b = 0x1E;
                eax = (eax & !0xFF) | ((((fl_a as i32) >= (fl_b as i32)) as u32) & 0xFF);
                self.m.w32(esp.wrapping_add(0xC), (eax));
                pc = 0x547564;
                continue;
            }
            0x547564 => {
                eax = 0x66666667;
                { let p = (eax as i32 as i64) * (ebx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                fl_c = (((edx as i32) >> (2 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (2 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                ecx = edx;
                fl_c = (ecx >> (31 - 1)) & 1;
                ecx = (ecx >> (0x1F & 31));
                fl_a = ecx; fl_b = 0;
                ecx = edx.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(3);
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx; fl_b = edi;
                self.m.w32(esp.wrapping_add(0x24), (ecx));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x54795C; continue; }
                pc = 0x547585;
                continue;
            }
            0x547585 => {
                esi = ebx.wrapping_add(5);
                eax = 0x88888889;
                { let p = (eax as i32 as i64) * (esi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                let addo = esi;
                edx = edx.wrapping_add(esi);
                fl_a = edx; fl_b = addo;
                fl_c = (((edx as i32) >> (5 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (5 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                ebx = edx;
                fl_c = (ebx >> (31 - 1)) & 1;
                ebx = (ebx >> (0x1F & 31));
                fl_a = ebx; fl_b = 0;
                let addo = edx;
                ebx = ebx.wrapping_add(edx);
                fl_a = ebx; fl_b = addo;
                eax = 0x88888889;
                { let p = (eax as i32 as i64) * (esi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                let addo = esi;
                edx = edx.wrapping_add(esi);
                fl_a = edx; fl_b = addo;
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
                edx = self.m.r32(esp.wrapping_add(0xC));
                let addo = 0x261;
                edx = edx.wrapping_add(0x261);
                fl_a = edx; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x20), (eax));
                self.m.w32(esp.wrapping_add(0x40), (edx));
                self.m.w32(esp.wrapping_add(0x14), (edi));
                self.m.w32(esp.wrapping_add(0x10), (0x8000));
                self.m.w32(esp.wrapping_add(0x1C), (ecx));
                pc = 0x5475D0;
                continue;
            }
            0x5475D0 => {
                eax = self.m.r32(esp.wrapping_add(0x10));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ecx as i32 as i64; if d == 0 { return Err(Gap::Insn(0x5475D5)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                esi = eax;
                fl_c = (((eax as i32) >> (6 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (6 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                ecx = eax;
                ecx = ecx & 0x3FF;
                fl_a = ecx; fl_b = 0;
                edi = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x6A1C60));
                eax = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x6A1C64));
                fl_a = eax; fl_b = edi;
                eax = eax.wrapping_sub(edi);
                esi = esi & 0x3F;
                fl_a = esi; fl_b = 0;
                fl_c = ((esi as u64) >> (32 - 10)) as u32 & 1;
                esi = esi.wrapping_shl(0xA & 31);
                fl_a = esi; fl_b = 0;
                { let p = (eax as i32 as i64) * (esi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = edi;
                eax = eax.wrapping_add(edi);
                fl_a = eax; fl_b = addo;
                eax = eax.wrapping_mul(ebx);
                let addo = self.m.r32(ebp.wrapping_add(0x10));
                eax = eax.wrapping_add(self.m.r32(ebp.wrapping_add(0x10)));
                fl_a = eax; fl_b = addo;
                edi = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x6A1860));
                self.m.w32(esp.wrapping_add(0x30), (eax));
                eax = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x6A1864));
                fl_a = eax; fl_b = edi;
                eax = eax.wrapping_sub(edi);
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let p = (eax as i32 as i64) * (esi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = edi;
                eax = eax.wrapping_add(edi);
                fl_a = eax; fl_b = addo;
                edi = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x6A1C60));
                eax = eax.wrapping_mul(ebx);
                let addo = self.m.r32(ebp.wrapping_add(0x14));
                eax = eax.wrapping_add(self.m.r32(ebp.wrapping_add(0x14)));
                fl_a = eax; fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x34), (eax));
                eax = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x6A1C64));
                fl_a = eax; fl_b = edi;
                eax = eax.wrapping_sub(edi);
                { let p = (eax as i32 as i64) * (esi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = edi;
                eax = eax.wrapping_add(edi);
                fl_a = eax; fl_b = addo;
                eax = eax.wrapping_mul(self.m.r32(esp.wrapping_add(0x20)));
                edi = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x6A1860));
                self.m.w32(esp.wrapping_add(0x38), (eax));
                eax = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x6A1864));
                fl_a = eax; fl_b = edi;
                eax = eax.wrapping_sub(edi);
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let p = (eax as i32 as i64) * (esi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = edi;
                eax = eax.wrapping_add(edi);
                fl_a = eax; fl_b = addo;
                eax = eax.wrapping_mul(self.m.r32(esp.wrapping_add(0x20)));
                self.m.w32(esp.wrapping_add(0x3C), (eax));
                eax = self.m.r32(esp.wrapping_add(0x14));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = eax & 0x8000001F;
                fl_a = eax; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x54768C; continue; }
                pc = 0x547687;
                continue;
            }
            0x547687 => {
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                eax = eax | 0xFFFFFFE0;
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                pc = 0x54768C;
                continue;
            }
            0x54768C => {
                ecx = self.m.r32(ebp.wrapping_add(8));
                let addo = 0x80001;
                eax = eax.wrapping_add(0x80001);
                fl_a = eax; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x2C), (eax));
                eax = self.m.r32(ecx.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x45F0));
                ecx = ecx.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                ecx = ecx.wrapping_add(0x3C6EF35F);
                fl_a = ecx; fl_b = addo;
                self.m.w32(eax.wrapping_add(0x45F0), (ecx));
                edx = (ecx & 0xFFFF);
                eax = 0x51EB851F;
                { let p = (eax as u64) * (edx as u64); eax = p as u32; edx = (p >> 32) as u32; fl_a = (edx != 0) as u32; fl_b = 0; }
                fl_c = (edx >> (5 - 1)) & 1;
                edx = (edx >> (5 & 31));
                fl_a = edx; fl_b = 0;
                let addo = 0x666;
                edx = edx.wrapping_add(0x666);
                fl_a = edx; fl_b = addo;
                { let v = 0x78; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x48), (edx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5476D1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x5476D1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x547510, 0x5476D1);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x58; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5476E0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x5476E0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x547510, 0x5476E0);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x18), (esi));
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x864), (0));
                if fl_a == 0 { pc = 0x547703; continue; }
                pc = 0x5476F6;
                continue;
            }
            0x5476F6 => {
                eax = self.m.r32(esp.wrapping_add(0x28));
                edi = esp.wrapping_add(0x2C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x547703);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5551d0(&mut r) { self.gen_bt.push(0x547703); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x547510, 0x547703);
                pc = 0x547703;
                continue;
            }
            0x547703 => {
                eax = self.m.r32(esp.wrapping_add(0x24));
                let addo = 0x10000;
                { let v = (self.m.r32(esp.wrapping_add(0x10)).wrapping_add(0x10000)); self.m.w32(esp.wrapping_add(0x10), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = addo;
                let addo = eax;
                { let v = (self.m.r32(esp.wrapping_add(0x14)).wrapping_add(eax)); self.m.w32(esp.wrapping_add(0x14), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = addo;
                fl_a = self.m.r32(esp.wrapping_add(0x1C)); fl_b = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x1C)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(0x1C), v); }
                self.m.w32(esp.wrapping_add(0x864), (0xFFFFFFFF));
                ecx = eax;
                if fl_a != fl_b { pc = 0x5475D0; continue; }
                pc = 0x54772B;
                continue;
            }
            0x54772B => {
                ebx = self.m.r32(ebp.wrapping_add(0x18));
                esi = self.m.r32(ebp.wrapping_add(8));
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx; fl_b = edi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x54795C; continue; }
                pc = 0x54773B;
                continue;
            }
            0x54773B => {
                esi = ebx.wrapping_add(5);
                eax = 0x51EB851F;
                { let p = (eax as i32 as i64) * (esi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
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
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                eax = 0x88888889;
                { let p = (eax as i32 as i64) * (esi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                let addo = esi;
                edx = edx.wrapping_add(esi);
                fl_a = edx; fl_b = addo;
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
                edx = self.m.r32(esp.wrapping_add(0xC));
                let addo = 0x261;
                edx = edx.wrapping_add(0x261);
                fl_a = edx; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x20), (eax));
                self.m.w32(esp.wrapping_add(0x40), (edx));
                self.m.w32(esp.wrapping_add(0x10), (edi));
                self.m.w32(esp.wrapping_add(0x14), (0x8000));
                self.m.w32(esp.wrapping_add(0xC), (ecx));
                pc = 0x547792;
                continue;
            }
            0x547790 => {
                ecx = edx;
                pc = 0x547792;
                continue;
            }
            0x547792 => {
                eax = self.m.r32(esp.wrapping_add(0x14));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ecx as i32 as i64; if d == 0 { return Err(Gap::Insn(0x547797)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                esi = eax;
                fl_c = (((eax as i32) >> (6 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (6 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                ecx = eax;
                ecx = ecx & 0x3FF;
                fl_a = ecx; fl_b = 0;
                ebx = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x6A1C60));
                eax = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x6A1C64));
                fl_a = eax; fl_b = ebx;
                eax = eax.wrapping_sub(ebx);
                esi = esi & 0x3F;
                fl_a = esi; fl_b = 0;
                fl_c = ((esi as u64) >> (32 - 10)) as u32 & 1;
                esi = esi.wrapping_shl(0xA & 31);
                fl_a = esi; fl_b = 0;
                { let p = (eax as i32 as i64) * (esi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                edi = eax;
                eax = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x6A1864));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x6A1860));
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                self.m.w32(esp.wrapping_add(0x18), (edx));
                { let p = (eax as i32 as i64) * (esi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x6A1C60));
                let addo = ebx;
                edi = edi.wrapping_add(ebx);
                fl_a = edi; fl_b = addo;
                ebx = eax;
                edi = edi.wrapping_mul(self.m.r32(esp.wrapping_add(0x1C)));
                let addo = self.m.r32(esp.wrapping_add(0x18));
                ebx = ebx.wrapping_add(self.m.r32(esp.wrapping_add(0x18)));
                fl_a = ebx; fl_b = addo;
                eax = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x6A1C64));
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                ebx = ebx.wrapping_mul(self.m.r32(esp.wrapping_add(0x1C)));
                self.m.w32(esp.wrapping_add(0x18), (edx));
                { let p = (eax as i32 as i64) * (esi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = self.m.r32(esp.wrapping_add(0x18));
                eax = eax.wrapping_add(self.m.r32(esp.wrapping_add(0x18)));
                fl_a = eax; fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = eax.wrapping_mul(self.m.r32(esp.wrapping_add(0x20)));
                edx = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x6A1860));
                self.m.w32(esp.wrapping_add(0x38), (eax));
                eax = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x6A1864));
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                self.m.w32(esp.wrapping_add(0x18), (edx));
                { let p = (eax as i32 as i64) * (esi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                let addo = self.m.r32(ebp.wrapping_add(0x10));
                edi = edi.wrapping_add(self.m.r32(ebp.wrapping_add(0x10)));
                fl_a = edi; fl_b = addo;
                let addo = self.m.r32(ebp.wrapping_add(0x14));
                ebx = ebx.wrapping_add(self.m.r32(ebp.wrapping_add(0x14)));
                fl_a = ebx; fl_b = addo;
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = self.m.r32(esp.wrapping_add(0x18));
                eax = eax.wrapping_add(self.m.r32(esp.wrapping_add(0x18)));
                fl_a = eax; fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = eax.wrapping_mul(self.m.r32(esp.wrapping_add(0x20)));
                self.m.w32(esp.wrapping_add(0x3C), (eax));
                eax = self.m.r32(esp.wrapping_add(0x10));
                eax = eax & 0x8000001F;
                fl_a = eax; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x547860; continue; }
                pc = 0x54785B;
                continue;
            }
            0x54785B => {
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                eax = eax | 0xFFFFFFE0;
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                pc = 0x547860;
                continue;
            }
            0x547860 => {
                let addo = 0x80001;
                eax = eax.wrapping_add(0x80001);
                fl_a = eax; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x2C), (eax));
                eax = self.m.r32(ebp.wrapping_add(8));
                eax = self.m.r32(eax.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x45F0));
                ecx = ecx.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                ecx = ecx.wrapping_add(0x3C6EF35F);
                fl_a = ecx; fl_b = addo;
                self.m.w32(eax.wrapping_add(0x45F0), (ecx));
                ecx = (ecx & 0xFFFF);
                eax = 0x51EB851F;
                { let p = (eax as u64) * (ecx as u64); eax = p as u32; edx = (p >> 32) as u32; fl_a = (edx != 0) as u32; fl_b = 0; }
                fl_c = (edx >> (5 - 1)) & 1;
                edx = (edx >> (5 & 31));
                fl_a = edx; fl_b = 0;
                let addo = 0x3D7;
                edx = edx.wrapping_add(0x3D7);
                fl_a = edx; fl_b = addo;
                { let v = 0x78; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x48), (edx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5478A5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x5478A5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x547510, 0x5478A5);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x58; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5478B4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x5478B4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x547510, 0x5478B4);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x18), (esi));
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x864), (1));
                if fl_a == 0 { pc = 0x54792E; continue; }
                pc = 0x5478CA;
                continue;
            }
            0x5478CA => {
                eax = self.m.r32(esp.wrapping_add(0x28));
                edx = self.m.r32(eax.wrapping_add(0x2C));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5478D9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5625a0(&mut r) { self.gen_bt.push(0x5478D9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x547510, 0x5478D9);
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(esp.wrapping_add(0x3C));
                edx = self.m.r32(esp.wrapping_add(0x40));
                self.m.w32(esi, (0x669EA4));
                self.m.w32(esi.wrapping_add(0x20), (0x16));
                let addo = 1;
                { let v = (self.m.r32(eax.wrapping_add(0x72FC)).wrapping_add(1)); self.m.w32(eax.wrapping_add(0x72FC), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x72FC)); fl_b = addo;
                eax = self.m.r32(esp.wrapping_add(0x38));
                self.m.w32(esi.wrapping_add(0x3C), (eax));
                eax = self.m.r32(esp.wrapping_add(0x44));
                self.m.w32(esi.wrapping_add(0x40), (ecx));
                ecx = self.m.r32(esp.wrapping_add(0x2C));
                self.m.w32(esi.wrapping_add(0x34), (edi));
                self.m.w32(esi.wrapping_add(0x38), (ebx));
                self.m.w32(esi.wrapping_add(0x4C), (edx));
                self.m.w32(esi.wrapping_add(0x44), (0));
                self.m.w32(esi.wrapping_add(0x48), (eax));
                self.m.w32(esi.wrapping_add(0x30), (ecx));
                self.m.w32(esi.wrapping_add(0x50), (0xF333));
                self.m.w32(esi.wrapping_add(0x54), (0xFFFFD99A));
                pc = 0x54792E;
                continue;
            }
            0x54792E => {
                edx = self.m.r32(esp.wrapping_add(0x24));
                let addo = 0x10000;
                { let v = (self.m.r32(esp.wrapping_add(0x14)).wrapping_add(0x10000)); self.m.w32(esp.wrapping_add(0x14), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = addo;
                let addo = edx;
                { let v = (self.m.r32(esp.wrapping_add(0x10)).wrapping_add(edx)); self.m.w32(esp.wrapping_add(0x10), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = addo;
                fl_a = self.m.r32(esp.wrapping_add(0xC)); fl_b = 1;
                { let v = (self.m.r32(esp.wrapping_add(0xC)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(0xC), v); }
                self.m.w32(esp.wrapping_add(0x864), (0xFFFFFFFF));
                if fl_a != fl_b { pc = 0x547790; continue; }
                pc = 0x547954;
                continue;
            }
            0x547954 => {
                ebx = self.m.r32(ebp.wrapping_add(0x18));
                esi = self.m.r32(ebp.wrapping_add(8));
                edi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x54795C;
                continue;
            }
            0x54795C => {
                fl_a = ebx; fl_b = 0x50;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x54796B; continue; }
                pc = 0x547961;
                continue;
            }
            0x547961 => {
                self.m.w32(esp.wrapping_add(0xC), (3));
                pc = 0x547986;
                continue;
            }
            0x54796B => {
                fl_a = ebx; fl_b = 0x3C;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x54797A; continue; }
                pc = 0x547970;
                continue;
            }
            0x547970 => {
                self.m.w32(esp.wrapping_add(0xC), (2));
                pc = 0x547986;
                continue;
            }
            0x54797A => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ebx; fl_b = 0x28;
                eax = (eax & !0xFF) | ((((fl_a as i32) >= (fl_b as i32)) as u32) & 0xFF);
                self.m.w32(esp.wrapping_add(0xC), (eax));
                pc = 0x547986;
                continue;
            }
            0x547986 => {
                eax = self.m.r32(ebp.wrapping_add(0xC));
                fl_a = eax; fl_b = 5;
                if fl_a > fl_b { pc = 0x547BF7; continue; }
                pc = 0x547992;
                continue;
            }
            0x547992 => {
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x547C10));
                continue;
            }
            0x547999 => {
                ecx = self.m.r32(esp.wrapping_add(0xC));
                { let v = 0x1999; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x258;
                ecx = ecx.wrapping_add(0x258);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(ebp.wrapping_add(0x10));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(ebp.wrapping_add(0x14));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x80000;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5479C2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547c30(&mut r) { self.gen_bt.push(0x5479C2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x547510, 0x5479C2);
                edx = self.m.r32(esp.wrapping_add(0xC));
                ecx = self.m.r32(ebp.wrapping_add(0x10));
                { let v = 0xCCC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x25C;
                edx = edx.wrapping_add(0x25C);
                fl_a = edx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x80000;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5479EB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547c30(&mut r) { self.gen_bt.push(0x5479EB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x547510, 0x5479EB);
                fl_a = ebx; fl_b = 0x28;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x547BF7; continue; }
                pc = 0x5479F4;
                continue;
            }
            0x5479F4 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                edx = self.m.r32(eax.wrapping_add(0x45F0));
                edx = edx.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                edx = edx.wrapping_add(0x3C6EF35F);
                fl_a = edx; fl_b = addo;
                self.m.w32(eax.wrapping_add(0x45F0), (edx));
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                let addo = 0x42AC;
                ecx = ecx.wrapping_add(0x42AC);
                fl_a = ecx; fl_b = addo;
                eax = (edx & 0xFFFF);
                edx = 0;
                fl_a = 0; fl_b = 0;
                { let n = ((edx as u64) << 32) | eax as u64; let d = self.m.r32(ecx.wrapping_add(0x190)) as u64; if d == 0 { return Err(Gap::Insn(0x547A1D)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                eax = self.m.r32(ecx.wrapping_add(0x324));
                ebx = self.m.r32(ecx.wrapping_add(edx.wrapping_mul(4)));
                self.m.w32(ecx.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x194), (ebx));
                let addo = 0xFFFFFFFF;
                { let v = (self.m.r32(ecx.wrapping_add(0x190)).wrapping_add(0xFFFFFFFF)); self.m.w32(ecx.wrapping_add(0x190), v); }
                fl_a = self.m.r32(ecx.wrapping_add(0x190)); fl_b = addo;
                eax = self.m.r32(ecx.wrapping_add(0x190));
                let addo = 1;
                { let v = (self.m.r32(ecx.wrapping_add(0x324)).wrapping_add(1)); self.m.w32(ecx.wrapping_add(0x324), v); }
                fl_a = self.m.r32(ecx.wrapping_add(0x324)); fl_b = addo;
                eax = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(4)));
                self.m.w32(ecx.wrapping_add(edx.wrapping_mul(4)), (eax));
                eax = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x547A54);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541d20(&mut r) { self.gen_bt.push(0x547A54); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x547510, 0x547A54);
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                eax = self.m.r32(edx.wrapping_add(0xF3AC));
                ecx = self.m.r32(ebp.wrapping_add(0x10));
                { let v = 0xA3D; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x254;
                ebx = ebx.wrapping_add(0x254);
                fl_a = ebx; fl_b = addo;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = eax & 0xFFFC0000;
                fl_a = eax; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x80000;
                eax = eax.wrapping_add(0x80000);
                fl_a = eax; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x547A8E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547c30(&mut r) { self.gen_bt.push(0x547A8E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x547510, 0x547A8E);
                ecx = self.m.r32(esp.wrapping_add(0x85C));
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
            0x547AA5 => {
                eax = self.m.r32(ebp.wrapping_add(0x10));
                ecx = self.m.r32(ebp.wrapping_add(0x14));
                edx = self.m.r32(esi.wrapping_add(0x24));
                self.m.w32(esp.wrapping_add(0x48), (0x80000));
                self.m.w32(esp.wrapping_add(0x4C), (eax));
                self.m.w32(esp.wrapping_add(0x50), (ecx));
                self.m.w32(esp.wrapping_add(0x54), (edi));
                self.m.w32(esp.wrapping_add(0x58), (edi));
                self.m.w32(esp.wrapping_add(0x5C), (edi));
                self.m.w32(esp.wrapping_add(0x60), (edi));
                self.m.w32(esp.wrapping_add(0x64), (0x72));
                self.m.w32(esp.wrapping_add(0x68), (edi));
                self.m.w32(esp.wrapping_add(0x6C), (0x10000));
                self.m.w32(esp.wrapping_add(0x70), (0x1999));
                eax = self.m.r32(edx.wrapping_add(0x68));
                fl_a = eax; fl_b = edi;
                if fl_a == fl_b { pc = 0x547BF7; continue; }
                pc = 0x547AF5;
                continue;
            }
            0x547AF5 => {
                ecx = 0x1A;
                pc = 0x547B00;
                continue;
            }
            0x547B00 => {
                fl_a = self.m.r32(eax.wrapping_add(4)); fl_b = ecx;
                if fl_a != fl_b { pc = 0x547B0A; continue; }
                pc = 0x547B05;
                continue;
            }
            0x547B05 => {
                fl_a = self.m.r32(eax.wrapping_add(8)); fl_b = edi;
                if fl_a == fl_b { pc = 0x547B27; continue; }
                pc = 0x547B0A;
                continue;
            }
            0x547B0A => {
                eax = self.m.r32(eax);
                fl_a = eax; fl_b = edi;
                if fl_a != fl_b { pc = 0x547B00; continue; }
                pc = 0x547B10;
                continue;
            }
            0x547B10 => {
                ecx = self.m.r32(esp.wrapping_add(0x85C));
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
            0x547B27 => {
                eax = self.m.r32(eax.wrapping_add(0xC));
                fl_a = eax; fl_b = edi;
                if fl_a == fl_b { pc = 0x547BF7; continue; }
                pc = 0x547B32;
                continue;
            }
            0x547B32 => {
                ecx = esp.wrapping_add(0x48);
                pc = 0x547BE5;
                continue;
            }
            0x547B3B => {
                eax = self.m.r32(ebp.wrapping_add(0x10));
                ecx = self.m.r32(ebp.wrapping_add(0x14));
                edx = self.m.r32(esi.wrapping_add(0x24));
                self.m.w32(esp.wrapping_add(0x450), (0x80000));
                self.m.w32(esp.wrapping_add(0x454), (eax));
                self.m.w32(esp.wrapping_add(0x458), (ecx));
                self.m.w32(esp.wrapping_add(0x45C), (edi));
                self.m.w32(esp.wrapping_add(0x460), (edi));
                self.m.w32(esp.wrapping_add(0x464), (edi));
                self.m.w32(esp.wrapping_add(0x468), (edi));
                self.m.w32(esp.wrapping_add(0x46C), (0x74));
                self.m.w32(esp.wrapping_add(0x470), (edi));
                self.m.w32(esp.wrapping_add(0x474), (0x10000));
                self.m.w32(esp.wrapping_add(0x478), (0x51E));
                eax = self.m.r32(edx.wrapping_add(0x68));
                fl_a = eax; fl_b = edi;
                if fl_a == fl_b { pc = 0x547BF7; continue; }
                pc = 0x547BA8;
                continue;
            }
            0x547BA8 => {
                ecx = 0x1A;
                pc = 0x547BB0;
                continue;
            }
            0x547BB0 => {
                fl_a = self.m.r32(eax.wrapping_add(4)); fl_b = ecx;
                if fl_a != fl_b { pc = 0x547BBA; continue; }
                pc = 0x547BB5;
                continue;
            }
            0x547BB5 => {
                fl_a = self.m.r32(eax.wrapping_add(8)); fl_b = edi;
                if fl_a == fl_b { pc = 0x547BD7; continue; }
                pc = 0x547BBA;
                continue;
            }
            0x547BBA => {
                eax = self.m.r32(eax);
                fl_a = eax; fl_b = edi;
                if fl_a != fl_b { pc = 0x547BB0; continue; }
                pc = 0x547BC0;
                continue;
            }
            0x547BC0 => {
                ecx = self.m.r32(esp.wrapping_add(0x85C));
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
            0x547BD7 => {
                eax = self.m.r32(eax.wrapping_add(0xC));
                fl_a = eax; fl_b = edi;
                if fl_a == fl_b { pc = 0x547BF7; continue; }
                pc = 0x547BDE;
                continue;
            }
            0x547BDE => {
                ecx = esp.wrapping_add(0x450);
                pc = 0x547BE5;
                continue;
            }
            0x547BE5 => {
                edx = self.m.r32(eax);
                edx = self.m.r32(edx.wrapping_add(8));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x408; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x56; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x547BF7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x547BF7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x547510, 0x547BF7);
                pc = 0x547BF7;
                continue;
            }
            0x547BF7 => {
                ecx = self.m.r32(esp.wrapping_add(0x85C));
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
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x547c30 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_547c30(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x547C30, 0);
        let mut pc = 0x547C30u32;
        loop {
            match pc {
            0x547C30 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                fl_a = esp; fl_b = 0x408;
                esp = esp.wrapping_sub(0x408);
                edx = self.m.r32(ebp.wrapping_add(8));
                self.m.w32(esp.wrapping_add(4), (ecx));
                ecx = self.m.r32(ebp.wrapping_add(0x10));
                self.m.w32(esp.wrapping_add(8), (edx));
                edx = self.m.r32(ebp.wrapping_add(0x14));
                self.m.w32(esp.wrapping_add(0x10), (ecx));
                ecx = self.m.r32(ebp.wrapping_add(0x1C));
                self.m.w32(esp, (eax));
                eax = self.m.r32(ebp.wrapping_add(0xC));
                self.m.w32(esp.wrapping_add(0x18), (edx));
                edx = self.m.r32(ebp.wrapping_add(0x20));
                self.m.w32(esp.wrapping_add(0x24), (ecx));
                self.m.w32(esp.wrapping_add(0xC), (eax));
                eax = self.m.r32(ebp.wrapping_add(0x18));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x28), (edx));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx.wrapping_add(0x1A);
                self.m.w32(esp.wrapping_add(0x18), (0));
                self.m.w32(esp.wrapping_add(0x20), (eax));
                self.m.w32(esp.wrapping_add(0x24), (0));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x547C8F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x547C8F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x547C30, 0x547C8F);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x547CA8; continue; }
                pc = 0x547C93;
                continue;
            }
            0x547C93 => {
                edx = self.m.r32(eax);
                edx = self.m.r32(edx.wrapping_add(8));
                ecx = esp;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x408; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x56; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x547CA8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x547CA8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x547C30, 0x547CA8);
                pc = 0x547CA8;
                continue;
            }
            0x547CA8 => {
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x20);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x547cb0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_547cb0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x547CB0, 0);
        let mut pc = 0x547CB0u32;
        loop {
            match pc {
            0x547CB0 => {
                ecx = esi;
                ecx = ecx.wrapping_mul(self.m.r32(esp.wrapping_add(8)));
                eax = 0x51EB851F;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = self.m.r32(esp.wrapping_add(4));
                eax = self.m.r32(eax.wrapping_add(0x2C));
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
                edx = self.m.r32(eax.wrapping_add(0x5CC));
                let addo = self.m.r32(eax.wrapping_add(0x45EC));
                edx = edx.wrapping_add(self.m.r32(eax.wrapping_add(0x45EC)));
                fl_a = edx; fl_b = addo;
                edx = edx.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                edx = edx.wrapping_add(0x3C6EF35F);
                fl_a = edx; fl_b = addo;
                self.m.w32(eax.wrapping_add(0x45EC), (edx));
                edx = (edx & 0xFF);
                edx = edx.wrapping_mul(ecx);
                eax = 0x80808081;
                { let p = (eax as u64) * (edx as u64); eax = p as u32; edx = (p >> 32) as u32; fl_a = (edx != 0) as u32; fl_b = 0; }
                eax = edx;
                fl_c = (eax >> (7 - 1)) & 1;
                eax = (eax >> (7 & 31));
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                let addo = esi;
                eax = eax.wrapping_add(esi);
                fl_a = eax; fl_b = addo;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x547d10 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_547d10(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x547D10, 0);
        let mut pc = 0x547D10u32;
        loop {
            match pc {
            0x547D10 => {
                eax = self.m.r32(esp.wrapping_add(4));
                eax = self.m.r32(eax.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(0x45E8)); fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0xC));
                if fl_a != fl_b { pc = 0x547D6F; continue; }
                pc = 0x547D25;
                continue;
            }
            0x547D25 => {
                esi = esi.wrapping_add(esi.wrapping_mul(4));
                fl_a = self.m.r32(eax.wrapping_add(esi.wrapping_mul(4)).wrapping_add(0x73B0)); fl_b = 0;
                eax = eax.wrapping_add(esi.wrapping_mul(4)).wrapping_add(0x73B0);
                if fl_a != fl_b { pc = 0x547D4F; continue; }
                pc = 0x547D39;
                continue;
            }
            0x547D39 => {
                self.m.w32(eax.wrapping_add(0xC), (ecx));
                self.m.w32(eax.wrapping_add(4), (ecx));
                self.m.w32(eax.wrapping_add(8), (edx));
                self.m.w32(eax, (1));
                self.m.w32(eax.wrapping_add(0x10), (edx));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x547D4F => {
                fl_a = ecx; fl_b = self.m.r32(eax.wrapping_add(4));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x547D57; continue; }
                pc = 0x547D54;
                continue;
            }
            0x547D54 => {
                self.m.w32(eax.wrapping_add(4), (ecx));
                pc = 0x547D57;
                continue;
            }
            0x547D57 => {
                fl_a = ecx; fl_b = self.m.r32(eax.wrapping_add(0xC));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x547D5F; continue; }
                pc = 0x547D5C;
                continue;
            }
            0x547D5C => {
                self.m.w32(eax.wrapping_add(0xC), (ecx));
                pc = 0x547D5F;
                continue;
            }
            0x547D5F => {
                fl_a = edx; fl_b = self.m.r32(eax.wrapping_add(8));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x547D67; continue; }
                pc = 0x547D64;
                continue;
            }
            0x547D64 => {
                self.m.w32(eax.wrapping_add(8), (edx));
                pc = 0x547D67;
                continue;
            }
            0x547D67 => {
                fl_a = edx; fl_b = self.m.r32(eax.wrapping_add(0x10));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x547D6F; continue; }
                pc = 0x547D6C;
                continue;
            }
            0x547D6C => {
                self.m.w32(eax.wrapping_add(0x10), (edx));
                pc = 0x547D6F;
                continue;
            }
            0x547D6F => {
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

    /// WA 0x547d80 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_547d80(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x547D80, 0);
        let mut pc = 0x547D80u32;
        loop {
            match pc {
            0x547D80 => {
                eax = self.m.r32(ecx.wrapping_add(0x2C));
                self.m.w32(eax.wrapping_add(0x72E4), (edx));
                edx = 0;
                fl_a = 0; fl_b = 0;
                eax = 0;
                fl_a = 0; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x547D90;
                continue;
            }
            0x547D90 => {
                esi = self.m.r32(ecx.wrapping_add(0x2C));
                self.m.w32(eax.wrapping_add(esi.wrapping_mul(1)).wrapping_add(0x73B0), (edx));
                let addo = 0x14;
                eax = eax.wrapping_add(0x14);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0x118;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x547D90; continue; }
                pc = 0x547DA4;
                continue;
            }
            0x547DA4 => {
                eax = self.m.r32(ecx.wrapping_add(0x2C));
                self.m.w32(eax.wrapping_add(0x739C), (edx));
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

    /// WA 0x547db0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_547db0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x547DB0, 0);
        let mut pc = 0x547DB0u32;
        loop {
            match pc {
            0x547DB0 => {
                eax = self.m.r32(edx.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(0x72E4)); fl_b = 0;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x547DCD; continue; }
                pc = 0x547DBC;
                continue;
            }
            0x547DBC => {
                ecx = self.m.r32(eax.wrapping_add(0x5CC));
                fl_a = ecx; fl_b = self.m.r32(eax.wrapping_add(0x72E0));
                ecx = ecx.wrapping_sub(self.m.r32(eax.wrapping_add(0x72E0)));
                fl_a = ecx; fl_b = 0x32;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x547DE9; continue; }
                pc = 0x547DCD;
                continue;
            }
            0x547DCD => {
                eax = self.m.r32(edx.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x5CC));
                self.m.w32(eax.wrapping_add(0x72E0), (ecx));
                eax = self.m.r32(edx.wrapping_add(0x2C));
                self.m.w32(eax.wrapping_add(0x72E4), (0xD));
                pc = 0x547DE9;
                continue;
            }
            0x547DE9 => {
                eax = self.m.r32(edx.wrapping_add(0x2C));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(eax.wrapping_add(0x72E4));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x547E14; continue; }
                pc = 0x547DF9;
                continue;
            }
            0x547DF9 => {
                let addo = 0x73B0;
                eax = eax.wrapping_add(0x73B0);
                fl_a = eax; fl_b = addo;
                pc = 0x547E00;
                continue;
            }
            0x547E00 => {
                fl_a = ecx; fl_b = 0xE;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x547E14; continue; }
                pc = 0x547E05;
                continue;
            }
            0x547E05 => {
                fl_a = self.m.r32(eax); fl_b = 0;
                if fl_a != fl_b { pc = 0x547E1A; continue; }
                pc = 0x547E0A;
                continue;
            }
            0x547E0A => {
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 0x14;
                eax = eax.wrapping_add(0x14);
                fl_a = eax; fl_b = addo;
                fl_a = ecx; fl_b = esi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x547E00; continue; }
                pc = 0x547E14;
                continue;
            }
            0x547E14 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x547E1A => {
                esi = self.m.r32(eax.wrapping_add(4));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0xC));
                self.m.w32(edi, (esi));
                esi = self.m.r32(eax.wrapping_add(8));
                edi = self.m.r32(esp.wrapping_add(0x10));
                self.m.w32(edi, (esi));
                esi = self.m.r32(eax.wrapping_add(0xC));
                edi = self.m.r32(esp.wrapping_add(0x14));
                eax = self.m.r32(eax.wrapping_add(0x10));
                self.m.w32(edi, (esi));
                esi = self.m.r32(esp.wrapping_add(0x18));
                self.m.w32(esi, (eax));
                eax = self.m.r32(edx.wrapping_add(0x2C));
                esi = self.m.r32(eax.wrapping_add(0x5CC));
                self.m.w32(eax.wrapping_add(0x72E0), (esi));
                edx = self.m.r32(edx.wrapping_add(0x2C));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(edx.wrapping_add(0x72E4), (ecx));
                eax = 1;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x547e70 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_547e70(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x547E70, 0);
        let mut pc = 0x547E70u32;
        loop {
            match pc {
            0x547E70 => {
                eax = self.m.r32(esp.wrapping_add(4));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(eax.wrapping_add(0x2C));
                self.m.w32(esi.wrapping_add(0x739C), (0));
                eax = self.m.r32(eax.wrapping_add(0x2C));
                let addo = 0x739C;
                eax = eax.wrapping_add(0x739C);
                fl_a = eax; fl_b = addo;
                fl_a = self.m.r32(eax); fl_b = 0;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a != fl_b { pc = 0x547EA5; continue; }
                pc = 0x547E90;
                continue;
            }
            0x547E90 => {
                self.m.w32(eax.wrapping_add(0xC), (ecx));
                self.m.w32(eax.wrapping_add(4), (ecx));
                self.m.w32(eax.wrapping_add(8), (edx));
                self.m.w32(eax, (1));
                self.m.w32(eax.wrapping_add(0x10), (edx));
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x547EA5 => {
                fl_a = ecx; fl_b = self.m.r32(eax.wrapping_add(4));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x547EAD; continue; }
                pc = 0x547EAA;
                continue;
            }
            0x547EAA => {
                self.m.w32(eax.wrapping_add(4), (ecx));
                pc = 0x547EAD;
                continue;
            }
            0x547EAD => {
                fl_a = ecx; fl_b = self.m.r32(eax.wrapping_add(0xC));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x547EB5; continue; }
                pc = 0x547EB2;
                continue;
            }
            0x547EB2 => {
                self.m.w32(eax.wrapping_add(0xC), (ecx));
                pc = 0x547EB5;
                continue;
            }
            0x547EB5 => {
                fl_a = edx; fl_b = self.m.r32(eax.wrapping_add(8));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x547EBD; continue; }
                pc = 0x547EBA;
                continue;
            }
            0x547EBA => {
                self.m.w32(eax.wrapping_add(8), (edx));
                pc = 0x547EBD;
                continue;
            }
            0x547EBD => {
                fl_a = edx; fl_b = self.m.r32(eax.wrapping_add(0x10));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x547EC5; continue; }
                pc = 0x547EC2;
                continue;
            }
            0x547EC2 => {
                self.m.w32(eax.wrapping_add(0x10), (edx));
                pc = 0x547EC5;
                continue;
            }
            0x547EC5 => {
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x547ed0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_547ed0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x547ED0, 0);
        let mut pc = 0x547ED0u32;
        loop {
            match pc {
            0x547ED0 => {
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                eax = edx;
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                fl_a = self.m.r32(ecx.wrapping_add(0x5DC)); fl_b = eax;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x547EE5; continue; }
                pc = 0x547EDF;
                continue;
            }
            0x547EDF => {
                self.m.w32(ecx.wrapping_add(0x5DC), (edx));
                pc = 0x547EE5;
                continue;
            }
            0x547EE5 => {
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                fl_a = self.m.r32(ecx.wrapping_add(0x7E48)); fl_b = eax;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x547EF6; continue; }
                pc = 0x547EF0;
                continue;
            }
            0x547EF0 => {
                self.m.w32(ecx.wrapping_add(0x7E48), (edx));
                pc = 0x547EF6;
                continue;
            }
            0x547EF6 => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x547f00 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_547f00(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x547F00, 0);
        let mut pc = 0x547F00u32;
        loop {
            match pc {
            0x547F00 => {
                edx = self.m.r32(esp.wrapping_add(0x18));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x18));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x14));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x14));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x14));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(eax.wrapping_add(0x2C));
                ecx = self.m.r32(ecx.wrapping_add(0x524));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x28));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x547F2C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_542200(&mut r) { self.gen_bt.push(0x547F2C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x547F00, 0x547F2C);
                esp = esp.wrapping_add(0x1C);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x547f30 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_547f30(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x547F30, 0);
        let mut pc = 0x547F30u32;
        loop {
            match pc {
            0x547F30 => {
                edx = self.m.r32(esp.wrapping_add(0xC));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0xC));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0xC));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(ecx.wrapping_add(0x2C));
                ecx = self.m.r32(edx.wrapping_add(0x524));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x20));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x547F52);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_542060(&mut r) { self.gen_bt.push(0x547F52); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x547F30, 0x547F52);
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x547f60 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_547f60(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x547F60, 0);
        let mut pc = 0x547F60u32;
        loop {
            match pc {
            0x547F60 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(edi); fl_b = ecx;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                if fl_a == fl_b { pc = 0x547FBA; continue; }
                pc = 0x547F69;
                continue;
            }
            0x547F69 => {
                pc = 0x547F70;
                continue;
            }
            0x547F70 => {
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = self.m.r32(edi.wrapping_add(ecx.wrapping_mul(4))); fl_b = 0;
                if fl_a != fl_b { pc = 0x547F70; continue; }
                pc = 0x547F79;
                continue;
            }
            0x547F79 => {
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x547FBA; continue; }
                pc = 0x547F7D;
                continue;
            }
            0x547F7D => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                edx = self.m.r32(eax.wrapping_add(0x5CC));
                let addo = self.m.r32(eax.wrapping_add(0x45EC));
                edx = edx.wrapping_add(self.m.r32(eax.wrapping_add(0x45EC)));
                fl_a = edx; fl_b = addo;
                edx = edx.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                edx = edx.wrapping_add(0x3C6EF35F);
                fl_a = edx; fl_b = addo;
                self.m.w32(eax.wrapping_add(0x45EC), (edx));
                eax = (edx & 0xFF);
                edx = 0;
                fl_a = 0; fl_b = 0;
                { let n = ((edx as u64) << 32) | eax as u64; let d = ecx as u64; if d == 0 { return Err(Gap::Insn(0x547FA3)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                edx = self.m.r32(edi.wrapping_add(edx.wrapping_mul(4)));
                fl_a = edx & edx; fl_b = 0;
                if fl_a == 0 { pc = 0x547FBA; continue; }
                pc = 0x547FAC;
                continue;
            }
            0x547FAC => {
                eax = self.m.r32(esp.wrapping_add(0xC));
                ecx = self.m.r32(esp.wrapping_add(8));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x547FBA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547fc0(&mut r) { self.gen_bt.push(0x547FBA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x547F60, 0x547FBA);
                pc = 0x547FBA;
                continue;
            }
            0x547FBA => {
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

    /// WA 0x547fc0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_547fc0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x547FC0, 0);
        let mut pc = 0x547FC0u32;
        loop {
            match pc {
            0x547FC0 => {
                fl_a = esp; fl_b = 0x408;
                esp = esp.wrapping_sub(0x408);
                edx = self.m.r32(esp.wrapping_add(0x40C));
                self.m.w32(esp.wrapping_add(0x10), (ecx));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0xC), (edx));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx.wrapping_add(0x14);
                self.m.w32(esp.wrapping_add(4), (0));
                self.m.w32(esp.wrapping_add(8), (0));
                self.m.w32(esp.wrapping_add(0xC), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x547FF4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x547FF4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x547FC0, 0x547FF4);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x54800D; continue; }
                pc = 0x547FF8;
                continue;
            }
            0x547FF8 => {
                edx = self.m.r32(eax);
                edx = self.m.r32(edx.wrapping_add(8));
                ecx = esp;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x408; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x55; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54800D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x54800D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x547FC0, 0x54800D);
                pc = 0x54800D;
                continue;
            }
            0x54800D => {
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

}
