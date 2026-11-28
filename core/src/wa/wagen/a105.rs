//! Part of wagen.rs (generated: do not edit).

use crate::wa::call::Regs;
use crate::wa::{Gap, Wa};

impl Wa {
    /// WA 0x414c20 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_414c20(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x414C20, 0);
        let mut pc = 0x414C20u32;
        loop {
            match pc {
            0x414C20 => {
                fl_a = esp; fl_b = 0x34;
                esp = esp.wrapping_sub(0x34);
                fl_a = self.m.r32(0x88E3F8); fl_b = 0;
                if fl_a == fl_b { pc = 0x414E37; continue; }
                pc = 0x414C30;
                continue;
            }
            0x414C30 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0x6B2DF4;
                self.m.w32(esp.wrapping_add(0x34), (edi));
                pc = 0x414C40;
                continue;
            }
            0x414C40 => {
                eax = (self.m.r8(edi.wrapping_add(3)) as u32);
                esi = (self.m.r8(eax.wrapping_mul(4).wrapping_add(0x7BE562)) as u32);
                ecx = (self.m.r8(eax.wrapping_mul(4).wrapping_add(0x7BE561)) as u32);
                eax = (self.m.r8(eax.wrapping_mul(4).wrapping_add(0x7BE560)) as u32);
                self.m.w32(esp.wrapping_add(0x24), (0));
                self.m.w32(esp.wrapping_add(0x40), (esi));
                self.m.w32(esp.wrapping_add(0x3C), (ecx));
                self.m.w32(esp.wrapping_add(0x38), (eax));
                self.m.w32(esp.wrapping_add(0x30), (esi));
                self.m.w32(esp.wrapping_add(0x2C), (ecx));
                self.m.w32(esp.wrapping_add(0x28), (eax));
                pc = 0x414C80;
                continue;
            }
            0x414C80 => {
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 3;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                ebx = eax;
                eax = ecx;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 3;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_c = (((eax as i32) >> (2 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (2 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                self.m.w8(esp.wrapping_add(0x13), ((eax & 0xFF)) as u8);
                eax = esi;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 3;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                edx = (self.m.r8(esp.wrapping_add(0x13)) as u32);
                fl_c = (((eax as i32) >> (2 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (2 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                eax = (eax & 0xFF);
                fl_c = (((ebx as i32) >> (2 - 1)) as u32) & 1;
                ebx = (((ebx as i32) >> (2 & 31)) as u32);
                fl_a = ebx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                ecx = ecx | 0xFFFFFFFF;
                fl_a = ecx; fl_b = 0;
                ebp = (ebx & 0xFF);
                self.m.w32(esp.wrapping_add(0x18), (edx));
                self.m.w32(esp.wrapping_add(0x14), (2));
                eax = 0x7BE562;
                pc = 0x414CD0;
                continue;
            }
            0x414CD0 => {
                esi = (self.m.r8(eax.wrapping_sub(1)) as u32);
                fl_a = esi; fl_b = self.m.r32(esp.wrapping_add(0x18));
                esi = esi.wrapping_sub(self.m.r32(esp.wrapping_add(0x18)));
                edi = (self.m.r8(eax) as u32);
                fl_a = edi; fl_b = self.m.r32(esp.wrapping_add(0x1C));
                edi = edi.wrapping_sub(self.m.r32(esp.wrapping_add(0x1C)));
                esi = esi.wrapping_mul(esi);
                edx = (self.m.r8(eax.wrapping_sub(2)) as u32);
                fl_a = edx; fl_b = ebp;
                edx = edx.wrapping_sub(ebp);
                ebx = edi;
                edx = edx.wrapping_mul(edx);
                ebx = ebx.wrapping_mul(edi);
                esi = esi.wrapping_add(esi.wrapping_mul(4));
                esi = esi.wrapping_add(ebx.wrapping_mul(2));
                edx = edx.wrapping_add(edx.wrapping_mul(2));
                let addo = edx;
                esi = esi.wrapping_add(edx);
                fl_a = esi; fl_b = addo;
                fl_a = ecx; fl_b = esi;
                if fl_a <= fl_b { pc = 0x414D0C; continue; }
                pc = 0x414CFF;
                continue;
            }
            0x414CFF => {
                edx = self.m.r32(esp.wrapping_add(0x14));
                let addo = 0xFFFFFFFE;
                edx = edx.wrapping_add(0xFFFFFFFE);
                fl_a = edx; fl_b = addo;
                ecx = esi;
                self.m.w32(esp.wrapping_add(0x20), (edx));
                pc = 0x414D0C;
                continue;
            }
            0x414D0C => {
                esi = (self.m.r8(eax.wrapping_add(3)) as u32);
                fl_a = esi; fl_b = self.m.r32(esp.wrapping_add(0x18));
                esi = esi.wrapping_sub(self.m.r32(esp.wrapping_add(0x18)));
                edi = (self.m.r8(eax.wrapping_add(4)) as u32);
                fl_a = edi; fl_b = self.m.r32(esp.wrapping_add(0x1C));
                edi = edi.wrapping_sub(self.m.r32(esp.wrapping_add(0x1C)));
                esi = esi.wrapping_mul(esi);
                edx = (self.m.r8(eax.wrapping_add(2)) as u32);
                fl_a = edx; fl_b = ebp;
                edx = edx.wrapping_sub(ebp);
                ebx = edi;
                edx = edx.wrapping_mul(edx);
                ebx = ebx.wrapping_mul(edi);
                esi = esi.wrapping_add(esi.wrapping_mul(4));
                esi = esi.wrapping_add(ebx.wrapping_mul(2));
                edx = edx.wrapping_add(edx.wrapping_mul(2));
                let addo = edx;
                esi = esi.wrapping_add(edx);
                fl_a = esi; fl_b = addo;
                fl_a = ecx; fl_b = esi;
                if fl_a <= fl_b { pc = 0x414D49; continue; }
                pc = 0x414D3C;
                continue;
            }
            0x414D3C => {
                edx = self.m.r32(esp.wrapping_add(0x14));
                let addo = 0xFFFFFFFF;
                edx = edx.wrapping_add(0xFFFFFFFF);
                fl_a = edx; fl_b = addo;
                ecx = esi;
                self.m.w32(esp.wrapping_add(0x20), (edx));
                pc = 0x414D49;
                continue;
            }
            0x414D49 => {
                esi = (self.m.r8(eax.wrapping_add(7)) as u32);
                fl_a = esi; fl_b = self.m.r32(esp.wrapping_add(0x18));
                esi = esi.wrapping_sub(self.m.r32(esp.wrapping_add(0x18)));
                edi = (self.m.r8(eax.wrapping_add(8)) as u32);
                fl_a = edi; fl_b = self.m.r32(esp.wrapping_add(0x1C));
                edi = edi.wrapping_sub(self.m.r32(esp.wrapping_add(0x1C)));
                esi = esi.wrapping_mul(esi);
                edx = (self.m.r8(eax.wrapping_add(6)) as u32);
                fl_a = edx; fl_b = ebp;
                edx = edx.wrapping_sub(ebp);
                ebx = edi;
                edx = edx.wrapping_mul(edx);
                ebx = ebx.wrapping_mul(edi);
                esi = esi.wrapping_add(esi.wrapping_mul(4));
                esi = esi.wrapping_add(ebx.wrapping_mul(2));
                edx = edx.wrapping_add(edx.wrapping_mul(2));
                let addo = edx;
                esi = esi.wrapping_add(edx);
                fl_a = esi; fl_b = addo;
                fl_a = ecx; fl_b = esi;
                if fl_a <= fl_b { pc = 0x414D83; continue; }
                pc = 0x414D79;
                continue;
            }
            0x414D79 => {
                edx = self.m.r32(esp.wrapping_add(0x14));
                ecx = esi;
                self.m.w32(esp.wrapping_add(0x20), (edx));
                pc = 0x414D83;
                continue;
            }
            0x414D83 => {
                esi = (self.m.r8(eax.wrapping_add(0xB)) as u32);
                fl_a = esi; fl_b = self.m.r32(esp.wrapping_add(0x18));
                esi = esi.wrapping_sub(self.m.r32(esp.wrapping_add(0x18)));
                edi = (self.m.r8(eax.wrapping_add(0xC)) as u32);
                fl_a = edi; fl_b = self.m.r32(esp.wrapping_add(0x1C));
                edi = edi.wrapping_sub(self.m.r32(esp.wrapping_add(0x1C)));
                esi = esi.wrapping_mul(esi);
                edx = (self.m.r8(eax.wrapping_add(0xA)) as u32);
                fl_a = edx; fl_b = ebp;
                edx = edx.wrapping_sub(ebp);
                ebx = edi;
                edx = edx.wrapping_mul(edx);
                ebx = ebx.wrapping_mul(edi);
                esi = esi.wrapping_add(esi.wrapping_mul(4));
                esi = esi.wrapping_add(ebx.wrapping_mul(2));
                edx = edx.wrapping_add(edx.wrapping_mul(2));
                let addo = edx;
                esi = esi.wrapping_add(edx);
                fl_a = esi; fl_b = addo;
                fl_a = ecx; fl_b = esi;
                if fl_a <= fl_b { pc = 0x414DC0; continue; }
                pc = 0x414DB3;
                continue;
            }
            0x414DB3 => {
                edx = self.m.r32(esp.wrapping_add(0x14));
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                ecx = esi;
                self.m.w32(esp.wrapping_add(0x20), (edx));
                pc = 0x414DC0;
                continue;
            }
            0x414DC0 => {
                edx = self.m.r32(esp.wrapping_add(0x14));
                let addo = 4;
                edx = edx.wrapping_add(4);
                fl_a = edx; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x14), (edx));
                let addo = 0xFFFFFFFE;
                edx = edx.wrapping_add(0xFFFFFFFE);
                fl_a = edx; fl_b = addo;
                let addo = 0x10;
                eax = eax.wrapping_add(0x10);
                fl_a = eax; fl_b = addo;
                fl_a = edx; fl_b = 0x100;
                if fl_a < fl_b { pc = 0x414CD0; continue; }
                pc = 0x414DDD;
                continue;
            }
            0x414DDD => {
                edx = self.m.r32(esp.wrapping_add(0x24));
                eax = (eax & !0xFF) | (((self.m.r8(esp.wrapping_add(0x20)) as u32)) & 0xFF);
                edi = self.m.r32(esp.wrapping_add(0x34));
                ecx = self.m.r32(esp.wrapping_add(0x2C));
                esi = self.m.r32(esp.wrapping_add(0x30));
                let addo = self.m.r32(esp.wrapping_add(0x3C));
                ecx = ecx.wrapping_add(self.m.r32(esp.wrapping_add(0x3C)));
                fl_a = ecx; fl_b = addo;
                let addo = self.m.r32(esp.wrapping_add(0x40));
                esi = esi.wrapping_add(self.m.r32(esp.wrapping_add(0x40)));
                fl_a = esi; fl_b = addo;
                self.m.w8(edi.wrapping_add(edx.wrapping_mul(1)), ((eax & 0xFF)) as u8);
                eax = self.m.r32(esp.wrapping_add(0x28));
                let addo = self.m.r32(esp.wrapping_add(0x38));
                eax = eax.wrapping_add(self.m.r32(esp.wrapping_add(0x38)));
                fl_a = eax; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = edx; fl_b = 3;
                self.m.w32(esp.wrapping_add(0x24), (edx));
                self.m.w32(esp.wrapping_add(0x28), (eax));
                self.m.w32(esp.wrapping_add(0x2C), (ecx));
                self.m.w32(esp.wrapping_add(0x30), (esi));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x414C80; continue; }
                pc = 0x414E20;
                continue;
            }
            0x414E20 => {
                let addo = 4;
                edi = edi.wrapping_add(4);
                fl_a = edi; fl_b = addo;
                fl_a = edi; fl_b = 0x6B2E18;
                self.m.w32(esp.wrapping_add(0x34), (edi));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x414C40; continue; }
                pc = 0x414E33;
                continue;
            }
            0x414E33 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x414E37;
                continue;
            }
            0x414E37 => {
                let addo = 0x34;
                esp = esp.wrapping_add(0x34);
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
