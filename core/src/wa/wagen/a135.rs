//! Part of wagen.rs (generated: do not edit).

use crate::wa::call::Regs;
use crate::wa::{Gap, Wa};

impl Wa {
    /// WA 0x4d4920 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4d4920(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4D4920, 0);
        let mut pc = 0x4D4920u32;
        loop {
            match pc {
            0x4D4920 => {
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_sub(0);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == fl_b { pc = 0x4D4A81; continue; }
                pc = 0x4D492B;
                continue;
            }
            0x4D492B => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                if fl_a == fl_b { pc = 0x4D49DD; continue; }
                pc = 0x4D4934;
                continue;
            }
            0x4D4934 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                if fl_a == fl_b { pc = 0x4D493F; continue; }
                pc = 0x4D4939;
                continue;
            }
            0x4D4939 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4D493F => {
                eax = 0x6E;
                ecx = 0x88DD96;
                edx = 0x88DC04;
                pc = 0x4D4950;
                continue;
            }
            0x4D4950 => {
                esi = self.m.r32(edx);
                fl_a = esi; fl_b = self.m.r32(ecx);
                if fl_a != fl_b { pc = 0x4D4968; continue; }
                pc = 0x4D4956;
                continue;
            }
            0x4D4956 => {
                fl_a = eax; fl_b = 4;
                eax = eax.wrapping_sub(4);
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                let addo = 4;
                edx = edx.wrapping_add(4);
                fl_a = edx; fl_b = addo;
                fl_a = eax; fl_b = 4;
                if fl_a >= fl_b { pc = 0x4D4950; continue; }
                pc = 0x4D4964;
                continue;
            }
            0x4D4964 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x4D49CF; continue; }
                pc = 0x4D4968;
                continue;
            }
            0x4D4968 => {
                esi = (self.m.r8(edx) as u32);
                edi = (self.m.r8(ecx) as u32);
                fl_a = esi; fl_b = edi;
                esi = esi.wrapping_sub(edi);
                if fl_a != fl_b { pc = 0x4D49B7; continue; }
                pc = 0x4D4972;
                continue;
            }
            0x4D4972 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x4D49CF; continue; }
                pc = 0x4D497F;
                continue;
            }
            0x4D497F => {
                esi = (self.m.r8(edx) as u32);
                edi = (self.m.r8(ecx) as u32);
                fl_a = esi; fl_b = edi;
                esi = esi.wrapping_sub(edi);
                if fl_a != fl_b { pc = 0x4D49B7; continue; }
                pc = 0x4D4989;
                continue;
            }
            0x4D4989 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x4D49CF; continue; }
                pc = 0x4D4996;
                continue;
            }
            0x4D4996 => {
                esi = (self.m.r8(edx) as u32);
                edi = (self.m.r8(ecx) as u32);
                fl_a = esi; fl_b = edi;
                esi = esi.wrapping_sub(edi);
                if fl_a != fl_b { pc = 0x4D49B7; continue; }
                pc = 0x4D49A0;
                continue;
            }
            0x4D49A0 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x4D49CF; continue; }
                pc = 0x4D49AD;
                continue;
            }
            0x4D49AD => {
                esi = (self.m.r8(edx) as u32);
                eax = (self.m.r8(ecx) as u32);
                fl_a = esi; fl_b = eax;
                esi = esi.wrapping_sub(eax);
                if fl_a == fl_b { pc = 0x4D49CF; continue; }
                pc = 0x4D49B7;
                continue;
            }
            0x4D49B7 => {
                fl_a = esi & esi; fl_b = 0;
                eax = 1;
                if (fl_a as i32) > 0 { pc = 0x4D49D1; continue; }
                pc = 0x4D49C0;
                continue;
            }
            0x4D49C0 => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                ecx = (ecx & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = ecx;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4D49CF => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x4D49D1;
                continue;
            }
            0x4D49D1 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                ecx = (ecx & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = ecx;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4D49DD => {
                eax = 0x22;
                ecx = 0x88DC72;
                edx = 0x88DAE0;
                pc = 0x4D49F0;
                continue;
            }
            0x4D49F0 => {
                esi = self.m.r32(edx);
                fl_a = esi; fl_b = self.m.r32(ecx);
                if fl_a != fl_b { pc = 0x4D4A08; continue; }
                pc = 0x4D49F6;
                continue;
            }
            0x4D49F6 => {
                fl_a = eax; fl_b = 4;
                eax = eax.wrapping_sub(4);
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                let addo = 4;
                edx = edx.wrapping_add(4);
                fl_a = edx; fl_b = addo;
                fl_a = eax; fl_b = 4;
                if fl_a >= fl_b { pc = 0x4D49F0; continue; }
                pc = 0x4D4A04;
                continue;
            }
            0x4D4A04 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x4D4A65; continue; }
                pc = 0x4D4A08;
                continue;
            }
            0x4D4A08 => {
                esi = (self.m.r8(edx) as u32);
                edi = (self.m.r8(ecx) as u32);
                fl_a = esi; fl_b = edi;
                esi = esi.wrapping_sub(edi);
                if fl_a != fl_b { pc = 0x4D4A57; continue; }
                pc = 0x4D4A12;
                continue;
            }
            0x4D4A12 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x4D4A65; continue; }
                pc = 0x4D4A1F;
                continue;
            }
            0x4D4A1F => {
                esi = (self.m.r8(edx) as u32);
                edi = (self.m.r8(ecx) as u32);
                fl_a = esi; fl_b = edi;
                esi = esi.wrapping_sub(edi);
                if fl_a != fl_b { pc = 0x4D4A57; continue; }
                pc = 0x4D4A29;
                continue;
            }
            0x4D4A29 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x4D4A65; continue; }
                pc = 0x4D4A36;
                continue;
            }
            0x4D4A36 => {
                esi = (self.m.r8(edx) as u32);
                edi = (self.m.r8(ecx) as u32);
                fl_a = esi; fl_b = edi;
                esi = esi.wrapping_sub(edi);
                if fl_a != fl_b { pc = 0x4D4A57; continue; }
                pc = 0x4D4A40;
                continue;
            }
            0x4D4A40 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x4D4A65; continue; }
                pc = 0x4D4A4D;
                continue;
            }
            0x4D4A4D => {
                esi = (self.m.r8(edx) as u32);
                edx = (self.m.r8(ecx) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x4D4A65; continue; }
                pc = 0x4D4A57;
                continue;
            }
            0x4D4A57 => {
                fl_a = esi & esi; fl_b = 0;
                eax = 1;
                if (fl_a as i32) > 0 { pc = 0x4D4A67; continue; }
                pc = 0x4D4A60;
                continue;
            }
            0x4D4A60 => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x4D4A67;
                continue;
            }
            0x4D4A65 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x4D4A67;
                continue;
            }
            0x4D4A67 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x4D4B0B; continue; }
                pc = 0x4D4A6F;
                continue;
            }
            0x4D4A6F => {
                ecx = (ecx & !0xFF) | (((self.m.r8(0x88DC18) as u32)) & 0xFF);
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = (((self.m.r8(0x88DDAA) as u32)) & 0xFF);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = (eax & !0xFF) | (((fl_a != fl_b) as u32) & 0xFF);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4D4A81 => {
                edx = 0xB6;
                eax = 0x88DC94;
                ecx = 0x88DB02;
                pc = 0x4D4A90;
                continue;
            }
            0x4D4A90 => {
                esi = self.m.r32(ecx);
                fl_a = esi; fl_b = self.m.r32(eax);
                if fl_a != fl_b { pc = 0x4D4AA8; continue; }
                pc = 0x4D4A96;
                continue;
            }
            0x4D4A96 => {
                fl_a = edx; fl_b = 4;
                edx = edx.wrapping_sub(4);
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                fl_a = edx; fl_b = 4;
                if fl_a >= fl_b { pc = 0x4D4A90; continue; }
                pc = 0x4D4AA4;
                continue;
            }
            0x4D4AA4 => {
                fl_a = edx & edx; fl_b = 0;
                if fl_a == 0 { pc = 0x4D4B05; continue; }
                pc = 0x4D4AA8;
                continue;
            }
            0x4D4AA8 => {
                esi = (self.m.r8(ecx) as u32);
                edi = (self.m.r8(eax) as u32);
                fl_a = esi; fl_b = edi;
                esi = esi.wrapping_sub(edi);
                if fl_a != fl_b { pc = 0x4D4AF7; continue; }
                pc = 0x4D4AB2;
                continue;
            }
            0x4D4AB2 => {
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = edx & edx; fl_b = 0;
                if fl_a == 0 { pc = 0x4D4B05; continue; }
                pc = 0x4D4ABF;
                continue;
            }
            0x4D4ABF => {
                esi = (self.m.r8(ecx) as u32);
                edi = (self.m.r8(eax) as u32);
                fl_a = esi; fl_b = edi;
                esi = esi.wrapping_sub(edi);
                if fl_a != fl_b { pc = 0x4D4AF7; continue; }
                pc = 0x4D4AC9;
                continue;
            }
            0x4D4AC9 => {
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = edx & edx; fl_b = 0;
                if fl_a == 0 { pc = 0x4D4B05; continue; }
                pc = 0x4D4AD6;
                continue;
            }
            0x4D4AD6 => {
                esi = (self.m.r8(ecx) as u32);
                edi = (self.m.r8(eax) as u32);
                fl_a = esi; fl_b = edi;
                esi = esi.wrapping_sub(edi);
                if fl_a != fl_b { pc = 0x4D4AF7; continue; }
                pc = 0x4D4AE0;
                continue;
            }
            0x4D4AE0 => {
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = edx & edx; fl_b = 0;
                if fl_a == 0 { pc = 0x4D4B05; continue; }
                pc = 0x4D4AED;
                continue;
            }
            0x4D4AED => {
                esi = (self.m.r8(ecx) as u32);
                edx = (self.m.r8(eax) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x4D4B05; continue; }
                pc = 0x4D4AF7;
                continue;
            }
            0x4D4AF7 => {
                fl_a = esi & esi; fl_b = 0;
                eax = 1;
                if (fl_a as i32) > 0 { pc = 0x4D4B07; continue; }
                pc = 0x4D4B00;
                continue;
            }
            0x4D4B00 => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x4D4B07;
                continue;
            }
            0x4D4B05 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x4D4B07;
                continue;
            }
            0x4D4B07 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x4D4B13; continue; }
                pc = 0x4D4B0B;
                continue;
            }
            0x4D4B0B => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4D4B13 => {
                eax = 0x4C;
                ecx = 0x88DD4A;
                edx = 0x88DBB8;
                pc = 0x4D4B22;
                continue;
            }
            0x4D4B22 => {
                esi = self.m.r32(edx);
                fl_a = esi; fl_b = self.m.r32(ecx);
                if fl_a != fl_b { pc = 0x4D4B3A; continue; }
                pc = 0x4D4B28;
                continue;
            }
            0x4D4B28 => {
                fl_a = eax; fl_b = 4;
                eax = eax.wrapping_sub(4);
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                let addo = 4;
                edx = edx.wrapping_add(4);
                fl_a = edx; fl_b = addo;
                fl_a = eax; fl_b = 4;
                if fl_a >= fl_b { pc = 0x4D4B22; continue; }
                pc = 0x4D4B36;
                continue;
            }
            0x4D4B36 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x4D4B97; continue; }
                pc = 0x4D4B3A;
                continue;
            }
            0x4D4B3A => {
                esi = (self.m.r8(edx) as u32);
                edi = (self.m.r8(ecx) as u32);
                fl_a = esi; fl_b = edi;
                esi = esi.wrapping_sub(edi);
                if fl_a != fl_b { pc = 0x4D4B89; continue; }
                pc = 0x4D4B44;
                continue;
            }
            0x4D4B44 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x4D4B97; continue; }
                pc = 0x4D4B51;
                continue;
            }
            0x4D4B51 => {
                esi = (self.m.r8(edx) as u32);
                edi = (self.m.r8(ecx) as u32);
                fl_a = esi; fl_b = edi;
                esi = esi.wrapping_sub(edi);
                if fl_a != fl_b { pc = 0x4D4B89; continue; }
                pc = 0x4D4B5B;
                continue;
            }
            0x4D4B5B => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x4D4B97; continue; }
                pc = 0x4D4B68;
                continue;
            }
            0x4D4B68 => {
                esi = (self.m.r8(edx) as u32);
                edi = (self.m.r8(ecx) as u32);
                fl_a = esi; fl_b = edi;
                esi = esi.wrapping_sub(edi);
                if fl_a != fl_b { pc = 0x4D4B89; continue; }
                pc = 0x4D4B72;
                continue;
            }
            0x4D4B72 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x4D4B97; continue; }
                pc = 0x4D4B7F;
                continue;
            }
            0x4D4B7F => {
                esi = (self.m.r8(edx) as u32);
                eax = (self.m.r8(ecx) as u32);
                fl_a = esi; fl_b = eax;
                esi = esi.wrapping_sub(eax);
                if fl_a == fl_b { pc = 0x4D4B97; continue; }
                pc = 0x4D4B89;
                continue;
            }
            0x4D4B89 => {
                fl_a = esi & esi; fl_b = 0;
                eax = 1;
                if (fl_a as i32) > 0 { pc = 0x4D4B99; continue; }
                pc = 0x4D4B92;
                continue;
            }
            0x4D4B92 => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x4D4B99;
                continue;
            }
            0x4D4B97 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x4D4B99;
                continue;
            }
            0x4D4B99 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x4D4B0B; continue; }
                pc = 0x4D4BA1;
                continue;
            }
            0x4D4BA1 => {
                ecx = (ecx & !0xFF) | (((self.m.r8(0x88DAFA) as u32)) & 0xFF);
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = (((self.m.r8(0x88DC8C) as u32)) & 0xFF);
                if fl_a != fl_b { pc = 0x4D4B0B; continue; }
                pc = 0x4D4BB3;
                continue;
            }
            0x4D4BB3 => {
                edx = (edx & !0xFF) | (((self.m.r8(0x88DAFE) as u32)) & 0xFF);
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = (((self.m.r8(0x88DC90) as u32)) & 0xFF);
                if fl_a != fl_b { pc = 0x4D4B0B; continue; }
                pc = 0x4D4BC5;
                continue;
            }
            0x4D4BC5 => {
                eax = (eax & !0xFF) | (((self.m.r8(0x88DAFF) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = (((self.m.r8(0x88DC91) as u32)) & 0xFF);
                if fl_a != fl_b { pc = 0x4D4B0B; continue; }
                pc = 0x4D4BD6;
                continue;
            }
            0x4D4BD6 => {
                ecx = (ecx & !0xFF) | (((self.m.r8(0x88DB00) as u32)) & 0xFF);
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = (((self.m.r8(0x88DC92) as u32)) & 0xFF);
                if fl_a != fl_b { pc = 0x4D4B0B; continue; }
                pc = 0x4D4BE8;
                continue;
            }
            0x4D4BE8 => {
                edx = (edx & !0xFF) | (((self.m.r8(0x88DB01) as u32)) & 0xFF);
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = (((self.m.r8(0x88DC93) as u32)) & 0xFF);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = (eax & !0xFF) | (((fl_a != fl_b) as u32) & 0xFF);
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

    /// WA 0x4d4f30 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4d4f30(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4D4F30, 0);
        let mut pc = 0x4D4F30u32;
        loop {
            match pc {
            0x4D4F30 => {
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_sub(0);
                if fl_a == fl_b { pc = 0x4D4F67; continue; }
                pc = 0x4D4F35;
                continue;
            }
            0x4D4F35 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                if fl_a == fl_b { pc = 0x4D4F40; continue; }
                pc = 0x4D4F3A;
                continue;
            }
            0x4D4F3A => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                eax = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4D4F40 => {
                fl_a = (((self.m.r8(0x88DAF9) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x4D4F70; continue; }
                pc = 0x4D4F49;
                continue;
            }
            0x4D4F49 => {
                fl_a = (((self.m.r8(0x88DAFC) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x4D4F70; continue; }
                pc = 0x4D4F52;
                continue;
            }
            0x4D4F52 => {
                fl_a = (((self.m.r8(0x88DAFD) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x4D4F70; continue; }
                pc = 0x4D4F5B;
                continue;
            }
            0x4D4F5B => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((self.m.r8(0x88DAFB) as u32)) & 0xFF); fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | (((fl_a != fl_b) as u32) & 0xFF);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4D4F67 => {
                fl_a = (((self.m.r8(0x88DAFA) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x4D4F76; continue; }
                pc = 0x4D4F70;
                continue;
            }
            0x4D4F70 => {
                eax = 1;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4D4F76 => {
                fl_a = (((self.m.r8(0x88DAFE) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x4D4F70; continue; }
                pc = 0x4D4F7F;
                continue;
            }
            0x4D4F7F => {
                fl_a = (((self.m.r8(0x88DAFF) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x4D4F70; continue; }
                pc = 0x4D4F88;
                continue;
            }
            0x4D4F88 => {
                fl_a = (((self.m.r8(0x88DB00) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x4D4F70; continue; }
                pc = 0x4D4F91;
                continue;
            }
            0x4D4F91 => {
                fl_a = (((self.m.r8(0x88DB01) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x4D4F70; continue; }
                pc = 0x4D4F9A;
                continue;
            }
            0x4D4F9A => {
                fl_a = (((self.m.r8(0x88DBA0) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x4D4F70; continue; }
                pc = 0x4D4FA3;
                continue;
            }
            0x4D4FA3 => {
                fl_a = (((self.m.r8(0x88DBA8) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x4D4F70; continue; }
                pc = 0x4D4FAC;
                continue;
            }
            0x4D4FAC => {
                fl_a = (((self.m.r8(0x88DBA4) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x4D4F70; continue; }
                pc = 0x4D4FB5;
                continue;
            }
            0x4D4FB5 => {
                fl_a = (((self.m.r8(0x88DBB0) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x4D4F70; continue; }
                pc = 0x4D4FBE;
                continue;
            }
            0x4D4FBE => {
                fl_a = (((self.m.r8(0x88DBAC) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x4D4F70; continue; }
                pc = 0x4D4FC7;
                continue;
            }
            0x4D4FC7 => {
                fl_a = (((self.m.r8(0x88DBB4) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x4D4F70; continue; }
                pc = 0x4D4FD0;
                continue;
            }
            0x4D4FD0 => {
                fl_a = (((self.m.r8(0x88DBA2) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x4D4F70; continue; }
                pc = 0x4D4FD9;
                continue;
            }
            0x4D4FD9 => {
                fl_a = (((self.m.r8(0x88DBAA) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x4D4F70; continue; }
                pc = 0x4D4FE2;
                continue;
            }
            0x4D4FE2 => {
                fl_a = (((self.m.r8(0x88DBA6) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x4D4F70; continue; }
                pc = 0x4D4FEB;
                continue;
            }
            0x4D4FEB => {
                fl_a = (((self.m.r8(0x88DBB2) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x4D4F70; continue; }
                pc = 0x4D4FF8;
                continue;
            }
            0x4D4FF8 => {
                fl_a = (((self.m.r8(0x88DBAE) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x4D4F70; continue; }
                pc = 0x4D5005;
                continue;
            }
            0x4D5005 => {
                fl_a = (((self.m.r8(0x88DBB6) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x4D4F70; continue; }
                pc = 0x4D5012;
                continue;
            }
            0x4D5012 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((self.m.r8(0x88DBA1) as u32)) & 0xFF); fl_b = ((5) & 0xFF);
                eax = (eax & !0xFF) | ((((fl_a as u8 as i8) >= (fl_b as u8 as i8)) as u32) & 0xFF);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

}
