//! Part of wagen.rs (generated: do not edit).

use crate::wa::call::Regs;
use crate::wa::{Gap, Wa};

impl Wa {
    /// WA 0x568220 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_568220(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x568220, 0);
        let mut pc = 0x568220u32;
        loop {
            match pc {
            0x568220 => {
                fl_a = esp; fl_b = 0x3C;
                esp = esp.wrapping_sub(0x3C);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                eax = esp.wrapping_add(0x38);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x38);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = esp.wrapping_add(0x50);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56823C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5690b0(&mut r) { self.gen_bt.push(0x56823C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x568220, 0x56823C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x568241);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_569130(&mut r) { self.gen_bt.push(0x568241); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x568220, 0x568241);
                fl_a = eax; fl_b = 0xFFFFFFFF;
                eax = (eax & !0xFF) | ((((fl_a as i32) >= (fl_b as i32)) as u32) & 0xFF);
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esp.wrapping_add(0x13), ((eax & 0xFF)) as u8);
                if fl_a == 0 { pc = 0x568263; continue; }
                pc = 0x568251;
                continue;
            }
            0x568251 => {
                eax = 0x17;
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(0x50));
                eax = eax.wrapping_sub(self.m.r32(esi.wrapping_add(0x50)));
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                let addo = self.m.r32(esi.wrapping_add(0x60));
                eax = eax.wrapping_add(self.m.r32(esi.wrapping_add(0x60)));
                fl_a = eax; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x44), (eax));
                pc = 0x568263;
                continue;
            }
            0x568263 => {
                eax = self.m.r32(esi.wrapping_add(4));
                ebx = self.m.r32(esi.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x20));
                ecx = self.m.r32(esi);
                eax = self.m.r32(ecx.wrapping_add(0x7324));
                self.m.w32(esp.wrapping_add(0x14), (eax));
                eax = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x64), (6));
                self.m.w32(esi.wrapping_add(0x68), (0x21));
                self.m.w32(esi.wrapping_add(0x6C), (edx));
                edi = esi.wrapping_add(0x78);
                ecx = 0x41;
                while ecx != 0 { self.m.w32(edi, eax); edi = edi.wrapping_add(4); ecx -= 1; }
                eax = self.m.r32(esi);
                self.m.w32(esi.wrapping_add(0x1B0), (edx));
                self.m.w32(esi.wrapping_add(0x1B4), (edx));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                ebp = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((self.m.r8(ecx.wrapping_add(0xDB08)) as u32)) & 0xFF); fl_b = (((edx & 0xFF)) & 0xFF);
                self.m.w32(esp.wrapping_add(0x30), (ebx));
                self.m.w32(esp.wrapping_add(0x18), (ebp));
                if fl_a == fl_b { pc = 0x5682BF; continue; }
                pc = 0x5682B6;
                continue;
            }
            0x5682B6 => {
                fl_a = (((self.m.r8(ecx.wrapping_add(0xD9DC)) as u32)) & 0xFF); fl_b = ((0xC) & 0xFF);
                if fl_a == fl_b { pc = 0x568305; continue; }
                pc = 0x5682BF;
                continue;
            }
            0x5682BF => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((self.m.r8(ecx.wrapping_add(0x44C)) as u32)) & 0xFF); fl_b = (((edx & 0xFF)) & 0xFF);
                if fl_a <= fl_b { pc = 0x568533; continue; }
                pc = 0x5682CD;
                continue;
            }
            0x5682CD => {
                eax = ecx;
                let addo = 0x450;
                eax = eax.wrapping_add(0x450);
                fl_a = eax; fl_b = addo;
                pc = 0x5682D4;
                continue;
            }
            0x5682D4 => {
                edx = (((self.m.r8(eax.wrapping_add(3)) as u32) as u8 as i8 as i32) as u32);
                fl_a = edx; fl_b = ebx;
                if fl_a != fl_b { pc = 0x5682E6; continue; }
                pc = 0x5682DC;
                continue;
            }
            0x5682DC => {
                edx = (edx & !0xFF) | (((self.m.r8(eax) as u32)) & 0xFF);
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = (((self.m.r8(ecx.wrapping_add(0xD9DC)) as u32)) & 0xFF);
                if fl_a == fl_b { pc = 0x568303; continue; }
                pc = 0x5682E6;
                continue;
            }
            0x5682E6 => {
                edx = self.m.r32(esi);
                edx = self.m.r32(edx.wrapping_add(0x24));
                edx = (self.m.r8(edx.wrapping_add(0x44C)) as u32);
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                let addo = 0xBB8;
                eax = eax.wrapping_add(0xBB8);
                fl_a = eax; fl_b = addo;
                fl_a = edi; fl_b = edx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5682D4; continue; }
                pc = 0x5682FE;
                continue;
            }
            0x5682FE => {
                pc = 0x568533;
                continue;
            }
            0x568303 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x568305;
                continue;
            }
            0x568305 => {
                eax = esi.wrapping_add(0x17C);
                self.m.w32(esp.wrapping_add(0x1C), (edx));
                self.m.w32(esp.wrapping_add(0x20), (0x1E));
                self.m.w32(esp.wrapping_add(0x2C), (eax));
                pc = 0x568320;
                continue;
            }
            0x568320 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                eax = edx.wrapping_add(1);
                ebx = 0x1D0;
                pc = 0x56832A;
                continue;
            }
            0x56832A => {
                fl_a = edx; fl_b = 5;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5684EC; continue; }
                pc = 0x568333;
                continue;
            }
            0x568333 => {
                ecx = self.m.r32(esp.wrapping_add(0x30));
                edi = self.m.r32(esi);
                ecx = ecx.wrapping_mul(0x8E);
                ebp = ecx.wrapping_add(eax.wrapping_mul(1));
                fl_a = self.m.r32(edi.wrapping_add(ebp.wrapping_mul(4)).wrapping_add(0x64DC)); fl_b = 0;
                if fl_a == fl_b { pc = 0x568384; continue; }
                pc = 0x56834C;
                continue;
            }
            0x56834C => {
                ebp = ecx.wrapping_add(eax.wrapping_mul(1));
                fl_a = self.m.r32(edi.wrapping_add(ebp.wrapping_mul(4)).wrapping_add(0x65F8)); fl_b = 0xFFFFFFFF;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x568368; continue; }
                pc = 0x568359;
                continue;
            }
            0x568359 => {
                ebp = self.m.r32(edi.wrapping_add(0x24));
                fl_a = self.m.r32(ebp.wrapping_add(0xD778)); fl_b = 0x196;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x568384; continue; }
                pc = 0x568368;
                continue;
            }
            0x568368 => {
                edi = self.m.r32(edi.wrapping_add(0x510));
                edi = self.m.r32(edi.wrapping_add(ebx.wrapping_mul(1)).wrapping_add(8));
                fl_a = edi; fl_b = self.m.r32(esp.wrapping_add(0x1C));
                if fl_a != fl_b { pc = 0x568384; continue; }
                pc = 0x568378;
                continue;
            }
            0x568378 => {
                edi = self.m.r32(esp.wrapping_add(0x20));
                let addo = edx;
                edi = edi.wrapping_add(edx);
                fl_a = edi; fl_b = addo;
                self.m.w32(esi.wrapping_add(edi.wrapping_mul(4)), (eax));
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                pc = 0x568384;
                continue;
            }
            0x568384 => {
                fl_a = edx; fl_b = 5;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5684EC; continue; }
                pc = 0x56838D;
                continue;
            }
            0x56838D => {
                edi = self.m.r32(esi);
                ebp = ecx.wrapping_add(eax.wrapping_mul(1));
                fl_a = self.m.r32(edi.wrapping_add(ebp.wrapping_mul(4)).wrapping_add(0x64E0)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5683DA; continue; }
                pc = 0x56839C;
                continue;
            }
            0x56839C => {
                ebp = ecx.wrapping_add(eax.wrapping_mul(1));
                fl_a = self.m.r32(edi.wrapping_add(ebp.wrapping_mul(4)).wrapping_add(0x65FC)); fl_b = 0xFFFFFFFF;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5683B8; continue; }
                pc = 0x5683A9;
                continue;
            }
            0x5683A9 => {
                ebp = self.m.r32(edi.wrapping_add(0x24));
                fl_a = self.m.r32(ebp.wrapping_add(0xD778)); fl_b = 0x196;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5683DA; continue; }
                pc = 0x5683B8;
                continue;
            }
            0x5683B8 => {
                edi = self.m.r32(edi.wrapping_add(0x510));
                edi = self.m.r32(edi.wrapping_add(ebx.wrapping_mul(1)).wrapping_add(0x1D8));
                fl_a = edi; fl_b = self.m.r32(esp.wrapping_add(0x1C));
                if fl_a != fl_b { pc = 0x5683DA; continue; }
                pc = 0x5683CB;
                continue;
            }
            0x5683CB => {
                ebp = self.m.r32(esp.wrapping_add(0x20));
                let addo = edx;
                ebp = ebp.wrapping_add(edx);
                fl_a = ebp; fl_b = addo;
                edi = eax.wrapping_add(1);
                self.m.w32(esi.wrapping_add(ebp.wrapping_mul(4)), (edi));
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                pc = 0x5683DA;
                continue;
            }
            0x5683DA => {
                fl_a = edx; fl_b = 5;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5684EC; continue; }
                pc = 0x5683E3;
                continue;
            }
            0x5683E3 => {
                edi = self.m.r32(esi);
                ebp = ecx.wrapping_add(eax.wrapping_mul(1));
                fl_a = self.m.r32(edi.wrapping_add(ebp.wrapping_mul(4)).wrapping_add(0x64E4)); fl_b = 0;
                if fl_a == fl_b { pc = 0x568430; continue; }
                pc = 0x5683F2;
                continue;
            }
            0x5683F2 => {
                ebp = ecx.wrapping_add(eax.wrapping_mul(1));
                fl_a = self.m.r32(edi.wrapping_add(ebp.wrapping_mul(4)).wrapping_add(0x6600)); fl_b = 0xFFFFFFFF;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x56840E; continue; }
                pc = 0x5683FF;
                continue;
            }
            0x5683FF => {
                ebp = self.m.r32(edi.wrapping_add(0x24));
                fl_a = self.m.r32(ebp.wrapping_add(0xD778)); fl_b = 0x196;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x568430; continue; }
                pc = 0x56840E;
                continue;
            }
            0x56840E => {
                edi = self.m.r32(edi.wrapping_add(0x510));
                edi = self.m.r32(edi.wrapping_add(ebx.wrapping_mul(1)).wrapping_add(0x3A8));
                fl_a = edi; fl_b = self.m.r32(esp.wrapping_add(0x1C));
                if fl_a != fl_b { pc = 0x568430; continue; }
                pc = 0x568421;
                continue;
            }
            0x568421 => {
                ebp = self.m.r32(esp.wrapping_add(0x20));
                let addo = edx;
                ebp = ebp.wrapping_add(edx);
                fl_a = ebp; fl_b = addo;
                edi = eax.wrapping_add(2);
                self.m.w32(esi.wrapping_add(ebp.wrapping_mul(4)), (edi));
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                pc = 0x568430;
                continue;
            }
            0x568430 => {
                fl_a = edx; fl_b = 5;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5684EC; continue; }
                pc = 0x568439;
                continue;
            }
            0x568439 => {
                edi = self.m.r32(esi);
                ebp = ecx.wrapping_add(eax.wrapping_mul(1));
                fl_a = self.m.r32(edi.wrapping_add(ebp.wrapping_mul(4)).wrapping_add(0x64E8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x568486; continue; }
                pc = 0x568448;
                continue;
            }
            0x568448 => {
                ebp = ecx.wrapping_add(eax.wrapping_mul(1));
                fl_a = self.m.r32(edi.wrapping_add(ebp.wrapping_mul(4)).wrapping_add(0x6604)); fl_b = 0xFFFFFFFF;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x568464; continue; }
                pc = 0x568455;
                continue;
            }
            0x568455 => {
                ebp = self.m.r32(edi.wrapping_add(0x24));
                fl_a = self.m.r32(ebp.wrapping_add(0xD778)); fl_b = 0x196;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x568486; continue; }
                pc = 0x568464;
                continue;
            }
            0x568464 => {
                edi = self.m.r32(edi.wrapping_add(0x510));
                edi = self.m.r32(edi.wrapping_add(ebx.wrapping_mul(1)).wrapping_add(0x578));
                fl_a = edi; fl_b = self.m.r32(esp.wrapping_add(0x1C));
                if fl_a != fl_b { pc = 0x568486; continue; }
                pc = 0x568477;
                continue;
            }
            0x568477 => {
                ebp = self.m.r32(esp.wrapping_add(0x20));
                let addo = edx;
                ebp = ebp.wrapping_add(edx);
                fl_a = ebp; fl_b = addo;
                edi = eax.wrapping_add(3);
                self.m.w32(esi.wrapping_add(ebp.wrapping_mul(4)), (edi));
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                pc = 0x568486;
                continue;
            }
            0x568486 => {
                fl_a = edx; fl_b = 5;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5684EC; continue; }
                pc = 0x56848B;
                continue;
            }
            0x56848B => {
                edi = self.m.r32(esi);
                ebp = ecx.wrapping_add(eax.wrapping_mul(1));
                fl_a = self.m.r32(edi.wrapping_add(ebp.wrapping_mul(4)).wrapping_add(0x64EC)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5684D7; continue; }
                pc = 0x56849A;
                continue;
            }
            0x56849A => {
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                fl_a = self.m.r32(edi.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0x6608)); fl_b = 0xFFFFFFFF;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5684B5; continue; }
                pc = 0x5684A6;
                continue;
            }
            0x5684A6 => {
                ecx = self.m.r32(edi.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 0x196;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5684D7; continue; }
                pc = 0x5684B5;
                continue;
            }
            0x5684B5 => {
                ecx = self.m.r32(edi.wrapping_add(0x510));
                ecx = self.m.r32(ecx.wrapping_add(ebx.wrapping_mul(1)).wrapping_add(0x748));
                fl_a = ecx; fl_b = self.m.r32(esp.wrapping_add(0x1C));
                if fl_a != fl_b { pc = 0x5684D7; continue; }
                pc = 0x5684C8;
                continue;
            }
            0x5684C8 => {
                edi = self.m.r32(esp.wrapping_add(0x20));
                let addo = edx;
                edi = edi.wrapping_add(edx);
                fl_a = edi; fl_b = addo;
                ecx = eax.wrapping_add(4);
                self.m.w32(esi.wrapping_add(edi.wrapping_mul(4)), (ecx));
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                pc = 0x5684D7;
                continue;
            }
            0x5684D7 => {
                let addo = 0x910;
                ebx = ebx.wrapping_add(0x910);
                fl_a = ebx; fl_b = addo;
                let addo = 5;
                eax = eax.wrapping_add(5);
                fl_a = eax; fl_b = addo;
                fl_a = ebx; fl_b = 0x80B0;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x56832A; continue; }
                pc = 0x5684EC;
                continue;
            }
            0x5684EC => {
                fl_a = edx; fl_b = self.m.r32(esi.wrapping_add(0x1B0));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5684FA; continue; }
                pc = 0x5684F4;
                continue;
            }
            0x5684F4 => {
                self.m.w32(esi.wrapping_add(0x1B0), (edx));
                pc = 0x5684FA;
                continue;
            }
            0x5684FA => {
                fl_a = edx & edx; fl_b = 0;
                ebp = self.m.r32(esp.wrapping_add(0x18));
                if fl_a == 0 { pc = 0x56851F; continue; }
                pc = 0x568502;
                continue;
            }
            0x568502 => {
                eax = self.m.r32(esp.wrapping_add(0x2C));
                edx = self.m.r32(esp.wrapping_add(0x1C));
                self.m.w32(eax, (edx));
                let addo = 1;
                ebp = ebp.wrapping_add(1);
                fl_a = ebp; fl_b = addo;
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                let addo = 5;
                { let v = (self.m.r32(esp.wrapping_add(0x20)).wrapping_add(5)); self.m.w32(esp.wrapping_add(0x20), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x20)); fl_b = addo;
                self.m.w32(esp.wrapping_add(0x18), (ebp));
                self.m.w32(esp.wrapping_add(0x2C), (eax));
                pc = 0x56851F;
                continue;
            }
            0x56851F => {
                eax = self.m.r32(esp.wrapping_add(0x1C));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0xD;
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x568320; continue; }
                pc = 0x568533;
                continue;
            }
            0x568533 => {
                eax = self.m.r32(esi.wrapping_add(0x68));
                ecx = self.m.r32(esi.wrapping_add(0x6C));
                self.m.w32(esi.wrapping_add(0x1B4), (ebp));
                ebp = ebp.wrapping_mul(0x1D);
                let addo = self.m.r32(esi.wrapping_add(0x74));
                ebp = ebp.wrapping_add(self.m.r32(esi.wrapping_add(0x74)));
                fl_a = ebp; fl_b = addo;
                let addo = 0x90;
                eax = eax.wrapping_add(0x90);
                fl_a = eax; fl_b = addo;
                fl_a = (((self.m.r8(esi.wrapping_add(0x1C4)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                self.m.w32(esi.wrapping_add(0x1B0), (5));
                edx = ecx.wrapping_add(ebp.wrapping_mul(1)).wrapping_add(6);
                if fl_a == fl_b { pc = 0x568564; continue; }
                pc = 0x568561;
                continue;
            }
            0x568561 => {
                let addo = 0x15;
                edx = edx.wrapping_add(0x15);
                fl_a = edx; fl_b = addo;
                pc = 0x568564;
                continue;
            }
            0x568564 => {
                ecx = self.m.r32(esi);
                edi = self.m.r32(ecx.wrapping_add(0x138));
                ebx = self.m.r32(edi.wrapping_add(0x14));
                fl_a = eax; fl_b = ebx;
                self.m.w32(esp.wrapping_add(0x24), (ebx));
                edi = self.m.r32(edi.wrapping_add(0x18));
                self.m.w32(esp.wrapping_add(0x1C), (edi));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x568580; continue; }
                pc = 0x56857E;
                continue;
            }
            0x56857E => {
                eax = ebx;
                pc = 0x568580;
                continue;
            }
            0x568580 => {
                fl_a = edx; fl_b = edi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x568586; continue; }
                pc = 0x568584;
                continue;
            }
            0x568584 => {
                edx = edi;
                pc = 0x568586;
                continue;
            }
            0x568586 => {
                self.m.w32(esi.wrapping_add(0x4C), (eax));
                self.m.w32(esi.wrapping_add(0x50), (edx));
                edi = self.m.r32(ecx.wrapping_add(0x7328));
                ecx = self.m.r32(ecx.wrapping_add(0x138));
                self.m.w32(esp.wrapping_add(0x20), (edi));
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = edi;
                self.m.w32(esp.wrapping_add(0x28), (eax));
                self.m.w32(esp.wrapping_add(0x30), (edi));
                self.m.w32(esp.wrapping_add(0x2C), (edi));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x568601; continue; }
                pc = 0x5685AE;
                continue;
            }
            0x5685AE => {
                fl_a = edx; fl_b = edi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x568601; continue; }
                pc = 0x5685B2;
                continue;
            }
            0x5685B2 => {
                fl_a = self.m.r32(ecx.wrapping_add(0x24)); fl_b = edi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x568601; continue; }
                pc = 0x5685B7;
                continue;
            }
            0x5685B7 => {
                fl_a = self.m.r32(ecx.wrapping_add(0x28)); fl_b = edi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x568601; continue; }
                pc = 0x5685BC;
                continue;
            }
            0x5685BC => {
                edi = self.m.r32(ecx.wrapping_add(0x1C));
                fl_a = eax; fl_b = edi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x568601; continue; }
                pc = 0x5685C3;
                continue;
            }
            0x5685C3 => {
                ebx = self.m.r32(ecx.wrapping_add(0x20));
                fl_a = edx; fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x568601; continue; }
                pc = 0x5685CA;
                continue;
            }
            0x5685CA => {
                fl_a = edi & edi; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x5685D2; continue; }
                pc = 0x5685CE;
                continue;
            }
            0x5685CE => {
                self.m.w32(esp.wrapping_add(0x2C), (edi));
                pc = 0x5685D2;
                continue;
            }
            0x5685D2 => {
                fl_a = ebx & ebx; fl_b = 0;
                if (fl_a as i32) > 0 { pc = 0x5685DA; continue; }
                pc = 0x5685D6;
                continue;
            }
            0x5685D6 => {
                ebx = self.m.r32(esp.wrapping_add(0x30));
                pc = 0x5685DA;
                continue;
            }
            0x5685DA => {
                ebp = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = eax; fl_b = ebp;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5685E5; continue; }
                pc = 0x5685E1;
                continue;
            }
            0x5685E1 => {
                ebp = self.m.r32(esp.wrapping_add(0x28));
                pc = 0x5685E5;
                continue;
            }
            0x5685E5 => {
                eax = self.m.r32(ecx.wrapping_add(0x28));
                fl_a = edx; fl_b = eax;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5685EE; continue; }
                pc = 0x5685EC;
                continue;
            }
            0x5685EC => {
                edx = eax;
                pc = 0x5685EE;
                continue;
            }
            0x5685EE => {
                edi = self.m.r32(esp.wrapping_add(0x20));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x34));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x568601);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x568601); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x568220, 0x568601);
                pc = 0x568601;
                continue;
            }
            0x568601 => {
                ecx = self.m.r32(esi);
                ecx = self.m.r32(ecx.wrapping_add(0x138));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x14));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x568616);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x568616); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x568220, 0x568616);
                ecx = self.m.r32(esi);
                ecx = self.m.r32(ecx.wrapping_add(0x138));
                eax = self.m.r32(esi.wrapping_add(0x4C));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x14));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x568630);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x568630); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x568220, 0x568630);
                eax = self.m.r32(esi);
                ecx = self.m.r32(eax.wrapping_add(0x138));
                eax = self.m.r32(esi.wrapping_add(0x50));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x14));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56864A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56864A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x568220, 0x56864A);
                eax = self.m.r32(esi);
                ecx = self.m.r32(eax.wrapping_add(0x138));
                eax = self.m.r32(esi.wrapping_add(0x50));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x14));
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x4C));
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x568669);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x568669); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x568220, 0x568669);
                fl_a = (((self.m.r8(esi.wrapping_add(0x1C4)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x56874F; continue; }
                pc = 0x568676;
                continue;
            }
            0x568676 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(0x38)); fl_b = eax;
                self.m.w32(esp.wrapping_add(0x28), (eax));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x56874F; continue; }
                pc = 0x568685;
                continue;
            }
            0x568685 => {
                ebp = 0;
                fl_a = 0; fl_b = 0;
                ecx = esi.wrapping_add(0x20);
                self.m.w32(esp.wrapping_add(0x18), (ebp));
                self.m.w32(esp.wrapping_add(0x20), (ecx));
                pc = 0x568692;
                continue;
            }
            0x568692 => {
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(4));
                eax = eax.wrapping_sub(self.m.r32(esi.wrapping_add(4)));
                edx = self.m.r32(esp.wrapping_add(0x20));
                edx = self.m.r32(edx);
                edx = self.m.r32(esi.wrapping_add(edx.wrapping_mul(4)).wrapping_add(8));
                ecx = self.m.r32(esi);
                edx = self.m.r32(ecx.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x730C));
                ebx = self.m.r32(esi.wrapping_add(0x50));
                ecx = self.m.r32(ecx.wrapping_add(0x138));
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                eax = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                eax = eax & 3;
                fl_a = eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x30), (edx));
                edi = ebx;
                edx = ebp;
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                fl_a = edi; fl_b = eax;
                edi = edi.wrapping_sub(eax);
                ebx = ebx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x12);
                let addo = 0x1B;
                edx = edx.wrapping_add(0x1B);
                fl_a = edx; fl_b = addo;
                eax = eax.wrapping_add(ebp.wrapping_mul(1)).wrapping_add(5);
                fl_a = edi; fl_b = 5;
                edi = edi.wrapping_sub(5);
                fl_a = eax; fl_b = edx;
                self.m.w32(esp.wrapping_add(0x2C), (ebx));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x56872B; continue; }
                pc = 0x5686DA;
                continue;
            }
            0x5686DA => {
                fl_a = ebx; fl_b = edi;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x56872B; continue; }
                pc = 0x5686DE;
                continue;
            }
            0x5686DE => {
                fl_a = eax; fl_b = self.m.r32(ecx.wrapping_add(0x24));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x56872B; continue; }
                pc = 0x5686E3;
                continue;
            }
            0x5686E3 => {
                fl_a = ebx; fl_b = self.m.r32(ecx.wrapping_add(0x28));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x56872B; continue; }
                pc = 0x5686E8;
                continue;
            }
            0x5686E8 => {
                fl_a = edx; fl_b = self.m.r32(ecx.wrapping_add(0x1C));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x56872B; continue; }
                pc = 0x5686ED;
                continue;
            }
            0x5686ED => {
                fl_a = edi; fl_b = self.m.r32(ecx.wrapping_add(0x20));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x56872B; continue; }
                pc = 0x5686F2;
                continue;
            }
            0x5686F2 => {
                ebp = self.m.r32(ecx.wrapping_add(0x1C));
                fl_a = eax; fl_b = ebp;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5686FB; continue; }
                pc = 0x5686F9;
                continue;
            }
            0x5686F9 => {
                eax = ebp;
                pc = 0x5686FB;
                continue;
            }
            0x5686FB => {
                ebp = self.m.r32(ecx.wrapping_add(0x20));
                fl_a = ebx; fl_b = ebp;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x568706; continue; }
                pc = 0x568702;
                continue;
            }
            0x568702 => {
                self.m.w32(esp.wrapping_add(0x2C), (ebp));
                pc = 0x568706;
                continue;
            }
            0x568706 => {
                ebx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = edx; fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x56870F; continue; }
                pc = 0x56870D;
                continue;
            }
            0x56870D => {
                edx = ebx;
                pc = 0x56870F;
                continue;
            }
            0x56870F => {
                ebx = self.m.r32(ecx.wrapping_add(0x28));
                fl_a = edi; fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x568718; continue; }
                pc = 0x568716;
                continue;
            }
            0x568716 => {
                edi = ebx;
                pc = 0x568718;
                continue;
            }
            0x568718 => {
                ebp = self.m.r32(esp.wrapping_add(0x30));
                ebx = self.m.r32(ecx);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x38));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebx);
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56872B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56872B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x568220, 0x56872B);
                pc = 0x56872B;
                continue;
            }
            0x56872B => {
                eax = self.m.r32(esp.wrapping_add(0x28));
                ebp = self.m.r32(esp.wrapping_add(0x18));
                let addo = 4;
                { let v = (self.m.r32(esp.wrapping_add(0x20)).wrapping_add(4)); self.m.w32(esp.wrapping_add(0x20), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x20)); fl_b = addo;
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = 0x1D;
                ebp = ebp.wrapping_add(0x1D);
                fl_a = ebp; fl_b = addo;
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(0x38));
                self.m.w32(esp.wrapping_add(0x28), (eax));
                self.m.w32(esp.wrapping_add(0x18), (ebp));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x568692; continue; }
                pc = 0x56874F;
                continue;
            }
            0x56874F => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(0x38)); fl_b = ecx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5687D5; continue; }
                pc = 0x568756;
                continue;
            }
            0x568756 => {
                edx = self.m.r32(esi);
                eax = self.m.r32(edx.wrapping_add(0x24));
                edi = (self.m.r8(eax.wrapping_add(0xD0BC)) as u32);
                edx = esi.wrapping_add(0x20);
                pc = 0x568765;
                continue;
            }
            0x568765 => {
                eax = self.m.r32(edx);
                fl_a = eax; fl_b = edi;
                if fl_a >= fl_b { pc = 0x568782; continue; }
                pc = 0x56876B;
                continue;
            }
            0x56876B => {
                fl_a = (((self.m.r8(eax.wrapping_add(esi.wrapping_mul(1)).wrapping_add(0x1E0)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x568782; continue; }
                pc = 0x568775;
                continue;
            }
            0x568775 => {
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 4;
                edx = edx.wrapping_add(4);
                fl_a = edx; fl_b = addo;
                fl_a = ecx; fl_b = self.m.r32(esi.wrapping_add(0x38));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x568765; continue; }
                pc = 0x568780;
                continue;
            }
            0x568780 => {
                pc = 0x5687D5;
                continue;
            }
            0x568782 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x1B4), (0xD));
                fl_a = self.m.r32(esi.wrapping_add(0x1B4)); fl_b = edx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5687D5; continue; }
                pc = 0x568796;
                continue;
            }
            0x568796 => {
                eax = esi.wrapping_add(0x78);
                ebx = eax;
                edi = esi.wrapping_add(0x17C);
                pc = 0x5687A1;
                continue;
            }
            0x5687A1 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(edi, (edx));
                fl_a = self.m.r32(esi.wrapping_add(0x1B0)); fl_b = eax;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5687C4; continue; }
                pc = 0x5687AD;
                continue;
            }
            0x5687AD => {
                ecx = ebx;
                pc = 0x5687B0;
                continue;
            }
            0x5687B0 => {
                self.m.w32(ecx, (0));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(0x1B0));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5687B0; continue; }
                pc = 0x5687C4;
                continue;
            }
            0x5687C4 => {
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                let addo = 4;
                edi = edi.wrapping_add(4);
                fl_a = edi; fl_b = addo;
                let addo = 0x14;
                ebx = ebx.wrapping_add(0x14);
                fl_a = ebx; fl_b = addo;
                fl_a = edx; fl_b = self.m.r32(esi.wrapping_add(0x1B4));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5687A1; continue; }
                pc = 0x5687D5;
                continue;
            }
            0x5687D5 => {
                fl_a = self.m.r32(esi.wrapping_add(0x1B4)); fl_b = 0;
                self.m.w32(esp.wrapping_add(0x18), (0));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5689A9; continue; }
                pc = 0x5687EA;
                continue;
            }
            0x5687EA => {
                ecx = esi.wrapping_add(0x17C);
                self.m.w32(esp.wrapping_add(0x2C), (0));
                self.m.w32(esp.wrapping_add(0x28), (ecx));
                pc = 0x568800;
                continue;
            }
            0x568800 => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(0x1B0)); fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x568824; continue; }
                pc = 0x56880A;
                continue;
            }
            0x56880A => {
                ebp = self.m.r32(esp.wrapping_add(0x18));
                pc = 0x56880E;
                continue;
            }
            0x56880E => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x568819);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_567aa0(&mut r) { self.gen_bt.push(0x568819); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x568220, 0x568819);
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                fl_a = ebx; fl_b = self.m.r32(esi.wrapping_add(0x1B0));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x56880E; continue; }
                pc = 0x568824;
                continue;
            }
            0x568824 => {
                edx = self.m.r32(esi.wrapping_add(0x6C));
                eax = self.m.r32(esp.wrapping_add(0x2C));
                ebp = eax.wrapping_add(edx.wrapping_mul(1)).wrapping_add(4);
                ecx = esi;
                self.m.w32(esp.wrapping_add(0x3C), (ebp));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56883A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5694f0(&mut r) { self.gen_bt.push(0x56883A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x568220, 0x56883A);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x56887A; continue; }
                pc = 0x56883E;
                continue;
            }
            0x56883E => {
                ebx = 3;
                pc = 0x568843;
                continue;
            }
            0x568843 => {
                edi = edi | 0xFFFFFFFF;
                fl_a = edi; fl_b = 0;
                pc = 0x568846;
                continue;
            }
            0x568846 => {
                ecx = edi;
                ecx = ecx ^ ebx;
                fl_a = ecx; fl_b = 0;
                fl_a = (((ecx & 0xFF) & 1) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x56886A; continue; }
                pc = 0x56884F;
                continue;
            }
            0x56884F => {
                edx = self.m.r32(esi);
                ecx = self.m.r32(edx.wrapping_add(0x138));
                edx = self.m.r32(esi.wrapping_add(0x1C0));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x14));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edi.wrapping_add(ebp.wrapping_mul(1));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56886A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56886A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x568220, 0x56886A);
                pc = 0x56886A;
                continue;
            }
            0x56886A => {
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = edi; fl_b = 0x19;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x568846; continue; }
                pc = 0x568872;
                continue;
            }
            0x568872 => {
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                fl_a = ebx; fl_b = 0x1D;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x568843; continue; }
                pc = 0x56887A;
                continue;
            }
            0x56887A => {
                eax = self.m.r32(esi);
                ecx = self.m.r32(eax.wrapping_add(4));
                eax = self.m.r32(eax.wrapping_add(0x138));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x1C));
                edi = esp.wrapping_add(0x1C);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = esp.wrapping_add(0x28);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0x30));
                edi = self.m.r32(edi);
                edi = self.m.r32(edi.wrapping_mul(4).wrapping_add(0x6A6F04));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esi.wrapping_add(0x64));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5688AC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5688AC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x568220, 0x5688AC);
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5688B3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5694f0(&mut r) { self.gen_bt.push(0x5688B3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x568220, 0x5688B3);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x568988; continue; }
                pc = 0x5688BB;
                continue;
            }
            0x5688BB => {
                eax = self.m.r32(esi);
                ecx = self.m.r32(eax.wrapping_add(4));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x14));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5688C9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5688C9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x568220, 0x5688C9);
                edi = self.m.r32(esi.wrapping_add(0x64));
                ecx = self.m.r32(esp.wrapping_add(0x24));
                edx = edi.wrapping_add(ecx.wrapping_mul(1));
                fl_a = edi; fl_b = edx;
                self.m.w32(esp.wrapping_add(0x30), (eax));
                self.m.w8(esp.wrapping_add(0x20), (0) as u8);
                self.m.w8(esp.wrapping_add(0x21), (0) as u8);
                self.m.w8(esp.wrapping_add(0x22), (0) as u8);
                self.m.w8(esp.wrapping_add(0x23), (0) as u8);
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x568988; continue; }
                pc = 0x5688F3;
                continue;
            }
            0x5688F3 => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esp.wrapping_add(0x1C)); fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x568976; continue; }
                pc = 0x5688FB;
                continue;
            }
            0x5688FB => {
                pc = 0x568900;
                continue;
            }
            0x568900 => {
                eax = ebx;
                eax = eax ^ edi;
                fl_a = eax; fl_b = 0;
                fl_a = (((eax & 0xFF) & 1) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x56896D; continue; }
                pc = 0x568908;
                continue;
            }
            0x568908 => {
                ecx = self.m.r32(esp.wrapping_add(0x3C));
                edx = self.m.r32(esi);
                ebp = ebx.wrapping_add(ecx.wrapping_mul(1));
                ecx = self.m.r32(edx.wrapping_add(0x138));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x10));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x568920);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x568920); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x568220, 0x568920);
                ecx = self.m.r32(esp.wrapping_add(0x30));
                edx = (((self.m.r16(ecx) as u32) as u16 as i16 as i32) as u32);
                fl_a = eax; fl_b = edx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x568945; continue; }
                pc = 0x56892B;
                continue;
            }
            0x56892B => {
                edx = (((self.m.r16(ecx.wrapping_add(2)) as u32) as u16 as i16 as i32) as u32);
                fl_a = eax; fl_b = edx;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x568945; continue; }
                pc = 0x568933;
                continue;
            }
            0x568933 => {
                fl_a = (((self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x404)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x568945; continue; }
                pc = 0x56893D;
                continue;
            }
            0x56893D => {
                eax = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(4)).wrapping_add(4));
                self.m.w32(esp.wrapping_add(0x40), (eax));
                pc = 0x568945;
                continue;
            }
            0x568945 => {
                ecx = self.m.r32(esp.wrapping_add(0x20));
                ecx = ecx ^ self.m.r32(esp.wrapping_add(0x40));
                fl_a = ecx; fl_b = 0;
                fl_a = ecx & 0xFFFFFF; fl_b = 0;
                if fl_a != 0 { pc = 0x56896D; continue; }
                pc = 0x568955;
                continue;
            }
            0x568955 => {
                edx = self.m.r32(esi);
                ecx = self.m.r32(edx.wrapping_add(0x138));
                edx = self.m.r32(esi.wrapping_add(0x1C0));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x14));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56896D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56896D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x568220, 0x56896D);
                pc = 0x56896D;
                continue;
            }
            0x56896D => {
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                fl_a = ebx; fl_b = self.m.r32(esp.wrapping_add(0x1C));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x568900; continue; }
                pc = 0x568976;
                continue;
            }
            0x568976 => {
                ecx = self.m.r32(esi.wrapping_add(0x64));
                let addo = self.m.r32(esp.wrapping_add(0x24));
                ecx = ecx.wrapping_add(self.m.r32(esp.wrapping_add(0x24)));
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = edi; fl_b = ecx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5688F3; continue; }
                pc = 0x568988;
                continue;
            }
            0x568988 => {
                eax = self.m.r32(esp.wrapping_add(0x18));
                let addo = 4;
                { let v = (self.m.r32(esp.wrapping_add(0x28)).wrapping_add(4)); self.m.w32(esp.wrapping_add(0x28), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x28)); fl_b = addo;
                let addo = 0x1D;
                { let v = (self.m.r32(esp.wrapping_add(0x2C)).wrapping_add(0x1D)); self.m.w32(esp.wrapping_add(0x2C), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x2C)); fl_b = addo;
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(0x1B4));
                self.m.w32(esp.wrapping_add(0x18), (eax));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x568800; continue; }
                pc = 0x5689A9;
                continue;
            }
            0x5689A9 => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(0x1B4)); fl_b = edi;
                self.m.w32(esp.wrapping_add(0x18), (edi));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x568A2F; continue; }
                pc = 0x5689B7;
                continue;
            }
            0x5689B7 => {
                self.m.w32(esp.wrapping_add(0x30), (edi));
                pc = 0x5689C0;
                continue;
            }
            0x5689C0 => {
                eax = self.m.r32(esi.wrapping_add(0x4C));
                edx = self.m.r32(esi.wrapping_add(0x6C));
                ecx = self.m.r32(esi);
                ecx = self.m.r32(ecx.wrapping_add(0x138));
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                ebp = 1;
                fl_a = eax; fl_b = ebp;
                edi = edi.wrapping_add(edx.wrapping_mul(1)).wrapping_add(1);
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x568A11; continue; }
                pc = 0x5689DE;
                continue;
            }
            0x5689DE => {
                fl_a = edi; fl_b = self.m.r32(ecx.wrapping_add(0x20));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x568A11; continue; }
                pc = 0x5689E3;
                continue;
            }
            0x5689E3 => {
                fl_a = edi; fl_b = self.m.r32(ecx.wrapping_add(0x28));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x568A11; continue; }
                pc = 0x5689E8;
                continue;
            }
            0x5689E8 => {
                ebx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = ebx; fl_b = ebp;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x568A11; continue; }
                pc = 0x5689EF;
                continue;
            }
            0x5689EF => {
                edx = self.m.r32(ecx.wrapping_add(0x1C));
                fl_a = eax; fl_b = edx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x568A11; continue; }
                pc = 0x5689F6;
                continue;
            }
            0x5689F6 => {
                fl_a = edx; fl_b = ebp;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5689FC; continue; }
                pc = 0x5689FA;
                continue;
            }
            0x5689FA => {
                ebp = edx;
                pc = 0x5689FC;
                continue;
            }
            0x5689FC => {
                fl_a = eax; fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x568A02; continue; }
                pc = 0x568A00;
                continue;
            }
            0x568A00 => {
                eax = ebx;
                pc = 0x568A02;
                continue;
            }
            0x568A02 => {
                ebx = self.m.r32(esp.wrapping_add(0x14));
                edx = self.m.r32(ecx);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(4));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x568A11);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x568A11); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x568220, 0x568A11);
                pc = 0x568A11;
                continue;
            }
            0x568A11 => {
                eax = self.m.r32(esp.wrapping_add(0x18));
                edi = self.m.r32(esp.wrapping_add(0x30));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = 0x1D;
                edi = edi.wrapping_add(0x1D);
                fl_a = edi; fl_b = addo;
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(0x1B4));
                self.m.w32(esp.wrapping_add(0x18), (eax));
                self.m.w32(esp.wrapping_add(0x30), (edi));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5689C0; continue; }
                pc = 0x568A2F;
                continue;
            }
            0x568A2F => {
                fl_a = self.m.r32(esi.wrapping_add(0x1B0)); fl_b = 0;
                self.m.w32(esp.wrapping_add(0x20), (0));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x568AC7; continue; }
                pc = 0x568A44;
                continue;
            }
            0x568A44 => {
                self.m.w32(esp.wrapping_add(0x2C), (0));
                pc = 0x568A50;
                continue;
            }
            0x568A50 => {
                ecx = self.m.r32(esi.wrapping_add(0x1B4));
                edx = self.m.r32(esi.wrapping_add(0x6C));
                ecx = ecx.wrapping_mul(0x1D);
                eax = ecx.wrapping_add(edx.wrapping_mul(1)).wrapping_add(2);
                ecx = self.m.r32(esi.wrapping_add(0x68));
                edx = self.m.r32(esp.wrapping_add(0x2C));
                edi = edx.wrapping_add(ecx.wrapping_mul(1)).wrapping_sub(3);
                ecx = self.m.r32(esi);
                ecx = self.m.r32(ecx.wrapping_add(0x138));
                ebp = 1;
                fl_a = eax; fl_b = ebp;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x568AAF; continue; }
                pc = 0x568A7C;
                continue;
            }
            0x568A7C => {
                fl_a = edi; fl_b = self.m.r32(ecx.wrapping_add(0x1C));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x568AAF; continue; }
                pc = 0x568A81;
                continue;
            }
            0x568A81 => {
                fl_a = edi; fl_b = self.m.r32(ecx.wrapping_add(0x24));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x568AAF; continue; }
                pc = 0x568A86;
                continue;
            }
            0x568A86 => {
                ebx = self.m.r32(ecx.wrapping_add(0x28));
                fl_a = ebx; fl_b = ebp;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x568AAF; continue; }
                pc = 0x568A8D;
                continue;
            }
            0x568A8D => {
                edx = self.m.r32(ecx.wrapping_add(0x20));
                fl_a = eax; fl_b = edx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x568AAF; continue; }
                pc = 0x568A94;
                continue;
            }
            0x568A94 => {
                fl_a = edx; fl_b = ebp;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x568A9A; continue; }
                pc = 0x568A98;
                continue;
            }
            0x568A98 => {
                ebp = edx;
                pc = 0x568A9A;
                continue;
            }
            0x568A9A => {
                fl_a = eax; fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x568AA0; continue; }
                pc = 0x568A9E;
                continue;
            }
            0x568A9E => {
                eax = ebx;
                pc = 0x568AA0;
                continue;
            }
            0x568AA0 => {
                ebx = self.m.r32(esp.wrapping_add(0x14));
                edx = self.m.r32(ecx);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(8));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x568AAF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x568AAF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x568220, 0x568AAF);
                pc = 0x568AAF;
                continue;
            }
            0x568AAF => {
                eax = self.m.r32(esp.wrapping_add(0x20));
                let addo = 0x1D;
                { let v = (self.m.r32(esp.wrapping_add(0x2C)).wrapping_add(0x1D)); self.m.w32(esp.wrapping_add(0x2C), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x2C)); fl_b = addo;
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(0x1B0));
                self.m.w32(esp.wrapping_add(0x20), (eax));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x568A50; continue; }
                pc = 0x568AC7;
                continue;
            }
            0x568AC7 => {
                eax = self.m.r32(esi.wrapping_add(0x4C));
                ecx = self.m.r32(esi);
                ecx = self.m.r32(ecx.wrapping_add(0x138));
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                ebx = 1;
                fl_a = eax; fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x568B14; continue; }
                pc = 0x568ADE;
                continue;
            }
            0x568ADE => {
                fl_a = self.m.r32(ecx.wrapping_add(0x20)); fl_b = 0;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x568B14; continue; }
                pc = 0x568AE4;
                continue;
            }
            0x568AE4 => {
                fl_a = self.m.r32(ecx.wrapping_add(0x28)); fl_b = 0;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x568B14; continue; }
                pc = 0x568AEA;
                continue;
            }
            0x568AEA => {
                edi = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = edi; fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x568B14; continue; }
                pc = 0x568AF1;
                continue;
            }
            0x568AF1 => {
                edx = self.m.r32(ecx.wrapping_add(0x1C));
                fl_a = eax; fl_b = edx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x568B14; continue; }
                pc = 0x568AF8;
                continue;
            }
            0x568AF8 => {
                fl_a = edx; fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x568AFE; continue; }
                pc = 0x568AFC;
                continue;
            }
            0x568AFC => {
                ebx = edx;
                pc = 0x568AFE;
                continue;
            }
            0x568AFE => {
                fl_a = eax; fl_b = edi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x568B04; continue; }
                pc = 0x568B02;
                continue;
            }
            0x568B02 => {
                eax = edi;
                pc = 0x568B04;
                continue;
            }
            0x568B04 => {
                edi = self.m.r32(esp.wrapping_add(0x14));
                edx = self.m.r32(ecx);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(4));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x568B14);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x568B14); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x568220, 0x568B14);
                pc = 0x568B14;
                continue;
            }
            0x568B14 => {
                eax = self.m.r32(esi.wrapping_add(0x4C));
                ecx = self.m.r32(esi);
                ecx = self.m.r32(ecx.wrapping_add(0x138));
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                ebx = 1;
                fl_a = eax; fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x568B5F; continue; }
                pc = 0x568B2B;
                continue;
            }
            0x568B2B => {
                fl_a = self.m.r32(ecx.wrapping_add(0x20)); fl_b = ebx;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x568B5F; continue; }
                pc = 0x568B30;
                continue;
            }
            0x568B30 => {
                fl_a = self.m.r32(ecx.wrapping_add(0x28)); fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x568B5F; continue; }
                pc = 0x568B35;
                continue;
            }
            0x568B35 => {
                edi = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = edi; fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x568B5F; continue; }
                pc = 0x568B3C;
                continue;
            }
            0x568B3C => {
                edx = self.m.r32(ecx.wrapping_add(0x1C));
                fl_a = eax; fl_b = edx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x568B5F; continue; }
                pc = 0x568B43;
                continue;
            }
            0x568B43 => {
                fl_a = edx; fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x568B49; continue; }
                pc = 0x568B47;
                continue;
            }
            0x568B47 => {
                ebx = edx;
                pc = 0x568B49;
                continue;
            }
            0x568B49 => {
                fl_a = eax; fl_b = edi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x568B4F; continue; }
                pc = 0x568B4D;
                continue;
            }
            0x568B4D => {
                eax = edi;
                pc = 0x568B4F;
                continue;
            }
            0x568B4F => {
                edi = self.m.r32(esp.wrapping_add(0x14));
                edx = self.m.r32(ecx);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(4));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x568B5F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x568B5F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x568220, 0x568B5F);
                pc = 0x568B5F;
                continue;
            }
            0x568B5F => {
                eax = self.m.r32(esi.wrapping_add(0x4C));
                edx = self.m.r32(esi.wrapping_add(0x50));
                ecx = self.m.r32(esi);
                ecx = self.m.r32(ecx.wrapping_add(0x138));
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                ebp = 1;
                fl_a = edx; fl_b = 2;
                edx = edx.wrapping_sub(2);
                fl_a = eax; fl_b = ebp;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x568BAF; continue; }
                pc = 0x568B7C;
                continue;
            }
            0x568B7C => {
                fl_a = edx; fl_b = self.m.r32(ecx.wrapping_add(0x20));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x568BAF; continue; }
                pc = 0x568B81;
                continue;
            }
            0x568B81 => {
                fl_a = edx; fl_b = self.m.r32(ecx.wrapping_add(0x28));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x568BAF; continue; }
                pc = 0x568B86;
                continue;
            }
            0x568B86 => {
                ebx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = ebx; fl_b = ebp;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x568BAF; continue; }
                pc = 0x568B8D;
                continue;
            }
            0x568B8D => {
                edi = self.m.r32(ecx.wrapping_add(0x1C));
                fl_a = eax; fl_b = edi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x568BAF; continue; }
                pc = 0x568B94;
                continue;
            }
            0x568B94 => {
                fl_a = edi; fl_b = ebp;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x568B9A; continue; }
                pc = 0x568B98;
                continue;
            }
            0x568B98 => {
                ebp = edi;
                pc = 0x568B9A;
                continue;
            }
            0x568B9A => {
                fl_a = eax; fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x568BA0; continue; }
                pc = 0x568B9E;
                continue;
            }
            0x568B9E => {
                eax = ebx;
                pc = 0x568BA0;
                continue;
            }
            0x568BA0 => {
                ebx = self.m.r32(esp.wrapping_add(0x14));
                edi = self.m.r32(ecx);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(edi.wrapping_add(4));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x568BAF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x568BAF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x568220, 0x568BAF);
                pc = 0x568BAF;
                continue;
            }
            0x568BAF => {
                eax = self.m.r32(esi.wrapping_add(0x4C));
                edx = self.m.r32(esi.wrapping_add(0x50));
                ecx = self.m.r32(esi);
                ecx = self.m.r32(ecx.wrapping_add(0x138));
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                ebp = 1;
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                fl_a = eax; fl_b = ebp;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x568BFF; continue; }
                pc = 0x568BCC;
                continue;
            }
            0x568BCC => {
                fl_a = edx; fl_b = self.m.r32(ecx.wrapping_add(0x20));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x568BFF; continue; }
                pc = 0x568BD1;
                continue;
            }
            0x568BD1 => {
                fl_a = edx; fl_b = self.m.r32(ecx.wrapping_add(0x28));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x568BFF; continue; }
                pc = 0x568BD6;
                continue;
            }
            0x568BD6 => {
                ebx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = ebx; fl_b = ebp;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x568BFF; continue; }
                pc = 0x568BDD;
                continue;
            }
            0x568BDD => {
                edi = self.m.r32(ecx.wrapping_add(0x1C));
                fl_a = eax; fl_b = edi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x568BFF; continue; }
                pc = 0x568BE4;
                continue;
            }
            0x568BE4 => {
                fl_a = edi; fl_b = ebp;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x568BEA; continue; }
                pc = 0x568BE8;
                continue;
            }
            0x568BE8 => {
                ebp = edi;
                pc = 0x568BEA;
                continue;
            }
            0x568BEA => {
                fl_a = eax; fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x568BF0; continue; }
                pc = 0x568BEE;
                continue;
            }
            0x568BEE => {
                eax = ebx;
                pc = 0x568BF0;
                continue;
            }
            0x568BF0 => {
                ebx = self.m.r32(esp.wrapping_add(0x14));
                edi = self.m.r32(ecx);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(edi.wrapping_add(4));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x568BFF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x568BFF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x568220, 0x568BFF);
                pc = 0x568BFF;
                continue;
            }
            0x568BFF => {
                eax = self.m.r32(esi.wrapping_add(0x50));
                ecx = self.m.r32(esi);
                ecx = self.m.r32(ecx.wrapping_add(0x138));
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                ebx = 1;
                fl_a = eax; fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x568C4C; continue; }
                pc = 0x568C16;
                continue;
            }
            0x568C16 => {
                fl_a = self.m.r32(ecx.wrapping_add(0x1C)); fl_b = 0;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x568C4C; continue; }
                pc = 0x568C1C;
                continue;
            }
            0x568C1C => {
                fl_a = self.m.r32(ecx.wrapping_add(0x24)); fl_b = 0;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x568C4C; continue; }
                pc = 0x568C22;
                continue;
            }
            0x568C22 => {
                edi = self.m.r32(ecx.wrapping_add(0x28));
                fl_a = edi; fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x568C4C; continue; }
                pc = 0x568C29;
                continue;
            }
            0x568C29 => {
                edx = self.m.r32(ecx.wrapping_add(0x20));
                fl_a = eax; fl_b = edx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x568C4C; continue; }
                pc = 0x568C30;
                continue;
            }
            0x568C30 => {
                fl_a = edx; fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x568C36; continue; }
                pc = 0x568C34;
                continue;
            }
            0x568C34 => {
                ebx = edx;
                pc = 0x568C36;
                continue;
            }
            0x568C36 => {
                fl_a = eax; fl_b = edi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x568C3C; continue; }
                pc = 0x568C3A;
                continue;
            }
            0x568C3A => {
                eax = edi;
                pc = 0x568C3C;
                continue;
            }
            0x568C3C => {
                edi = self.m.r32(esp.wrapping_add(0x14));
                edx = self.m.r32(ecx);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(8));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x568C4C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x568C4C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x568220, 0x568C4C);
                pc = 0x568C4C;
                continue;
            }
            0x568C4C => {
                eax = self.m.r32(esi.wrapping_add(0x50));
                ecx = self.m.r32(esi);
                ecx = self.m.r32(ecx.wrapping_add(0x138));
                ebx = 1;
                fl_a = eax; fl_b = ebx;
                eax = eax.wrapping_sub(ebx);
                fl_a = eax; fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x568C96; continue; }
                pc = 0x568C62;
                continue;
            }
            0x568C62 => {
                fl_a = self.m.r32(ecx.wrapping_add(0x1C)); fl_b = ebx;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x568C96; continue; }
                pc = 0x568C67;
                continue;
            }
            0x568C67 => {
                fl_a = self.m.r32(ecx.wrapping_add(0x24)); fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x568C96; continue; }
                pc = 0x568C6C;
                continue;
            }
            0x568C6C => {
                edi = self.m.r32(ecx.wrapping_add(0x28));
                fl_a = edi; fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x568C96; continue; }
                pc = 0x568C73;
                continue;
            }
            0x568C73 => {
                edx = self.m.r32(ecx.wrapping_add(0x20));
                fl_a = eax; fl_b = edx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x568C96; continue; }
                pc = 0x568C7A;
                continue;
            }
            0x568C7A => {
                fl_a = edx; fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x568C80; continue; }
                pc = 0x568C7E;
                continue;
            }
            0x568C7E => {
                ebx = edx;
                pc = 0x568C80;
                continue;
            }
            0x568C80 => {
                fl_a = eax; fl_b = edi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x568C86; continue; }
                pc = 0x568C84;
                continue;
            }
            0x568C84 => {
                eax = edi;
                pc = 0x568C86;
                continue;
            }
            0x568C86 => {
                edi = self.m.r32(esp.wrapping_add(0x14));
                edx = self.m.r32(ecx);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(8));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x568C96);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x568C96); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x568220, 0x568C96);
                pc = 0x568C96;
                continue;
            }
            0x568C96 => {
                eax = self.m.r32(esi.wrapping_add(0x50));
                edx = self.m.r32(esi.wrapping_add(0x4C));
                ecx = self.m.r32(esi);
                ecx = self.m.r32(ecx.wrapping_add(0x138));
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                ebp = 1;
                fl_a = edx; fl_b = 2;
                edx = edx.wrapping_sub(2);
                fl_a = eax; fl_b = ebp;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x568CE6; continue; }
                pc = 0x568CB3;
                continue;
            }
            0x568CB3 => {
                fl_a = edx; fl_b = self.m.r32(ecx.wrapping_add(0x1C));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x568CE6; continue; }
                pc = 0x568CB8;
                continue;
            }
            0x568CB8 => {
                fl_a = edx; fl_b = self.m.r32(ecx.wrapping_add(0x24));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x568CE6; continue; }
                pc = 0x568CBD;
                continue;
            }
            0x568CBD => {
                ebx = self.m.r32(ecx.wrapping_add(0x28));
                fl_a = ebx; fl_b = ebp;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x568CE6; continue; }
                pc = 0x568CC4;
                continue;
            }
            0x568CC4 => {
                edi = self.m.r32(ecx.wrapping_add(0x20));
                fl_a = eax; fl_b = edi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x568CE6; continue; }
                pc = 0x568CCB;
                continue;
            }
            0x568CCB => {
                fl_a = edi; fl_b = ebp;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x568CD1; continue; }
                pc = 0x568CCF;
                continue;
            }
            0x568CCF => {
                ebp = edi;
                pc = 0x568CD1;
                continue;
            }
            0x568CD1 => {
                fl_a = eax; fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x568CD7; continue; }
                pc = 0x568CD5;
                continue;
            }
            0x568CD5 => {
                eax = ebx;
                pc = 0x568CD7;
                continue;
            }
            0x568CD7 => {
                ebx = self.m.r32(esp.wrapping_add(0x14));
                edi = self.m.r32(ecx);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(edi.wrapping_add(8));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x568CE6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x568CE6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x568220, 0x568CE6);
                pc = 0x568CE6;
                continue;
            }
            0x568CE6 => {
                eax = self.m.r32(esi.wrapping_add(0x50));
                edx = self.m.r32(esi.wrapping_add(0x4C));
                ecx = self.m.r32(esi);
                ecx = self.m.r32(ecx.wrapping_add(0x138));
                ebp = 1;
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                fl_a = edx; fl_b = ebp;
                edx = edx.wrapping_sub(ebp);
                fl_a = eax; fl_b = ebp;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x568D35; continue; }
                pc = 0x568D02;
                continue;
            }
            0x568D02 => {
                fl_a = edx; fl_b = self.m.r32(ecx.wrapping_add(0x1C));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x568D35; continue; }
                pc = 0x568D07;
                continue;
            }
            0x568D07 => {
                fl_a = edx; fl_b = self.m.r32(ecx.wrapping_add(0x24));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x568D35; continue; }
                pc = 0x568D0C;
                continue;
            }
            0x568D0C => {
                ebx = self.m.r32(ecx.wrapping_add(0x28));
                fl_a = ebx; fl_b = ebp;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x568D35; continue; }
                pc = 0x568D13;
                continue;
            }
            0x568D13 => {
                edi = self.m.r32(ecx.wrapping_add(0x20));
                fl_a = eax; fl_b = edi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x568D35; continue; }
                pc = 0x568D1A;
                continue;
            }
            0x568D1A => {
                fl_a = edi; fl_b = ebp;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x568D20; continue; }
                pc = 0x568D1E;
                continue;
            }
            0x568D1E => {
                ebp = edi;
                pc = 0x568D20;
                continue;
            }
            0x568D20 => {
                fl_a = eax; fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x568D26; continue; }
                pc = 0x568D24;
                continue;
            }
            0x568D24 => {
                eax = ebx;
                pc = 0x568D26;
                continue;
            }
            0x568D26 => {
                ebx = self.m.r32(esp.wrapping_add(0x14));
                edi = self.m.r32(ecx);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(edi.wrapping_add(8));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x568D35);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x568D35); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x568220, 0x568D35);
                pc = 0x568D35;
                continue;
            }
            0x568D35 => {
                eax = self.m.r32(esi);
                ecx = self.m.r32(eax.wrapping_add(0x138));
                edi = self.m.r32(esp.wrapping_add(0x14));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x14));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x568D4D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x568D4D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x568220, 0x568D4D);
                ecx = self.m.r32(esi);
                ecx = self.m.r32(ecx.wrapping_add(0x138));
                eax = self.m.r32(esi.wrapping_add(0x4C));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x14));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = eax; fl_b = 3;
                eax = eax.wrapping_sub(3);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x568D66);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x568D66); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x568220, 0x568D66);
                eax = self.m.r32(esi);
                ecx = self.m.r32(eax.wrapping_add(0x138));
                eax = self.m.r32(esi.wrapping_add(0x50));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x14));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = eax; fl_b = 3;
                eax = eax.wrapping_sub(3);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x568D7F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x568D7F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x568220, 0x568D7F);
                eax = self.m.r32(esi);
                ecx = self.m.r32(eax.wrapping_add(0x138));
                eax = self.m.r32(esi.wrapping_add(0x50));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x14));
                fl_a = eax; fl_b = 3;
                eax = eax.wrapping_sub(3);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x4C));
                fl_a = eax; fl_b = 3;
                eax = eax.wrapping_sub(3);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x568D9D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x568D9D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x568220, 0x568D9D);
                fl_a = (((self.m.r8(esi.wrapping_add(0x1C4)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x568ECD; continue; }
                pc = 0x568DAA;
                continue;
            }
            0x568DAA => {
                fl_a = self.m.r32(esi.wrapping_add(0x1B0)); fl_b = 0;
                self.m.w32(esp.wrapping_add(0x20), (0));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x568E2D; continue; }
                pc = 0x568DBB;
                continue;
            }
            0x568DBB => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x30), (ebx));
                pc = 0x568DC1;
                continue;
            }
            0x568DC1 => {
                eax = self.m.r32(esi.wrapping_add(0x50));
                ecx = self.m.r32(esi.wrapping_add(0x68));
                edx = eax.wrapping_sub(1);
                ebx = ebx.wrapping_add(ecx.wrapping_mul(1)).wrapping_sub(3);
                ecx = self.m.r32(esi);
                ecx = self.m.r32(ecx.wrapping_add(0x138));
                let addo = 0xFFFFFFEB;
                eax = eax.wrapping_add(0xFFFFFFEB);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = edx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x568E0F; continue; }
                pc = 0x568DDD;
                continue;
            }
            0x568DDD => {
                fl_a = ebx; fl_b = self.m.r32(ecx.wrapping_add(0x1C));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x568E0F; continue; }
                pc = 0x568DE2;
                continue;
            }
            0x568DE2 => {
                fl_a = ebx; fl_b = self.m.r32(ecx.wrapping_add(0x24));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x568E0F; continue; }
                pc = 0x568DE7;
                continue;
            }
            0x568DE7 => {
                ebp = self.m.r32(ecx.wrapping_add(0x28));
                fl_a = eax; fl_b = ebp;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x568E0F; continue; }
                pc = 0x568DEE;
                continue;
            }
            0x568DEE => {
                edi = self.m.r32(ecx.wrapping_add(0x20));
                fl_a = edx; fl_b = edi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x568E0F; continue; }
                pc = 0x568DF5;
                continue;
            }
            0x568DF5 => {
                fl_a = eax; fl_b = edi;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x568DFB; continue; }
                pc = 0x568DF9;
                continue;
            }
            0x568DF9 => {
                eax = edi;
                pc = 0x568DFB;
                continue;
            }
            0x568DFB => {
                fl_a = edx; fl_b = ebp;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x568E01; continue; }
                pc = 0x568DFF;
                continue;
            }
            0x568DFF => {
                edx = ebp;
                pc = 0x568E01;
                continue;
            }
            0x568E01 => {
                { let v = self.m.r32(esp.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(ecx);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(edi.wrapping_add(8));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x568E0F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x568E0F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x568220, 0x568E0F);
                pc = 0x568E0F;
                continue;
            }
            0x568E0F => {
                eax = self.m.r32(esp.wrapping_add(0x20));
                ebx = self.m.r32(esp.wrapping_add(0x30));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = 0x1D;
                ebx = ebx.wrapping_add(0x1D);
                fl_a = ebx; fl_b = addo;
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(0x1B0));
                self.m.w32(esp.wrapping_add(0x20), (eax));
                self.m.w32(esp.wrapping_add(0x30), (ebx));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x568DC1; continue; }
                pc = 0x568E2D;
                continue;
            }
            0x568E2D => {
                eax = self.m.r32(esi.wrapping_add(0x4C));
                edx = self.m.r32(esi.wrapping_add(0x50));
                ecx = self.m.r32(esi);
                ecx = self.m.r32(ecx.wrapping_add(0x138));
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                ebp = 1;
                fl_a = edx; fl_b = 0x17;
                edx = edx.wrapping_sub(0x17);
                fl_a = eax; fl_b = ebp;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x568E7D; continue; }
                pc = 0x568E4A;
                continue;
            }
            0x568E4A => {
                fl_a = edx; fl_b = self.m.r32(ecx.wrapping_add(0x20));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x568E7D; continue; }
                pc = 0x568E4F;
                continue;
            }
            0x568E4F => {
                fl_a = edx; fl_b = self.m.r32(ecx.wrapping_add(0x28));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x568E7D; continue; }
                pc = 0x568E54;
                continue;
            }
            0x568E54 => {
                ebx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = ebx; fl_b = ebp;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x568E7D; continue; }
                pc = 0x568E5B;
                continue;
            }
            0x568E5B => {
                edi = self.m.r32(ecx.wrapping_add(0x1C));
                fl_a = eax; fl_b = edi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x568E7D; continue; }
                pc = 0x568E62;
                continue;
            }
            0x568E62 => {
                fl_a = edi; fl_b = ebp;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x568E68; continue; }
                pc = 0x568E66;
                continue;
            }
            0x568E66 => {
                ebp = edi;
                pc = 0x568E68;
                continue;
            }
            0x568E68 => {
                fl_a = eax; fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x568E6E; continue; }
                pc = 0x568E6C;
                continue;
            }
            0x568E6C => {
                eax = ebx;
                pc = 0x568E6E;
                continue;
            }
            0x568E6E => {
                ebx = self.m.r32(esp.wrapping_add(0x14));
                edi = self.m.r32(ecx);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(edi.wrapping_add(4));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x568E7D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x568E7D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x568220, 0x568E7D);
                pc = 0x568E7D;
                continue;
            }
            0x568E7D => {
                eax = self.m.r32(esi.wrapping_add(0x4C));
                edx = self.m.r32(esi.wrapping_add(0x50));
                ecx = self.m.r32(esi);
                ecx = self.m.r32(ecx.wrapping_add(0x138));
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                ebp = 1;
                fl_a = edx; fl_b = 0x16;
                edx = edx.wrapping_sub(0x16);
                fl_a = eax; fl_b = ebp;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x568ECD; continue; }
                pc = 0x568E9A;
                continue;
            }
            0x568E9A => {
                fl_a = edx; fl_b = self.m.r32(ecx.wrapping_add(0x20));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x568ECD; continue; }
                pc = 0x568E9F;
                continue;
            }
            0x568E9F => {
                fl_a = edx; fl_b = self.m.r32(ecx.wrapping_add(0x28));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x568ECD; continue; }
                pc = 0x568EA4;
                continue;
            }
            0x568EA4 => {
                ebx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = ebx; fl_b = ebp;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x568ECD; continue; }
                pc = 0x568EAB;
                continue;
            }
            0x568EAB => {
                edi = self.m.r32(ecx.wrapping_add(0x1C));
                fl_a = eax; fl_b = edi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x568ECD; continue; }
                pc = 0x568EB2;
                continue;
            }
            0x568EB2 => {
                fl_a = edi; fl_b = ebp;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x568EB8; continue; }
                pc = 0x568EB6;
                continue;
            }
            0x568EB6 => {
                ebp = edi;
                pc = 0x568EB8;
                continue;
            }
            0x568EB8 => {
                fl_a = eax; fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x568EBE; continue; }
                pc = 0x568EBC;
                continue;
            }
            0x568EBC => {
                eax = ebx;
                pc = 0x568EBE;
                continue;
            }
            0x568EBE => {
                ebx = self.m.r32(esp.wrapping_add(0x14));
                edi = self.m.r32(ecx);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(edi.wrapping_add(4));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x568ECD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x568ECD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x568220, 0x568ECD);
                pc = 0x568ECD;
                continue;
            }
            0x568ECD => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                fl_a = (((self.m.r8(esi.wrapping_add(0x1C4)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                self.m.w32(esi.wrapping_add(0x58), (eax));
                self.m.w32(esi.wrapping_add(0x54), (eax));
                if fl_a == fl_b { pc = 0x568F0A; continue; }
                pc = 0x568EDF;
                continue;
            }
            0x568EDF => {
                fl_a = (((self.m.r8(esp.wrapping_add(0x13)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x568F0A; continue; }
                pc = 0x568EE6;
                continue;
            }
            0x568EE6 => {
                eax = self.m.r32(esi.wrapping_add(0x50));
                ecx = self.m.r32(esp.wrapping_add(0x44));
                fl_a = eax; fl_b = 0x17;
                eax = eax.wrapping_sub(0x17);
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                edx = eax.wrapping_add(ecx.wrapping_mul(1));
                ecx = self.m.r32(esi.wrapping_add(0x5C));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x60), (edx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x568F02);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5692d0(&mut r) { self.gen_bt.push(0x568F02); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x568220, 0x568F02);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x3C;
                esp = esp.wrapping_add(0x3C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x568F0A => {
                eax = (((self.m.r16(esi.wrapping_add(0x5E)) as u32) as u16 as i16 as i32) as u32);
                ecx = self.m.r32(esi.wrapping_add(0x68));
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                let addo = 2;
                eax = eax.wrapping_add(2);
                fl_a = eax; fl_b = addo;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ecx = 0x1D;
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ecx as i32 as i64; if d == 0 { return Err(Gap::Insn(0x568F1C)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                edi = self.m.r32(esi.wrapping_add(0x60));
                ecx = edi;
                fl_c = (((ecx as i32) >> (16 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (0x10 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                eax = ecx;
                ebp = 0x1D;
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edx; fl_b = 0x14;
                edx = edx.wrapping_sub(0x14);
                fl_c = ((edx as u64) >> (32 - 16)) as u32 & 1;
                edx = edx.wrapping_shl(0x10 & 31);
                fl_a = edx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x30), (edx));
                edx = self.m.r32(esi.wrapping_add(0x6C));
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = eax; fl_b = 3;
                eax = eax.wrapping_sub(3);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ebp as i32 as i64; if d == 0 { return Err(Gap::Insn(0x568F42)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                eax = self.m.r32(esi.wrapping_add(0x1B4));
                ebp = edx;
                edx = eax;
                edx = edx.wrapping_mul(0x1D);
                fl_a = ebp; fl_b = 0x16;
                ebp = ebp.wrapping_sub(0x16);
                fl_c = ((ebp as u64) >> (32 - 16)) as u32 & 1;
                ebp = ebp.wrapping_shl(0x10 & 31);
                fl_a = ebp; fl_b = 0;
                fl_a = ecx; fl_b = edx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x568F6B; continue; }
                pc = 0x568F5B;
                continue;
            }
            0x568F5B => {
                eax = eax.wrapping_mul(0x1D0000);
                fl_a = edi; fl_b = eax;
                edi = edi.wrapping_sub(eax);
                let addo = 0x50000;
                edi = edi.wrapping_add(0x50000);
                fl_a = edi; fl_b = addo;
                ebp = edi;
                pc = 0x568F6B;
                continue;
            }
            0x568F6B => {
                fl_a = self.m.r32(esp.wrapping_add(0x34)); fl_b = 0;
                edi = self.m.r32(esp.wrapping_add(0x38));
                if fl_a == fl_b { pc = 0x568F9C; continue; }
                pc = 0x568F76;
                continue;
            }
            0x568F76 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(0x1B4)); fl_b = eax;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x568F9C; continue; }
                pc = 0x568F80;
                continue;
            }
            0x568F80 => {
                ecx = esi.wrapping_add(0x17C);
                pc = 0x568F86;
                continue;
            }
            0x568F86 => {
                edx = self.m.r32(ecx);
                fl_a = edx; fl_b = edi;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x568F9C; continue; }
                pc = 0x568F8C;
                continue;
            }
            0x568F8C => {
                if fl_a == fl_b { pc = 0x568FC7; continue; }
                pc = 0x568F8E;
                continue;
            }
            0x568F8E => {
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(0x1B4));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x568F86; continue; }
                pc = 0x568F9C;
                continue;
            }
            0x568F9C => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(0x1B4)); fl_b = eax;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x569046; continue; }
                pc = 0x568FAA;
                continue;
            }
            0x568FAA => {
                ecx = esi.wrapping_add(0x17C);
                pc = 0x568FB0;
                continue;
            }
            0x568FB0 => {
                fl_a = self.m.r32(ecx); fl_b = edi;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x568FFC; continue; }
                pc = 0x568FB4;
                continue;
            }
            0x568FB4 => {
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(0x1B4));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x568FB0; continue; }
                pc = 0x568FC2;
                continue;
            }
            0x568FC2 => {
                pc = 0x569046;
                continue;
            }
            0x568FC7 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(0x1B0)); fl_b = ecx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x568F9C; continue; }
                pc = 0x568FD1;
                continue;
            }
            0x568FD1 => {
                edi = self.m.r32(esp.wrapping_add(0x34));
                edx = eax.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x1E);
                edx = esi.wrapping_add(edx.wrapping_mul(4));
                pc = 0x568FE0;
                continue;
            }
            0x568FE0 => {
                fl_a = self.m.r32(edx); fl_b = edi;
                if fl_a == fl_b { pc = 0x568FF8; continue; }
                pc = 0x568FE4;
                continue;
            }
            0x568FE4 => {
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 4;
                edx = edx.wrapping_add(4);
                fl_a = edx; fl_b = addo;
                fl_a = ecx; fl_b = self.m.r32(esi.wrapping_add(0x1B0));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x568FE0; continue; }
                pc = 0x568FF2;
                continue;
            }
            0x568FF2 => {
                edi = self.m.r32(esp.wrapping_add(0x38));
                pc = 0x568F9C;
                continue;
            }
            0x568FF8 => {
                ebx = ecx;
                pc = 0x569046;
                continue;
            }
            0x568FFC => {
                fl_a = self.m.r32(esi.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x17C)); fl_b = edi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x56900A; continue; }
                pc = 0x569005;
                continue;
            }
            0x569005 => {
                ebp = 0xFFEA0000;
                pc = 0x56900A;
                continue;
            }
            0x56900A => {
                ecx = self.m.r32(esi.wrapping_add(0x1B0));
                ebx = self.m.r32(esp.wrapping_add(0x48));
                fl_a = ecx; fl_b = 1;
                ecx = ecx.wrapping_sub(1);
                fl_a = ebx; fl_b = ecx;
                if fl_a == fl_b { pc = 0x569046; continue; }
                pc = 0x56901B;
                continue;
            }
            0x56901B => {
                ecx = eax.wrapping_add(6);
                edx = ebx.wrapping_add(ecx.wrapping_mul(4));
                let addo = ecx;
                edx = edx.wrapping_add(ecx);
                fl_a = edx; fl_b = addo;
                ecx = esi.wrapping_add(edx.wrapping_mul(4));
                pc = 0x569026;
                continue;
            }
            0x569026 => {
                fl_a = self.m.r32(ecx); fl_b = 0;
                if fl_a == fl_b { pc = 0x569046; continue; }
                pc = 0x56902B;
                continue;
            }
            0x56902B => {
                edx = self.m.r32(esi.wrapping_add(0x1B0));
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                fl_a = ebx; fl_b = edx;
                self.m.w32(esp.wrapping_add(0x30), (0xFFEC0000));
                if fl_a != fl_b { pc = 0x569026; continue; }
                pc = 0x569046;
                continue;
            }
            0x569046 => {
                edx = self.m.r32(esi.wrapping_add(0x1B0));
                edi = edx.wrapping_sub(1);
                fl_a = ebx; fl_b = edi;
                ecx = ebx;
                if fl_a <= fl_b { pc = 0x569060; continue; }
                pc = 0x569055;
                continue;
            }
            0x569055 => {
                fl_a = ebx & ebx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x56905D; continue; }
                pc = 0x569059;
                continue;
            }
            0x569059 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x569060;
                continue;
            }
            0x56905D => {
                ecx = edx.wrapping_sub(1);
                pc = 0x569060;
                continue;
            }
            0x569060 => {
                edx = self.m.r32(esi.wrapping_add(0x1B4));
                edi = edx.wrapping_sub(1);
                fl_a = eax; fl_b = edi;
                if fl_a <= fl_b { pc = 0x569078; continue; }
                pc = 0x56906D;
                continue;
            }
            0x56906D => {
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x569075; continue; }
                pc = 0x569071;
                continue;
            }
            0x569071 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x569078;
                continue;
            }
            0x569075 => {
                eax = edx.wrapping_sub(1);
                pc = 0x569078;
                continue;
            }
            0x569078 => {
                edx = self.m.r32(esi.wrapping_add(0x6C));
                eax = eax.wrapping_mul(0x1D);
                ecx = ecx.wrapping_mul(0x1D);
                edx = eax.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x19);
                eax = self.m.r32(esi.wrapping_add(0x68));
                ecx = ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x12);
                fl_c = ((ecx as u64) >> (32 - 16)) as u32 & 1;
                ecx = ecx.wrapping_shl(0x10 & 31);
                fl_a = ecx; fl_b = 0;
                let addo = self.m.r32(esp.wrapping_add(0x30));
                ecx = ecx.wrapping_add(self.m.r32(esp.wrapping_add(0x30)));
                fl_a = ecx; fl_b = addo;
                fl_c = ((edx as u64) >> (32 - 16)) as u32 & 1;
                edx = edx.wrapping_shl(0x10 & 31);
                fl_a = edx; fl_b = 0;
                let addo = ebp;
                edx = edx.wrapping_add(ebp);
                fl_a = edx; fl_b = addo;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56909E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5692d0(&mut r) { self.gen_bt.push(0x56909E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x568220, 0x56909E);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x3C;
                esp = esp.wrapping_add(0x3C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5690b0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5690b0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5690B0, 0);
        let mut pc = 0x5690B0u32;
        loop {
            match pc {
            0x5690B0 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(8));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x10));
                self.m.w32(eax, (0));
                fl_a = self.m.r32(esi.wrapping_add(0x1B0)); fl_b = 0;
                self.m.w32(ebx, (0));
                self.m.w32(edi, (0));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x56912B; continue; }
                pc = 0x5690D5;
                continue;
            }
            0x5690D5 => {
                fl_a = self.m.r32(esi.wrapping_add(0x1B4)); fl_b = 0;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x56912B; continue; }
                pc = 0x5690DE;
                continue;
            }
            0x5690DE => {
                eax = (((self.m.r16(esi.wrapping_add(0x5E)) as u32) as u16 as i16 as i32) as u32);
                ecx = esp.wrapping_add(0x10);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = (((self.m.r16(esi.wrapping_add(0x62)) as u32) as u16 as i16 as i32) as u32);
                edx = esp.wrapping_add(8);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5690F6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_569190(&mut r) { self.gen_bt.push(0x5690F6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5690B0, 0x5690F6);
                fl_a = (((self.m.r8(esi.wrapping_add(0x1C4)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                ecx = self.m.r32(esp.wrapping_add(0x10));
                if fl_a == fl_b { pc = 0x569108; continue; }
                pc = 0x569103;
                continue;
            }
            0x569103 => {
                fl_a = ecx; fl_b = 0x10;
                if fl_a == fl_b { pc = 0x56912B; continue; }
                pc = 0x569108;
                continue;
            }
            0x569108 => {
                edx = self.m.r32(esp.wrapping_add(4));
                eax = ecx.wrapping_add(6);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = edx.wrapping_add(eax.wrapping_mul(4));
                let addo = eax;
                ebp = ebp.wrapping_add(eax);
                fl_a = ebp; fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(ebp.wrapping_mul(4)));
                ebp = self.m.r32(esp.wrapping_add(0x10));
                self.m.w32(ebp, (eax));
                ecx = self.m.r32(esi.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0x17C));
                self.m.w32(ebx, (ecx));
                self.m.w32(edi, (edx));
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x56912B;
                continue;
            }
            0x56912B => {
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

    /// WA 0x569130 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_569130(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x569130, 0);
        let mut pc = 0x569130u32;
        loop {
            match pc {
            0x569130 => {
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                fl_a = self.m.r32(esi.wrapping_add(0x1B0)); fl_b = 0;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x56917B; continue; }
                pc = 0x56913C;
                continue;
            }
            0x56913C => {
                fl_a = self.m.r32(esi.wrapping_add(0x1B4)); fl_b = 0;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x56917B; continue; }
                pc = 0x569145;
                continue;
            }
            0x569145 => {
                eax = esp;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = (((self.m.r16(esi.wrapping_add(0x5E)) as u32) as u16 as i16 as i32) as u32);
                ecx = esp.wrapping_add(8);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = (((self.m.r16(esi.wrapping_add(0x62)) as u32) as u16 as i16 as i32) as u32);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56915C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_569190(&mut r) { self.gen_bt.push(0x56915C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x569130, 0x56915C);
                fl_a = (((self.m.r8(esi.wrapping_add(0x1C4)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x56917B; continue; }
                pc = 0x569165;
                continue;
            }
            0x569165 => {
                fl_a = self.m.r32(esp); fl_b = 0x10;
                if fl_a != fl_b { pc = 0x56917B; continue; }
                pc = 0x56916B;
                continue;
            }
            0x56916B => {
                eax = self.m.r32(esp.wrapping_add(4));
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(0x38));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x569180; continue; }
                pc = 0x569174;
                continue;
            }
            0x569174 => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x56917B => {
                eax = 0xFFFFFFFE;
                pc = 0x569180;
                continue;
            }
            0x569180 => {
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

    /// WA 0x569190 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_569190(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x569190, 0);
        let mut pc = 0x569190u32;
        loop {
            match pc {
            0x569190 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0xC));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x14));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x10));
                fl_a = (((self.m.r8(esi.wrapping_add(0x1C4)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                if fl_a == fl_b { pc = 0x5691F4; continue; }
                pc = 0x5691AB;
                continue;
            }
            0x5691AB => {
                ecx = self.m.r32(esi.wrapping_add(0x50));
                fl_a = ecx; fl_b = 0x17;
                ecx = ecx.wrapping_sub(0x17);
                fl_a = edi; fl_b = ecx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5691F4; continue; }
                pc = 0x5691B5;
                continue;
            }
            0x5691B5 => {
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(0x68));
                eax = eax.wrapping_sub(self.m.r32(esi.wrapping_add(0x68)));
                let addo = 0x20;
                eax = eax.wrapping_add(0x20);
                fl_a = eax; fl_b = addo;
                ecx = eax;
                eax = 0x8D3DCB09;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                let addo = ecx;
                edx = edx.wrapping_add(ecx);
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
                fl_a = eax; fl_b = 5;
                if fl_a <= fl_b { pc = 0x5691E4; continue; }
                pc = 0x5691D5;
                continue;
            }
            0x5691D5 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) < 0) as u32) & 0xFF);
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                edx = edx & 5;
                fl_a = edx; fl_b = 0;
                eax = edx;
                pc = 0x5691E4;
                continue;
            }
            0x5691E4 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ebp, (0x10));
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ebx, (eax));
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5691F4 => {
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(0x68));
                eax = eax.wrapping_sub(self.m.r32(esi.wrapping_add(0x68)));
                fl_a = edi; fl_b = self.m.r32(esi.wrapping_add(0x6C));
                edi = edi.wrapping_sub(self.m.r32(esi.wrapping_add(0x6C)));
                let addo = 2;
                eax = eax.wrapping_add(2);
                fl_a = eax; fl_b = addo;
                ecx = eax;
                eax = 0x8D3DCB09;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                let addo = ecx;
                edx = edx.wrapping_add(ecx);
                fl_a = edx; fl_b = addo;
                fl_c = (((edx as i32) >> (4 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (4 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                ecx = edx;
                fl_a = edi; fl_b = 3;
                edi = edi.wrapping_sub(3);
                fl_c = (ecx >> (31 - 1)) & 1;
                ecx = (ecx >> (0x1F & 31));
                fl_a = ecx; fl_b = 0;
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                eax = 0x8D3DCB09;
                { let p = (eax as i32 as i64) * (edi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                let addo = edi;
                edx = edx.wrapping_add(edi);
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
                edx = self.m.r32(esi.wrapping_add(0x1B0));
                edi = edx.wrapping_sub(1);
                fl_a = ecx; fl_b = edi;
                if fl_a <= fl_b { pc = 0x569240; continue; }
                pc = 0x569235;
                continue;
            }
            0x569235 => {
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x56923D; continue; }
                pc = 0x569239;
                continue;
            }
            0x569239 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x569240;
                continue;
            }
            0x56923D => {
                ecx = edx.wrapping_sub(1);
                pc = 0x569240;
                continue;
            }
            0x569240 => {
                esi = self.m.r32(esi.wrapping_add(0x1B4));
                self.m.w32(ebx, (ecx));
                ecx = esi.wrapping_sub(1);
                fl_a = eax; fl_b = ecx;
                if fl_a <= fl_b { pc = 0x569262; continue; }
                pc = 0x56924F;
                continue;
            }
            0x56924F => {
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x56925F; continue; }
                pc = 0x569253;
                continue;
            }
            0x569253 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ebp, (eax));
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x56925F => {
                eax = esi.wrapping_sub(1);
                pc = 0x569262;
                continue;
            }
            0x569262 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ebp, (eax));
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

    /// WA 0x569270 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_569270(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x569270, 0);
        let mut pc = 0x569270u32;
        loop {
            match pc {
            0x569270 => {
                edx = self.m.r32(esi.wrapping_add(0x1B0));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = edx.wrapping_sub(1);
                fl_a = eax; fl_b = edi;
                if fl_a <= fl_b { pc = 0x569289; continue; }
                pc = 0x56927E;
                continue;
            }
            0x56927E => {
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x569286; continue; }
                pc = 0x569282;
                continue;
            }
            0x569282 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x569289;
                continue;
            }
            0x569286 => {
                eax = edx.wrapping_sub(1);
                pc = 0x569289;
                continue;
            }
            0x569289 => {
                edx = self.m.r32(esi.wrapping_add(0x1B4));
                edi = edx.wrapping_sub(1);
                fl_a = ecx; fl_b = edi;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a <= fl_b { pc = 0x5692A2; continue; }
                pc = 0x569297;
                continue;
            }
            0x569297 => {
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x56929F; continue; }
                pc = 0x56929B;
                continue;
            }
            0x56929B => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5692A2;
                continue;
            }
            0x56929F => {
                ecx = edx.wrapping_sub(1);
                pc = 0x5692A2;
                continue;
            }
            0x5692A2 => {
                edx = self.m.r32(esi.wrapping_add(0x68));
                eax = eax.wrapping_mul(0x1D);
                ecx = ecx.wrapping_mul(0x1D);
                eax = edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x12);
                edx = self.m.r32(esp.wrapping_add(4));
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                self.m.w32(edx, (eax));
                eax = self.m.r32(esi.wrapping_add(0x6C));
                edx = self.m.r32(esp.wrapping_add(8));
                ecx = eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x19);
                fl_c = ((ecx as u64) >> (32 - 16)) as u32 & 1;
                ecx = ecx.wrapping_shl(0x10 & 31);
                fl_a = ecx; fl_b = 0;
                self.m.w32(edx, (ecx));
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5692d0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5692d0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5692D0, 0);
        let mut pc = 0x5692D0u32;
        loop {
            match pc {
            0x5692D0 => {
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0x1C));
                eax = self.m.r32(edi.wrapping_add(0x4C));
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x5692E9; continue; }
                pc = 0x5692E5;
                continue;
            }
            0x5692E5 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5692EF;
                continue;
            }
            0x5692E9 => {
                fl_a = ecx; fl_b = eax;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5692EF; continue; }
                pc = 0x5692ED;
                continue;
            }
            0x5692ED => {
                eax = ecx;
                pc = 0x5692EF;
                continue;
            }
            0x5692EF => {
                ecx = self.m.r32(edi.wrapping_add(0x50));
                fl_c = ((ecx as u64) >> (32 - 16)) as u32 & 1;
                ecx = ecx.wrapping_shl(0x10 & 31);
                fl_a = ecx; fl_b = 0;
                fl_a = edx & edx; fl_b = 0;
                self.m.w32(edi.wrapping_add(0x5C), (eax));
                if (fl_a as i32) >= 0 { pc = 0x569300; continue; }
                pc = 0x5692FC;
                continue;
            }
            0x5692FC => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x569306;
                continue;
            }
            0x569300 => {
                fl_a = edx; fl_b = ecx;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x569306; continue; }
                pc = 0x569304;
                continue;
            }
            0x569304 => {
                ecx = edx;
                pc = 0x569306;
                continue;
            }
            0x569306 => {
                edx = esp.wrapping_add(0x14);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x20);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(edi.wrapping_add(0x60), (ecx));
                fl_c = (((ecx as i32) >> (16 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (0x10 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56931F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_569190(&mut r) { self.gen_bt.push(0x56931F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5692D0, 0x56931F);
                eax = self.m.r32(edi.wrapping_add(0x54));
                ebx = self.m.r32(esp.wrapping_add(0x1C));
                fl_a = ebx; fl_b = eax;
                ebp = self.m.r32(esp.wrapping_add(0x14));
                if fl_a != fl_b { pc = 0x569333; continue; }
                pc = 0x56932E;
                continue;
            }
            0x56932E => {
                fl_a = ebp; fl_b = self.m.r32(edi.wrapping_add(0x58));
                if fl_a == fl_b { pc = 0x569367; continue; }
                pc = 0x569333;
                continue;
            }
            0x569333 => {
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x569347; continue; }
                pc = 0x569337;
                continue;
            }
            0x569337 => {
                ecx = self.m.r32(edi.wrapping_add(0x58));
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x569347; continue; }
                pc = 0x56933E;
                continue;
            }
            0x56933E => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x569347);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_567aa0(&mut r) { self.gen_bt.push(0x569347); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5692D0, 0x569347);
                pc = 0x569347;
                continue;
            }
            0x569347 => {
                fl_a = ebx & ebx; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x569367; continue; }
                pc = 0x56934B;
                continue;
            }
            0x56934B => {
                fl_a = ebp & ebp; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x569367; continue; }
                pc = 0x56934F;
                continue;
            }
            0x56934F => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x569358);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_567aa0(&mut r) { self.gen_bt.push(0x569358); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5692D0, 0x569358);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x569361);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_567f80(&mut r) { self.gen_bt.push(0x569361); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5692D0, 0x569361);
                self.m.w32(edi.wrapping_add(0x54), (ebx));
                self.m.w32(edi.wrapping_add(0x58), (ebp));
                pc = 0x569367;
                continue;
            }
            0x569367 => {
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
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x569380 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_569380(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x569380, 0);
        let mut pc = 0x569380u32;
        loop {
            match pc {
            0x569380 => {
                fl_a = esp; fl_b = 0x14;
                esp = esp.wrapping_sub(0x14);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                eax = self.m.r32(esi.wrapping_add(0x3C));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = edi;
                if fl_a != fl_b { pc = 0x5694C7; continue; }
                pc = 0x569396;
                continue;
            }
            0x569396 => {
                fl_a = self.m.r32(esi.wrapping_add(0x40)); fl_b = edi;
                if fl_a != fl_b { pc = 0x5694C7; continue; }
                pc = 0x56939F;
                continue;
            }
            0x56939F => {
                eax = self.m.r32(esi.wrapping_add(0x44));
                fl_a = eax; fl_b = edi;
                if fl_a != fl_b { pc = 0x5693B3; continue; }
                pc = 0x5693A6;
                continue;
            }
            0x5693A6 => {
                fl_a = self.m.r32(esi.wrapping_add(0x48)); fl_b = edi;
                if fl_a == fl_b { pc = 0x5694DE; continue; }
                pc = 0x5693AF;
                continue;
            }
            0x5693AF => {
                fl_a = eax; fl_b = edi;
                if fl_a == fl_b { pc = 0x56942E; continue; }
                pc = 0x5693B3;
                continue;
            }
            0x5693B3 => {
                edi = self.m.r32(esi.wrapping_add(0x5C));
                ebp = self.m.r32(esi.wrapping_add(0x60));
                ebx = edi.wrapping_add(eax.wrapping_mul(1));
                eax = esp.wrapping_add(0x14);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x1C);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                eax = ebx;
                fl_c = (((ecx as i32) >> (16 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (0x10 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5693D6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_569190(&mut r) { self.gen_bt.push(0x5693D6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x569380, 0x5693D6);
                ecx = self.m.r32(esp.wrapping_add(0x14));
                edx = esp.wrapping_add(0x20);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x20);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x20));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5693ED);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_569270(&mut r) { self.gen_bt.push(0x5693ED); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x569380, 0x5693ED);
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                fl_a = edi; fl_b = ecx;
                edi = edi.wrapping_sub(ecx);
                if (fl_a.wrapping_sub(fl_b) as i32) >= 0 { pc = 0x5693FA; continue; }
                pc = 0x5693F5;
                continue;
            }
            0x5693F5 => {
                edi = edi | 0xFFFFFFFF;
                fl_a = edi; fl_b = 0;
                pc = 0x569403;
                continue;
            }
            0x5693FA => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edi & edi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edi = edx;
                pc = 0x569403;
                continue;
            }
            0x569403 => {
                eax = ebx;
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                if (fl_a.wrapping_sub(fl_b) as i32) >= 0 { pc = 0x56940E; continue; }
                pc = 0x569409;
                continue;
            }
            0x569409 => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x569417;
                continue;
            }
            0x56940E => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                eax = edx;
                pc = 0x569417;
                continue;
            }
            0x569417 => {
                fl_a = edi; fl_b = eax;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ebp;
                if fl_a == fl_b { pc = 0x569427; continue; }
                pc = 0x56941E;
                continue;
            }
            0x56941E => {
                self.m.w32(esi.wrapping_add(0x44), (0));
                pc = 0x569429;
                continue;
            }
            0x569427 => {
                ecx = ebx;
                pc = 0x569429;
                continue;
            }
            0x569429 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56942E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5692d0(&mut r) { self.gen_bt.push(0x56942E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x569380, 0x56942E);
                pc = 0x56942E;
                continue;
            }
            0x56942E => {
                eax = self.m.r32(esi.wrapping_add(0x48));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5694DE; continue; }
                pc = 0x569439;
                continue;
            }
            0x569439 => {
                edi = self.m.r32(esi.wrapping_add(0x60));
                ebp = self.m.r32(esi.wrapping_add(0x5C));
                ebx = edi.wrapping_add(eax.wrapping_mul(1));
                eax = esp.wrapping_add(0x14);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x1C);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                eax = ebp;
                fl_c = (((ecx as i32) >> (16 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (0x10 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56945C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_569190(&mut r) { self.gen_bt.push(0x56945C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x569380, 0x56945C);
                ecx = self.m.r32(esp.wrapping_add(0x14));
                edx = esp.wrapping_add(0x20);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x20);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x20));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x569473);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_569270(&mut r) { self.gen_bt.push(0x569473); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x569380, 0x569473);
                edx = self.m.r32(esp.wrapping_add(0x20));
                fl_a = edi; fl_b = edx;
                edi = edi.wrapping_sub(edx);
                if (fl_a.wrapping_sub(fl_b) as i32) >= 0 { pc = 0x569480; continue; }
                pc = 0x56947B;
                continue;
            }
            0x56947B => {
                edi = edi | 0xFFFFFFFF;
                fl_a = edi; fl_b = 0;
                pc = 0x569489;
                continue;
            }
            0x569480 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edi & edi; fl_b = 0;
                ecx = (ecx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edi = ecx;
                pc = 0x569489;
                continue;
            }
            0x569489 => {
                eax = ebx;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                if (fl_a.wrapping_sub(fl_b) as i32) >= 0 { pc = 0x569494; continue; }
                pc = 0x56948F;
                continue;
            }
            0x56948F => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x56949D;
                continue;
            }
            0x569494 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                ecx = (ecx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                eax = ecx;
                pc = 0x56949D;
                continue;
            }
            0x56949D => {
                fl_a = edi; fl_b = eax;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                if fl_a == fl_b { pc = 0x5694B8; continue; }
                pc = 0x5694A4;
                continue;
            }
            0x5694A4 => {
                self.m.w32(esi.wrapping_add(0x48), (0));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5694B0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5692d0(&mut r) { self.gen_bt.push(0x5694B0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x569380, 0x5694B0);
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
            0x5694B8 => {
                edx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5694BF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5692d0(&mut r) { self.gen_bt.push(0x5694BF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x569380, 0x5694BF);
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
            0x5694C7 => {
                edx = self.m.r32(esi.wrapping_add(0x60));
                ecx = self.m.r32(esi.wrapping_add(0x5C));
                let addo = self.m.r32(esi.wrapping_add(0x40));
                edx = edx.wrapping_add(self.m.r32(esi.wrapping_add(0x40)));
                fl_a = edx; fl_b = addo;
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5694D8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5692d0(&mut r) { self.gen_bt.push(0x5694D8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x569380, 0x5694D8);
                self.m.w32(esi.wrapping_add(0x40), (edi));
                self.m.w32(esi.wrapping_add(0x3C), (edi));
                pc = 0x5694DE;
                continue;
            }
            0x5694DE => {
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
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5694f0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5694f0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5694F0, 0);
        let mut pc = 0x5694F0u32;
        loop {
            match pc {
            0x5694F0 => {
                fl_a = (((self.m.r8(ecx.wrapping_add(0x1D0)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x569525; continue; }
                pc = 0x5694F9;
                continue;
            }
            0x5694F9 => {
                eax = self.m.r32(ecx.wrapping_add(0x1C8));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x569525; continue; }
                pc = 0x569503;
                continue;
            }
            0x569503 => {
                edx = self.m.r32(ecx);
                eax = eax.wrapping_mul(0xBB8);
                edx = self.m.r32(edx.wrapping_add(0x24));
                eax = (((self.m.r8(eax.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(0x765)) as u32) as u8 as i8 as i32) as u32);
                edx = self.m.r32(ecx.wrapping_add(4));
                fl_a = self.m.r32(ecx.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x20)); fl_b = eax;
                if fl_a != fl_b { pc = 0x569525; continue; }
                pc = 0x56951F;
                continue;
            }
            0x56951F => {
                eax = 1;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x569525 => {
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

    /// WA 0x569530 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_569530(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x569530, 0);
        let mut pc = 0x569530u32;
        loop {
            match pc {
            0x569530 => {
                edx = self.m.r32(eax);
                ecx = ecx.wrapping_mul(0xBB8);
                edx = self.m.r32(edx.wrapping_add(0x24));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = (((self.m.r8(edx.wrapping_add(ecx.wrapping_mul(1)).wrapping_sub(0x765)) as u32) as u8 as i8 as i32) as u32);
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(eax.wrapping_add(0x38)); fl_b = ecx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x569573; continue; }
                pc = 0x56954B;
                continue;
            }
            0x56954B => {
                edx = eax.wrapping_add(0x20);
                pc = 0x569550;
                continue;
            }
            0x569550 => {
                fl_a = self.m.r32(edx); fl_b = esi;
                if fl_a == fl_b { pc = 0x569561; continue; }
                pc = 0x569554;
                continue;
            }
            0x569554 => {
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 4;
                edx = edx.wrapping_add(4);
                fl_a = edx; fl_b = addo;
                fl_a = ecx; fl_b = self.m.r32(eax.wrapping_add(0x38));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x569550; continue; }
                pc = 0x56955F;
                continue;
            }
            0x56955F => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x569561 => {
                fl_a = ecx; fl_b = self.m.r32(eax.wrapping_add(4));
                if fl_a == fl_b { pc = 0x569573; continue; }
                pc = 0x569566;
                continue;
            }
            0x569566 => {
                self.m.w32(eax.wrapping_add(4), (ecx));
                self.m.w32(eax.wrapping_add(0x1CC), (1));
                pc = 0x569573;
                continue;
            }
            0x569573 => {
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

    /// WA 0x569580 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_569580(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x569580, 0);
        let mut pc = 0x569580u32;
        loop {
            match pc {
            0x569580 => {
                eax = self.m.r32(esi.wrapping_add(0x1D4));
                fl_a = esp; fl_b = 0x10;
                esp = esp.wrapping_sub(0x10);
                fl_a = eax & eax; fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == 0 { pc = 0x569722; continue; }
                pc = 0x569594;
                continue;
            }
            0x569594 => {
                ebx = self.m.r32(esi.wrapping_add(0x50));
                edi = self.m.r32(esi.wrapping_add(0x4C));
                ecx = self.m.r32(esi);
                eax = self.m.r32(ecx.wrapping_add(0x138));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ecx.wrapping_add(0x77B4));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x20), (eax));
                eax = ebx.wrapping_sub(1);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = self.m.r32(esp.wrapping_add(0x20));
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                fl_a = edx; fl_b = 0x18;
                edx = edx.wrapping_sub(0x18);
                fl_c = ((edx as u64) >> (32 - 16)) as u32 & 1;
                edx = edx.wrapping_shl(0x10 & 31);
                fl_a = edx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x2C), (ebx));
                self.m.w32(esp.wrapping_add(0x20), (edx));
                ebp = edi.wrapping_add(0x1E);
                fl_c = ((ebp as u64) >> (32 - 16)) as u32 & 1;
                ebp = ebp.wrapping_shl(0x10 & 31);
                fl_a = ebp; fl_b = 0;
                eax = ebp;
                ebx = 0x10000;
                fl_a = ebx; fl_b = self.m.r32(esi.wrapping_add(0x1D4));
                ebx = ebx.wrapping_sub(self.m.r32(esi.wrapping_add(0x1D4)));
                self.m.w32(esp.wrapping_add(0x24), (ebp));
                { let p = (eax as i32 as i64) * (ebx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                ebx = eax;
                eax = self.m.r32(ecx.wrapping_add(0x77AC));
                ecx = self.m.r32(ecx.wrapping_add(0x524));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                ebp = eax;
                eax = edi.wrapping_sub(1);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((ebp as i32) >> (1 - 1)) as u32) & 1;
                ebp = (((ebp as i32) >> (1 & 31)) as u32);
                fl_a = ebp; fl_b = 0;
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = ebp; fl_b = eax;
                ebp = ebp.wrapping_sub(eax);
                eax = self.m.r32(esp.wrapping_add(0x20));
                fl_a = ebp; fl_b = 0xC;
                ebp = ebp.wrapping_sub(0xC);
                fl_c = ((ebp as u64) >> (32 - 16)) as u32 & 1;
                ebp = ebp.wrapping_shl(0x10 & 31);
                fl_a = ebp; fl_b = 0;
                let addo = ebp;
                ebx = ebx.wrapping_add(ebp);
                fl_a = ebx; fl_b = addo;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = eax;
                self.m.w32(esp.wrapping_add(0x30), (edi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56962D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_542170(&mut r) { self.gen_bt.push(0x56962D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x569580, 0x56962D);
                ebx = self.m.r32(esi.wrapping_add(0x1B8));
                fl_a = ebx & ebx; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x569722; continue; }
                pc = 0x56963B;
                continue;
            }
            0x56963B => {
                ecx = self.m.r32(esi);
                edx = (((self.m.r16(ecx.wrapping_add(0x76B2)) as u32) as u16 as i16 as i32) as u32);
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x569722; continue; }
                pc = 0x56964E;
                continue;
            }
            0x56964E => {
                edi = ecx.wrapping_add(0x7692);
                pc = 0x569654;
                continue;
            }
            0x569654 => {
                ebp = (((self.m.r16(edi) as u32) as u16 as i16 as i32) as u32);
                fl_a = ebp; fl_b = ebx;
                if fl_a == fl_b { pc = 0x56966C; continue; }
                pc = 0x56965B;
                continue;
            }
            0x56965B => {
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = 2;
                edi = edi.wrapping_add(2);
                fl_a = edi; fl_b = addo;
                fl_a = eax; fl_b = edx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x569654; continue; }
                pc = 0x569665;
                continue;
            }
            0x569665 => {
                edi = self.m.r32(esp);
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
            0x56966C => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x569722; continue; }
                pc = 0x569674;
                continue;
            }
            0x569674 => {
                eax = self.m.r32(esp.wrapping_add(0x10));
                edx = 0x10000;
                fl_a = edx; fl_b = self.m.r32(esi.wrapping_add(0x1D4));
                edx = edx.wrapping_sub(self.m.r32(esi.wrapping_add(0x1D4)));
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                ebx = eax;
                eax = self.m.r32(ecx.wrapping_add(0x77AC));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x14));
                eax = eax.wrapping_sub(self.m.r32(esp.wrapping_add(0x14)));
                fl_a = eax; fl_b = 2;
                eax = eax.wrapping_sub(2);
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                let addo = eax;
                ebx = ebx.wrapping_add(eax);
                fl_a = ebx; fl_b = addo;
                eax = self.m.r32(ecx.wrapping_add(0x77B4));
                let addo = self.m.r32(esi.wrapping_add(0x5C));
                ebx = ebx.wrapping_add(self.m.r32(esi.wrapping_add(0x5C)));
                fl_a = ebx; fl_b = addo;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edi = eax;
                fl_c = (((edi as i32) >> (1 - 1)) as u32) & 1;
                edi = (((edi as i32) >> (1 & 31)) as u32);
                fl_a = edi; fl_b = 0;
                fl_a = edi; fl_b = self.m.r32(esp.wrapping_add(0x18));
                edi = edi.wrapping_sub(self.m.r32(esp.wrapping_add(0x18)));
                fl_a = edi; fl_b = 0xE;
                edi = edi.wrapping_sub(0xE);
                fl_c = ((edi as u64) >> (32 - 16)) as u32 & 1;
                edi = edi.wrapping_shl(0x10 & 31);
                fl_a = edi; fl_b = 0;
                let addo = self.m.r32(esi.wrapping_add(0x60));
                edi = edi.wrapping_add(self.m.r32(esi.wrapping_add(0x60)));
                fl_a = edi; fl_b = addo;
                fl_a = self.m.r32(esi.wrapping_add(0x1DC)); fl_b = 0;
                if fl_a == fl_b { pc = 0x569722; continue; }
                pc = 0x5696CB;
                continue;
            }
            0x5696CB => {
                eax = self.m.r32(esi.wrapping_add(0x1C8));
                fl_a = eax & eax; fl_b = 0;
                { let v = 0xA000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == 0 { pc = 0x5696F1; continue; }
                pc = 0x5696DA;
                continue;
            }
            0x5696DA => {
                edx = self.m.r32(ecx.wrapping_add(0x24));
                eax = eax.wrapping_mul(0xBB8);
                eax = (self.m.r8(eax.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(0x767)) as u32);
                let addo = 0x20;
                eax = eax.wrapping_add(0x20);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x569712;
                continue;
            }
            0x5696F1 => {
                ecx = self.m.r32(ecx.wrapping_add(0x524));
                { let v = 0x8000025; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x569706);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541fe0(&mut r) { self.gen_bt.push(0x569706); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x569580, 0x569706);
                ecx = self.m.r32(esi);
                { let v = 0xA000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000020; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x569712;
                continue;
            }
            0x569712 => {
                ecx = self.m.r32(ecx.wrapping_add(0x524));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x569722);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541fe0(&mut r) { self.gen_bt.push(0x569722); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x569580, 0x569722);
                pc = 0x569722;
                continue;
            }
            0x569722 => {
                edi = self.m.r32(esp);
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

    /// WA 0x569730 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_569730(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x569730, 0);
        let mut pc = 0x569730u32;
        loop {
            match pc {
            0x569730 => {
                fl_a = self.m.r32(esi.wrapping_add(0x1B8)); fl_b = 0;
                self.m.w32(esi.wrapping_add(0x1DC), (1));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x569758; continue; }
                pc = 0x569743;
                continue;
            }
            0x569743 => {
                ecx = self.m.r32(esi);
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x7650;
                ecx = ecx.wrapping_add(0x7650);
                fl_a = ecx; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x569752);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_525f50(&mut r) { self.gen_bt.push(0x569752); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x569730, 0x569752);
                self.m.w32(esi.wrapping_add(0x1B8), (eax));
                pc = 0x569758;
                continue;
            }
            0x569758 => {
                self.m.w32(esi.wrapping_add(0x1D8), (0x10000));
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x569770 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_569770(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x569770, 0);
        let mut pc = 0x569770u32;
        loop {
            match pc {
            0x569770 => {
                fl_a = self.m.r32(esi.wrapping_add(0x1B8)); fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = esi.wrapping_add(0x1B8);
                self.m.w32(esi.wrapping_add(0x1DC), (0));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x569796; continue; }
                pc = 0x56978A;
                continue;
            }
            0x56978A => {
                eax = self.m.r32(esi);
                let addo = 0x7650;
                eax = eax.wrapping_add(0x7650);
                fl_a = eax; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x569796);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_526000(&mut r) { self.gen_bt.push(0x569796); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x569770, 0x569796);
                pc = 0x569796;
                continue;
            }
            0x569796 => {
                self.m.w32(esi.wrapping_add(0x1D8), (0));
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

    /// WA 0x5697b0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5697b0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5697B0, 0);
        let mut pc = 0x5697B0u32;
        loop {
            match pc {
            0x569380 => {
                fl_a = esp; fl_b = 0x14;
                esp = esp.wrapping_sub(0x14);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                eax = self.m.r32(esi.wrapping_add(0x3C));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = edi;
                if fl_a != fl_b { pc = 0x5694C7; continue; }
                pc = 0x569396;
                continue;
            }
            0x569396 => {
                fl_a = self.m.r32(esi.wrapping_add(0x40)); fl_b = edi;
                if fl_a != fl_b { pc = 0x5694C7; continue; }
                pc = 0x56939F;
                continue;
            }
            0x56939F => {
                eax = self.m.r32(esi.wrapping_add(0x44));
                fl_a = eax; fl_b = edi;
                if fl_a != fl_b { pc = 0x5693B3; continue; }
                pc = 0x5693A6;
                continue;
            }
            0x5693A6 => {
                fl_a = self.m.r32(esi.wrapping_add(0x48)); fl_b = edi;
                if fl_a == fl_b { pc = 0x5694DE; continue; }
                pc = 0x5693AF;
                continue;
            }
            0x5693AF => {
                fl_a = eax; fl_b = edi;
                if fl_a == fl_b { pc = 0x56942E; continue; }
                pc = 0x5693B3;
                continue;
            }
            0x5693B3 => {
                edi = self.m.r32(esi.wrapping_add(0x5C));
                ebp = self.m.r32(esi.wrapping_add(0x60));
                ebx = edi.wrapping_add(eax.wrapping_mul(1));
                eax = esp.wrapping_add(0x14);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x1C);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                eax = ebx;
                fl_c = (((ecx as i32) >> (16 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (0x10 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5693D6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_569190(&mut r) { self.gen_bt.push(0x5693D6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5697B0, 0x5693D6);
                ecx = self.m.r32(esp.wrapping_add(0x14));
                edx = esp.wrapping_add(0x20);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x20);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x20));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5693ED);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_569270(&mut r) { self.gen_bt.push(0x5693ED); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5697B0, 0x5693ED);
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                fl_a = edi; fl_b = ecx;
                edi = edi.wrapping_sub(ecx);
                if (fl_a.wrapping_sub(fl_b) as i32) >= 0 { pc = 0x5693FA; continue; }
                pc = 0x5693F5;
                continue;
            }
            0x5693F5 => {
                edi = edi | 0xFFFFFFFF;
                fl_a = edi; fl_b = 0;
                pc = 0x569403;
                continue;
            }
            0x5693FA => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edi & edi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edi = edx;
                pc = 0x569403;
                continue;
            }
            0x569403 => {
                eax = ebx;
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                if (fl_a.wrapping_sub(fl_b) as i32) >= 0 { pc = 0x56940E; continue; }
                pc = 0x569409;
                continue;
            }
            0x569409 => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x569417;
                continue;
            }
            0x56940E => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                eax = edx;
                pc = 0x569417;
                continue;
            }
            0x569417 => {
                fl_a = edi; fl_b = eax;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ebp;
                if fl_a == fl_b { pc = 0x569427; continue; }
                pc = 0x56941E;
                continue;
            }
            0x56941E => {
                self.m.w32(esi.wrapping_add(0x44), (0));
                pc = 0x569429;
                continue;
            }
            0x569427 => {
                ecx = ebx;
                pc = 0x569429;
                continue;
            }
            0x569429 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56942E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5692d0(&mut r) { self.gen_bt.push(0x56942E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5697B0, 0x56942E);
                pc = 0x56942E;
                continue;
            }
            0x56942E => {
                eax = self.m.r32(esi.wrapping_add(0x48));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5694DE; continue; }
                pc = 0x569439;
                continue;
            }
            0x569439 => {
                edi = self.m.r32(esi.wrapping_add(0x60));
                ebp = self.m.r32(esi.wrapping_add(0x5C));
                ebx = edi.wrapping_add(eax.wrapping_mul(1));
                eax = esp.wrapping_add(0x14);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x1C);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                eax = ebp;
                fl_c = (((ecx as i32) >> (16 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (0x10 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56945C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_569190(&mut r) { self.gen_bt.push(0x56945C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5697B0, 0x56945C);
                ecx = self.m.r32(esp.wrapping_add(0x14));
                edx = esp.wrapping_add(0x20);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x20);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x20));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x569473);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_569270(&mut r) { self.gen_bt.push(0x569473); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5697B0, 0x569473);
                edx = self.m.r32(esp.wrapping_add(0x20));
                fl_a = edi; fl_b = edx;
                edi = edi.wrapping_sub(edx);
                if (fl_a.wrapping_sub(fl_b) as i32) >= 0 { pc = 0x569480; continue; }
                pc = 0x56947B;
                continue;
            }
            0x56947B => {
                edi = edi | 0xFFFFFFFF;
                fl_a = edi; fl_b = 0;
                pc = 0x569489;
                continue;
            }
            0x569480 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edi & edi; fl_b = 0;
                ecx = (ecx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                edi = ecx;
                pc = 0x569489;
                continue;
            }
            0x569489 => {
                eax = ebx;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                if (fl_a.wrapping_sub(fl_b) as i32) >= 0 { pc = 0x569494; continue; }
                pc = 0x56948F;
                continue;
            }
            0x56948F => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x56949D;
                continue;
            }
            0x569494 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                ecx = (ecx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                eax = ecx;
                pc = 0x56949D;
                continue;
            }
            0x56949D => {
                fl_a = edi; fl_b = eax;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                if fl_a == fl_b { pc = 0x5694B8; continue; }
                pc = 0x5694A4;
                continue;
            }
            0x5694A4 => {
                self.m.w32(esi.wrapping_add(0x48), (0));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5694B0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5692d0(&mut r) { self.gen_bt.push(0x5694B0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5697B0, 0x5694B0);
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
            0x5694B8 => {
                edx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5694BF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5692d0(&mut r) { self.gen_bt.push(0x5694BF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5697B0, 0x5694BF);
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
            0x5694C7 => {
                edx = self.m.r32(esi.wrapping_add(0x60));
                ecx = self.m.r32(esi.wrapping_add(0x5C));
                let addo = self.m.r32(esi.wrapping_add(0x40));
                edx = edx.wrapping_add(self.m.r32(esi.wrapping_add(0x40)));
                fl_a = edx; fl_b = addo;
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5694D8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5692d0(&mut r) { self.gen_bt.push(0x5694D8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5697B0, 0x5694D8);
                self.m.w32(esi.wrapping_add(0x40), (edi));
                self.m.w32(esi.wrapping_add(0x3C), (edi));
                pc = 0x5694DE;
                continue;
            }
            0x5694DE => {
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
            0x5697B0 => {
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                eax = self.m.r32(esi);
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xF398)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5697F1; continue; }
                pc = 0x5697C8;
                continue;
            }
            0x5697C8 => {
                ebx = self.m.r32(esi.wrapping_add(0x1D8));
                ecx = self.m.r32(esi.wrapping_add(0x1D4));
                eax = ebx;
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = eax; fl_b = edi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5697F1; continue; }
                pc = 0x5697E1;
                continue;
            }
            0x5697E1 => {
                fl_a = ebx; fl_b = ecx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5697E7; continue; }
                pc = 0x5697E5;
                continue;
            }
            0x5697E5 => {
                fl_a = 0; fl_b = edi;
                edi = 0u32.wrapping_sub(edi);
                pc = 0x5697E7;
                continue;
            }
            0x5697E7 => {
                let addo = edi;
                ecx = ecx.wrapping_add(edi);
                fl_a = ecx; fl_b = addo;
                self.m.w32(esi.wrapping_add(0x1D4), (ecx));
                pc = 0x5697FD;
                continue;
            }
            0x5697F1 => {
                edx = self.m.r32(esi.wrapping_add(0x1D8));
                self.m.w32(esi.wrapping_add(0x1D4), (edx));
                pc = 0x5697FD;
                continue;
            }
            0x5697FD => {
                fl_a = self.m.r32(esi.wrapping_add(0x1DC)); fl_b = 0;
                if fl_a == fl_b { pc = 0x56985A; continue; }
                pc = 0x569806;
                continue;
            }
            0x569806 => {
                fl_a = self.m.r32(esi.wrapping_add(0x1CC)); fl_b = 0;
                if fl_a == fl_b { pc = 0x569820; continue; }
                pc = 0x56980F;
                continue;
            }
            0x56980F => {
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x569816);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_568220(&mut r) { self.gen_bt.push(0x569816); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5697B0, 0x569816);
                self.m.w32(esi.wrapping_add(0x1CC), (0));
                pc = 0x569820;
                continue;
            }
            0x569820 => {
                eax = esp.wrapping_add(0xC);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = esi.wrapping_add(0x1BC);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = esp.wrapping_add(0x18);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x569835);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5690b0(&mut r) { self.gen_bt.push(0x569835); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5697B0, 0x569835);
                eax = self.m.r32(ebx);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x56984D; continue; }
                pc = 0x56983B;
                continue;
            }
            0x56983B => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x569843);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5679c0(&mut r) { self.gen_bt.push(0x569843); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5697B0, 0x569843);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x56984D; continue; }
                pc = 0x569847;
                continue;
            }
            0x569847 => {
                self.m.w32(ebx, (0));
                pc = 0x56984D;
                continue;
            }
            0x56984D => {
                eax = esi;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                pc = 0x569380;
                continue;
            }
            0x56985A => {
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

    /// WA 0x569870 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_569870(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x569870, 0);
        let mut pc = 0x569870u32;
        loop {
            match pc {
            0x569870 => {
                fl_a = esp; fl_b = 0x10;
                esp = esp.wrapping_sub(0x10);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x1C));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(edi.wrapping_add(0x1C8)); fl_b = eax;
                eax = (eax & !0xFF) | (((fl_a != fl_b) as u32) & 0xFF);
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ebp.wrapping_add(4)); fl_b = ecx;
                ecx = (ecx & !0xFF) | (((fl_a != fl_b) as u32) & 0xFF);
                fl_a = eax; fl_b = ecx;
                if fl_a != fl_b { pc = 0x569BAB; continue; }
                pc = 0x569898;
                continue;
            }
            0x569898 => {
                edx = self.m.r32(edi);
                eax = self.m.r32(edx.wrapping_add(0x548));
                fl_a = (((self.m.r8(eax.wrapping_add(0x1D0)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x5698CF; continue; }
                pc = 0x5698A9;
                continue;
            }
            0x5698A9 => {
                ecx = self.m.r32(eax.wrapping_add(0x1C8));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x5698CF; continue; }
                pc = 0x5698B3;
                continue;
            }
            0x5698B3 => {
                esi = self.m.r32(eax);
                ecx = ecx.wrapping_mul(0xBB8);
                esi = self.m.r32(esi.wrapping_add(0x24));
                ecx = (((self.m.r8(esi.wrapping_add(ecx.wrapping_mul(1)).wrapping_sub(0x765)) as u32) as u8 as i8 as i32) as u32);
                esi = self.m.r32(eax.wrapping_add(4));
                fl_a = self.m.r32(eax.wrapping_add(esi.wrapping_mul(4)).wrapping_add(0x20)); fl_b = ecx;
                if fl_a == fl_b { pc = 0x5698E8; continue; }
                pc = 0x5698CF;
                continue;
            }
            0x5698CF => {
                edx = self.m.r32(edx.wrapping_add(0x24));
                fl_a = (((self.m.r8(edx.wrapping_add(0xDB08)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x5698E8; continue; }
                pc = 0x5698DB;
                continue;
            }
            0x5698DB => {
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 0x33;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x569BA4; continue; }
                pc = 0x5698E8;
                continue;
            }
            0x5698E8 => {
                fl_a = self.m.r32(edi.wrapping_add(0x1DC)); fl_b = 0;
                if fl_a != fl_b { pc = 0x569989; continue; }
                pc = 0x5698F5;
                continue;
            }
            0x5698F5 => {
                edx = self.m.r32(ebp);
                eax = self.m.r32(edx);
                ecx = ebp;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5698FE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5698FE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x569870, 0x5698FE);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x569BAB; continue; }
                pc = 0x569906;
                continue;
            }
            0x569906 => {
                ecx = self.m.r32(edi);
                ecx = self.m.r32(ecx.wrapping_add(0x10));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(4));
                eax = esp.wrapping_add(0x24);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x18);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x20);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x569921);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x569921); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x569870, 0x569921);
                fl_a = (((self.m.r8(esp.wrapping_add(0x24)) as u32) & 2) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x569BAB; continue; }
                pc = 0x56992C;
                continue;
            }
            0x56992C => {
                eax = self.m.r32(ebp);
                edx = self.m.r32(eax.wrapping_add(4));
                ecx = ebp;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x569936);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x569936); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x569870, 0x569936);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x569BAB; continue; }
                pc = 0x56993E;
                continue;
            }
            0x56993E => {
                eax = self.m.r32(edi);
                ecx = self.m.r32(eax.wrapping_add(0x10));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(8));
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56994C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56994C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x569870, 0x56994C);
                ecx = self.m.r32(edi);
                ecx = self.m.r32(ecx.wrapping_add(0x10));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x569958);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x569958); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x569870, 0x569958);
                ecx = self.m.r32(ebp.wrapping_add(4));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x569AB6; continue; }
                pc = 0x569963;
                continue;
            }
            0x569963 => {
                eax = edi;
                self.m.w32(edi.wrapping_add(0x1C8), (ecx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x569970);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_569530(&mut r) { self.gen_bt.push(0x569970); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x569870, 0x569970);
                pc = 0x569970;
                continue;
            }
            0x569970 => {
                esi = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x569977);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_569730(&mut r) { self.gen_bt.push(0x569977); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x569870, 0x569977);
                edx = self.m.r32(ebp);
                eax = self.m.r32(edx.wrapping_add(8));
                ecx = ebp;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x569981);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x569981); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x569870, 0x569981);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x569BAB; continue; }
                pc = 0x569989;
                continue;
            }
            0x569989 => {
                ebx = self.m.r32(edi);
                esi = self.m.r32(edi.wrapping_add(0x1B8));
                edx = ebx.wrapping_add(0x7650);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56999C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_525fd0(&mut r) { self.gen_bt.push(0x56999C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x569870, 0x56999C);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x569BAB; continue; }
                pc = 0x5699A4;
                continue;
            }
            0x5699A4 => {
                ecx = self.m.r32(ebx.wrapping_add(0x10));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(4));
                eax = esp.wrapping_add(0x24);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x18);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x20);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5699BD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5699BD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x569870, 0x5699BD);
                eax = self.m.r32(edi);
                ecx = self.m.r32(eax.wrapping_add(0x10));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5699C9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5699C9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x569870, 0x5699C9);
                ecx = self.m.r32(edi);
                ecx = self.m.r32(ecx.wrapping_add(0x10));
                edx = self.m.r32(ecx);
                esi = self.m.r32(esp.wrapping_add(0x24));
                eax = self.m.r32(edx.wrapping_add(8));
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = esi & 2;
                fl_a = esi; fl_b = 0;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5699DE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5699DE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x569870, 0x5699DE);
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x569BA4; continue; }
                pc = 0x5699E6;
                continue;
            }
            0x5699E6 => {
                edx = self.m.r32(ebp);
                eax = self.m.r32(edx.wrapping_add(0xC));
                ecx = ebp;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5699F0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5699F0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x569870, 0x5699F0);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x569BA4; continue; }
                pc = 0x5699F8;
                continue;
            }
            0x5699F8 => {
                eax = self.m.r32(esp.wrapping_add(0x14));
                ecx = self.m.r32(esp.wrapping_add(0x18));
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                fl_c = ((ecx as u64) >> (32 - 16)) as u32 & 1;
                ecx = ecx.wrapping_shl(0x10 & 31);
                fl_a = ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x569A0B; continue; }
                pc = 0x569A08;
                continue;
            }
            0x569A08 => {
                self.m.w32(edi.wrapping_add(0x3C), (ecx));
                pc = 0x569A0B;
                continue;
            }
            0x569A0B => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x569A12; continue; }
                pc = 0x569A0F;
                continue;
            }
            0x569A0F => {
                self.m.w32(edi.wrapping_add(0x40), (eax));
                pc = 0x569A12;
                continue;
            }
            0x569A12 => {
                eax = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x569A19);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_569380(&mut r) { self.gen_bt.push(0x569A19); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x569870, 0x569A19);
                ecx = self.m.r32(edi);
                ecx = self.m.r32(ecx.wrapping_add(0x10));
                edx = self.m.r32(ecx);
                esi = self.m.r32(esp.wrapping_add(0x24));
                eax = self.m.r32(edx.wrapping_add(8));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = esi & 1;
                fl_a = esi; fl_b = 0;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x569A2E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x569A2E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x569870, 0x569A2E);
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x569BAB; continue; }
                pc = 0x569A36;
                continue;
            }
            0x569A36 => {
                esi = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x569A3D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_569130(&mut r) { self.gen_bt.push(0x569A3D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x569870, 0x569A3D);
                ebx = eax;
                fl_a = ebx & ebx; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x569B27; continue; }
                pc = 0x569A47;
                continue;
            }
            0x569A47 => {
                ebp = self.m.r32(edi);
                esi = self.m.r32(ebp.wrapping_add(0x24));
                fl_a = (((self.m.r8(esi.wrapping_add(0xDB08)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x569A62; continue; }
                pc = 0x569A55;
                continue;
            }
            0x569A55 => {
                fl_a = (((self.m.r8(esi.wrapping_add(0xD9DC)) as u32)) & 0xFF); fl_b = ((0xC) & 0xFF);
                if fl_a == fl_b { pc = 0x569AF0; continue; }
                pc = 0x569A62;
                continue;
            }
            0x569A62 => {
                ecx = self.m.r32(edi.wrapping_add(ebx.wrapping_mul(4)).wrapping_add(0x20));
                self.m.w32(esp.wrapping_add(0x1C), (ecx));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((self.m.r8(esi.wrapping_add(0x44C)) as u32)) & 0xFF); fl_b = (((ecx & 0xFF)) & 0xFF);
                if fl_a <= fl_b { pc = 0x569BAB; continue; }
                pc = 0x569A78;
                continue;
            }
            0x569A78 => {
                eax = esi;
                let addo = 0x450;
                eax = eax.wrapping_add(0x450);
                fl_a = eax; fl_b = addo;
                pc = 0x569A80;
                continue;
            }
            0x569A80 => {
                edx = (((self.m.r8(eax.wrapping_add(3)) as u32) as u8 as i8 as i32) as u32);
                fl_a = edx; fl_b = self.m.r32(esp.wrapping_add(0x1C));
                if fl_a != fl_b { pc = 0x569A94; continue; }
                pc = 0x569A8A;
                continue;
            }
            0x569A8A => {
                edx = (edx & !0xFF) | (((self.m.r8(eax) as u32)) & 0xFF);
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = (((self.m.r8(esi.wrapping_add(0xD9DC)) as u32)) & 0xFF);
                if fl_a == fl_b { pc = 0x569AF0; continue; }
                pc = 0x569A94;
                continue;
            }
            0x569A94 => {
                edx = ebp;
                edx = self.m.r32(edx.wrapping_add(0x24));
                edx = (self.m.r8(edx.wrapping_add(0x44C)) as u32);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 0xBB8;
                eax = eax.wrapping_add(0xBB8);
                fl_a = eax; fl_b = addo;
                fl_a = ecx; fl_b = edx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x569A80; continue; }
                pc = 0x569AAC;
                continue;
            }
            0x569AAC => {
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
            0x569AB6 => {
                fl_a = self.m.r32(edi.wrapping_add(0x38)); fl_b = 0;
                if fl_a != fl_b { pc = 0x569970; continue; }
                pc = 0x569AC0;
                continue;
            }
            0x569AC0 => {
                edi = self.m.r32(edi);
                fl_a = self.m.r32(edi.wrapping_add(8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x569BAB; continue; }
                pc = 0x569ACC;
                continue;
            }
            0x569ACC => {
                ecx = self.m.r32(edi.wrapping_add(8));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x78; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x569AE6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x569AE6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x569870, 0x569AE6);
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
            0x569AF0 => {
                fl_a = self.m.r32(ebp.wrapping_add(8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x569B10; continue; }
                pc = 0x569AF6;
                continue;
            }
            0x569AF6 => {
                ecx = self.m.r32(ebp.wrapping_add(8));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0xC));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x77; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x569B10);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x569B10); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x569870, 0x569B10);
                pc = 0x569B10;
                continue;
            }
            0x569B10 => {
                self.m.w32(edi.wrapping_add(4), (ebx));
                self.m.w32(edi.wrapping_add(0x1CC), (1));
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
            0x569B27 => {
                fl_a = self.m.r32(edi.wrapping_add(0x1BC)); fl_b = 0;
                if fl_a == fl_b { pc = 0x569B78; continue; }
                pc = 0x569B30;
                continue;
            }
            0x569B30 => {
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x569B37);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5694f0(&mut r) { self.gen_bt.push(0x569B37); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x569870, 0x569B37);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x569B78; continue; }
                pc = 0x569B3B;
                continue;
            }
            0x569B3B => {
                eax = self.m.r32(edi);
                fl_a = self.m.r32(eax.wrapping_add(8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x569B5D; continue; }
                pc = 0x569B43;
                continue;
            }
            0x569B43 => {
                ecx = self.m.r32(eax.wrapping_add(8));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0xC));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x77; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x569B5D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x569B5D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x569870, 0x569B5D);
                pc = 0x569B5D;
                continue;
            }
            0x569B5D => {
                ecx = self.m.r32(edi.wrapping_add(0x1BC));
                eax = self.m.r32(ebp);
                edx = self.m.r32(eax.wrapping_add(0x10));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x569B6E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x569B6E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x569870, 0x569B6E);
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
            0x569B78 => {
                edi = self.m.r32(edi);
                fl_a = self.m.r32(edi.wrapping_add(8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x569BAB; continue; }
                pc = 0x569B80;
                continue;
            }
            0x569B80 => {
                ecx = self.m.r32(edi.wrapping_add(8));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0xC));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x78; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x569B9A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x569B9A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x569870, 0x569B9A);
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
            0x569BA4 => {
                esi = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x569BAB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_569770(&mut r) { self.gen_bt.push(0x569BAB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x569870, 0x569BAB);
                pc = 0x569BAB;
                continue;
            }
            0x569BAB => {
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

    /// WA 0x569bc0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_569bc0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x569BC0, 0);
        let mut pc = 0x569BC0u32;
        loop {
            match pc {
            0x569BC0 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(edi); fl_b = esi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x569BE0; continue; }
                pc = 0x569BC7;
                continue;
            }
            0x569BC7 => {
                eax = self.m.r32(edi.wrapping_add(4));
                ecx = self.m.r32(eax.wrapping_add(esi.wrapping_mul(4)));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x569BD9; continue; }
                pc = 0x569BD1;
                continue;
            }
            0x569BD1 => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x569BD9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x569BD9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x569BC0, 0x569BD9);
                pc = 0x569BD9;
                continue;
            }
            0x569BD9 => {
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = esi; fl_b = self.m.r32(edi);
                if (fl_a as i32) < (fl_b as i32) { pc = 0x569BC7; continue; }
                pc = 0x569BE0;
                continue;
            }
            0x569BE0 => {
                ecx = self.m.r32(edi.wrapping_add(4));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x569BE9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x569BE9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x569BC0, 0x569BE9);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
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

    /// WA 0x569bf0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_569bf0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x569BF0, 0);
        let mut pc = 0x569BF0u32;
        loop {
            match pc {
            0x569BF0 => {
                fl_a = (((self.m.r8(esp.wrapping_add(4)) as u32) & 1) & 0xFF); fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                self.m.w32(esi, (0x66A2B8));
                if fl_a == 0 { pc = 0x569C09; continue; }
                pc = 0x569C00;
                continue;
            }
            0x569C00 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x569C06);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x569C06); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x569BF0, 0x569C06);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x569C09;
                continue;
            }
            0x569C09 => {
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

    /// display_ctor
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_569c10(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x569C10, 0);
        let mut pc = 0x569C10u32;
        loop {
            match pc {
            0x569C10 => {
                eax = 0;
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60D1C3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x14));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x569C30);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_522db0(&mut r) { self.gen_bt.push(0x569C30); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x569C10, 0x569C30);
                eax = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esi, (0x66A218));
                self.m.w32(esi.wrapping_add(0x3580), (eax));
                self.m.w32(esi.wrapping_add(0x3584), (eax));
                self.m.w32(esi.wrapping_add(0x3588), (eax));
                self.m.w32(esi.wrapping_add(0x3DB4), (8));
                self.m.w32(esi.wrapping_add(0x3DBC), (eax));
                self.m.w32(esi.wrapping_add(0x3DC0), (eax));
                self.m.w32(esi.wrapping_add(0x3DB8), (eax));
                self.m.w32(esi.wrapping_add(0x3DB0), (eax));
                self.m.w32(esi.wrapping_add(0x3DC4), (eax));
                self.m.w32(esi.wrapping_add(0x3DC8), (eax));
                self.m.w32(esi.wrapping_add(0x3DCC), (eax));
                self.m.w32(esi.wrapping_add(0x3DD0), (eax));
                self.m.w32(esi.wrapping_add(0x3DAC), (1));
                self.m.w32(esi.wrapping_add(0x3DA8), (0x664144));
                ecx = self.m.r32(esp.wrapping_add(4));
                self.m.w32(esi.wrapping_add(0x24DFC), (eax));
                self.m.w32(esi.wrapping_add(0x24E00), (eax));
                self.m.w32(esi.wrapping_add(0x24E04), (eax));
                self.m.w32(esi.wrapping_add(0x3540), (eax));
                self.m.w32(esi.wrapping_add(0x3528), (eax));
                self.m.w32(esi.wrapping_add(0x4DEC), (eax));
                self.m.w32(esi.wrapping_add(0x4DF0), (eax));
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

    /// WA 0x569ce0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_569ce0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x569CE0, 0);
        let mut pc = 0x569CE0u32;
        loop {
            match pc {
            0x569CE0 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x569CE8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_56a010(&mut r) { self.gen_bt.push(0x569CE8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x569CE0, 0x569CE8);
                fl_a = (((self.m.r8(esp.wrapping_add(8)) as u32) & 1) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x569CF8; continue; }
                pc = 0x569CEF;
                continue;
            }
            0x569CEF => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x569CF5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x569CF5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x569CE0, 0x569CF5);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x569CF8;
                continue;
            }
            0x569CF8 => {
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

    /// display_init
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_569d00(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x569D00, 0);
        let mut pc = 0x569D00u32;
        loop {
            match pc {
            0x569D00 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60AB78; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x18));
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x20));
                self.m.w32(ebp.wrapping_add(0x3548), (eax));
                self.m.w32(ebp.wrapping_add(0x3558), (eax));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                self.m.w32(ebp.wrapping_add(0x3560), (eax));
                eax = ecx;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                self.m.w32(ebp.wrapping_add(0x3564), (eax));
                eax = self.m.r32(esp.wrapping_add(0x24));
                self.m.w32(ebp.wrapping_add(0x354C), (ecx));
                self.m.w32(ebp.wrapping_add(0x355C), (ecx));
                self.m.w32(ebp.wrapping_add(0x3578), (eax));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_add(0x3574), (ebx));
                self.m.w32(ebp.wrapping_add(0x3550), (ebx));
                self.m.w32(ebp.wrapping_add(0x3554), (ebx));
                self.m.w32(ebp.wrapping_add(0x3D98), (ebx));
                self.m.w32(ebp.wrapping_add(0x3D9C), (ebx));
                self.m.w32(ebp.wrapping_add(0x3DA0), (ebx));
                self.m.w32(ebp.wrapping_add(0x3DA4), (ebx));
                eax = 0;
                fl_a = 0; fl_b = 0;
                edi = ebp.wrapping_add(0x3DD4);
                ecx = 0x400;
                while ecx != 0 { self.m.w32(edi, eax); edi = edi.wrapping_add(4); ecx -= 1; }
                self.m.w32(ebp.wrapping_add(0x4DD4), (ebx));
                self.m.w32(ebp.wrapping_add(0x4DD8), (ebx));
                fl_a = (((self.m.r8(0x88E485) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a != fl_b { pc = 0x569DED; continue; }
                pc = 0x569DAD;
                continue;
            }
            0x569DAD => {
                edx = self.m.r32(ebp.wrapping_add(0x354C));
                ecx = self.m.r32(0x79D6D4);
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x18));
                esi = self.m.r32(0x8AC6E8);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(ebp.wrapping_add(0x3548));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x38);
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x569DD2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x569DD2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x569D00, 0x569DD2);
                fl_a = self.m.r32(eax); fl_b = esi;
                if fl_a == fl_b { pc = 0x569DED; continue; }
                pc = 0x569DD6;
                continue;
            }
            0x569DD6 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                ecx = self.m.r32(esp.wrapping_add(0x18));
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
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x569DED => {
                edi = ebp.wrapping_add(0x358D);
                eax = edi;
                ecx = 0x100;
                pc = 0x569E00;
                continue;
            }
            0x569E00 => {
                self.m.w8(eax.wrapping_add(3), ((ebx & 0xFF)) as u8);
                self.m.w8(eax, ((ebx & 0xFF)) as u8);
                self.m.w8(eax.wrapping_add(1), ((ebx & 0xFF)) as u8);
                self.m.w8(eax.wrapping_add(2), ((ebx & 0xFF)) as u8);
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                fl_a = ecx; fl_b = 1;
                ecx = ecx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x569E00; continue; }
                pc = 0x569E13;
                continue;
            }
            0x569E13 => {
                eax = (eax & !0xFF) | ((0xFF) & 0xFF);
                self.m.w8(ebp.wrapping_add(0x3989), ((eax & 0xFF)) as u8);
                self.m.w8(ebp.wrapping_add(0x398A), ((eax & 0xFF)) as u8);
                self.m.w8(ebp.wrapping_add(0x398B), ((eax & 0xFF)) as u8);
                fl_a = (((self.m.r8(0x88E485) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a != fl_b { pc = 0x569E39; continue; }
                pc = 0x569E2F;
                continue;
            }
            0x569E2F => {
                ecx = esp.wrapping_add(0x30);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x569E39);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a1110(&mut r) { self.gen_bt.push(0x569E39); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x569D00, 0x569E39);
                pc = 0x569E39;
                continue;
            }
            0x569E39 => {
                { let v = 0x4C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_add(0x3D90), (0x100));
                self.m.w32(ebp.wrapping_add(0x3D94), (0xFFFFFFFF));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x569E54);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x569E54); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x569D00, 0x569E54);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x2C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x569E62);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x569E62); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x569D00, 0x569E62);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = esi; fl_b = ebx;
                edi = 8;
                if fl_a == fl_b { pc = 0x569E98; continue; }
                pc = 0x569E6E;
                continue;
            }
            0x569E6E => {
                self.m.w32(esi.wrapping_add(0xC), (edi));
                self.m.w32(esi.wrapping_add(0x14), (ebx));
                self.m.w32(esi.wrapping_add(0x18), (ebx));
                self.m.w32(esi.wrapping_add(0x10), (ebx));
                self.m.w32(esi.wrapping_add(8), (ebx));
                self.m.w32(esi.wrapping_add(0x1C), (ebx));
                self.m.w32(esi.wrapping_add(0x20), (ebx));
                self.m.w32(esi.wrapping_add(0x24), (ebx));
                self.m.w32(esi.wrapping_add(0x28), (ebx));
                self.m.w32(esi.wrapping_add(4), (1));
                self.m.w32(esi, (0x664144));
                pc = 0x569E9A;
                continue;
            }
            0x569E98 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x569E9A;
                continue;
            }
            0x569E9A => {
                { let v = 0x4C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_add(0x3D9C), (esi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x569EA7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x569EA7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x569D00, 0x569EA7);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x2C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x569EB5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x569EB5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x569D00, 0x569EB5);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = esi; fl_b = ebx;
                if fl_a == fl_b { pc = 0x569EE6; continue; }
                pc = 0x569EBC;
                continue;
            }
            0x569EBC => {
                self.m.w32(esi.wrapping_add(0xC), (edi));
                self.m.w32(esi.wrapping_add(0x14), (ebx));
                self.m.w32(esi.wrapping_add(0x18), (ebx));
                self.m.w32(esi.wrapping_add(0x10), (ebx));
                self.m.w32(esi.wrapping_add(8), (ebx));
                self.m.w32(esi.wrapping_add(0x1C), (ebx));
                self.m.w32(esi.wrapping_add(0x20), (ebx));
                self.m.w32(esi.wrapping_add(0x24), (ebx));
                self.m.w32(esi.wrapping_add(0x28), (ebx));
                self.m.w32(esi.wrapping_add(4), (1));
                self.m.w32(esi, (0x664144));
                pc = 0x569EE8;
                continue;
            }
            0x569EE6 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x569EE8;
                continue;
            }
            0x569EE8 => {
                { let v = 0x4C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_add(0x3DA0), (esi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x569EF5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x569EF5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x569D00, 0x569EF5);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x2C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x569F03);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x569F03); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x569D00, 0x569F03);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x30), (esi));
                fl_a = esi; fl_b = ebx;
                self.m.w32(esp.wrapping_add(0x20), (ebx));
                if fl_a == fl_b { pc = 0x569F2B; continue; }
                pc = 0x569F12;
                continue;
            }
            0x569F12 => {
                ecx = edi;
                { let v = 0x80; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0x80;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x569F23);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6370(&mut r) { self.gen_bt.push(0x569F23); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x569D00, 0x569F23);
                self.m.w32(esi, (0x664144));
                pc = 0x569F2D;
                continue;
            }
            0x569F2B => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x569F2D;
                continue;
            }
            0x569F2D => {
                self.m.w32(esp.wrapping_add(0x20), (0xFFFFFFFF));
                self.m.w32(ebp.wrapping_add(0x3DA4), (esi));
                fl_a = (((self.m.r8(0x88E485) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a != fl_b { pc = 0x569F69; continue; }
                pc = 0x569F43;
                continue;
            }
            0x569F43 => {
                fl_a = self.m.r32(0x7A084C); fl_b = ebx;
                if fl_a != fl_b { pc = 0x569F69; continue; }
                pc = 0x569F4B;
                continue;
            }
            0x569F4B => {
                edx = self.m.r32(ebp.wrapping_add(0x354C));
                eax = self.m.r32(ebp.wrapping_add(0x3548));
                ecx = self.m.r32(ebp.wrapping_add(0x3578));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A584);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x569F69);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x569F69); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x569D00, 0x569F69);
                pc = 0x569F69;
                continue;
            }
            0x569F69 => {
                edx = self.m.r32(esp.wrapping_add(0x34));
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_add(0x3540), (1));
                self.m.w32(ebp.wrapping_add(0x24DF4), (edx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x569F84);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ab8(&mut r) { self.gen_bt.push(0x569F84); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x569D00, 0x569F84);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                fl_a = eax; fl_b = ebx;
                if fl_a == fl_b { pc = 0x569F95; continue; }
                pc = 0x569F8B;
                continue;
            }
            0x569F8B => {
                self.m.w32(eax, (0x66A2C4));
                esi = eax;
                pc = 0x569F97;
                continue;
            }
            0x569F95 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x569F97;
                continue;
            }
            0x569F97 => {
                ecx = self.m.r32(ebp.wrapping_add(0x24DFC));
                let addo = 0x24DF8;
                ebp = ebp.wrapping_add(0x24DF8);
                fl_a = ebp; fl_b = addo;
                fl_a = ecx; fl_b = ebx;
                self.m.w32(esp.wrapping_add(0x30), (esi));
                if fl_a != fl_b { pc = 0x569FAF; continue; }
                pc = 0x569FAB;
                continue;
            }
            0x569FAB => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x569FB7;
                continue;
            }
            0x569FAF => {
                edx = self.m.r32(ebp.wrapping_add(8));
                fl_a = edx; fl_b = ecx;
                edx = edx.wrapping_sub(ecx);
                fl_c = (((edx as i32) >> (2 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (2 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                pc = 0x569FB7;
                continue;
            }
            0x569FB7 => {
                fl_a = ecx; fl_b = ebx;
                if fl_a == fl_b { pc = 0x569FD4; continue; }
                pc = 0x569FBB;
                continue;
            }
            0x569FBB => {
                eax = self.m.r32(ebp.wrapping_add(0xC));
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                fl_c = (((eax as i32) >> (2 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (2 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = edx; fl_b = eax;
                if fl_a >= fl_b { pc = 0x569FD4; continue; }
                pc = 0x569FC7;
                continue;
            }
            0x569FC7 => {
                eax = self.m.r32(ebp.wrapping_add(8));
                self.m.w32(eax, (esi));
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                self.m.w32(ebp.wrapping_add(8), (eax));
                pc = 0x569FF3;
                continue;
            }
            0x569FD4 => {
                esi = self.m.r32(ebp.wrapping_add(8));
                fl_a = ecx; fl_b = esi;
                if fl_a <= fl_b { pc = 0x569FE0; continue; }
                pc = 0x569FDB;
                continue;
            }
            0x569FDB => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x569FE0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x569FE0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x569D00, 0x569FE0);
                pc = 0x569FE0;
                continue;
            }
            0x569FE0 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x38);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x1C);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x569FF3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_56cec0(&mut r) { self.gen_bt.push(0x569FF3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x569D00, 0x569FF3);
                pc = 0x569FF3;
                continue;
            }
            0x569FF3 => {
                ecx = self.m.r32(esp.wrapping_add(0x18));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x56a010 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_56a010(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x56A010, 0);
        let mut pc = 0x56A010u32;
        loop {
            match pc {
            0x56A010 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60A181; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esp; fl_b = 0xC;
                esp = esp.wrapping_sub(0xC);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                self.m.w32(esp.wrapping_add(0xC), (esi));
                self.m.w32(esi, (0x66A218));
                ebx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x1C), (3));
                fl_a = self.m.r32(esi.wrapping_add(0x3540)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x56A1ED; continue; }
                pc = 0x56A04C;
                continue;
            }
            0x56A04C => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56A054);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_56a280(&mut r) { self.gen_bt.push(0x56A054); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56A010, 0x56A054);
                edi = self.m.r32(esi.wrapping_add(0x4DD8));
                fl_a = edi; fl_b = ebx;
                if fl_a == fl_b { pc = 0x56A072; continue; }
                pc = 0x56A05E;
                continue;
            }
            0x56A05E => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56A063);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_569bc0(&mut r) { self.gen_bt.push(0x56A063); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56A010, 0x56A063);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56A069);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x56A069); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56A010, 0x56A069);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                self.m.w32(esi.wrapping_add(0x4DD8), (ebx));
                pc = 0x56A072;
                continue;
            }
            0x56A072 => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x56A080;
                continue;
            }
            0x56A080 => {
                ecx = self.m.r32(esi.wrapping_add(0x3580));
                fl_a = ecx; fl_b = ebx;
                if fl_a == fl_b { pc = 0x56A143; continue; }
                pc = 0x56A08E;
                continue;
            }
            0x56A08E => {
                eax = self.m.r32(esi.wrapping_add(0x3584));
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                fl_c = (((eax as i32) >> (2 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (2 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = edi; fl_b = eax;
                if fl_a >= fl_b { pc = 0x56A143; continue; }
                pc = 0x56A0A1;
                continue;
            }
            0x56A0A1 => {
                fl_a = ecx; fl_b = ebx;
                if fl_a == fl_b { pc = 0x56A0B4; continue; }
                pc = 0x56A0A5;
                continue;
            }
            0x56A0A5 => {
                eax = self.m.r32(esi.wrapping_add(0x3584));
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                fl_c = (((eax as i32) >> (2 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (2 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = edi; fl_b = eax;
                if fl_a < fl_b { pc = 0x56A0B9; continue; }
                pc = 0x56A0B4;
                continue;
            }
            0x56A0B4 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56A0B9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x56A0B9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56A010, 0x56A0B9);
                pc = 0x56A0B9;
                continue;
            }
            0x56A0B9 => {
                eax = self.m.r32(esi.wrapping_add(0x3580));
                fl_a = self.m.r32(eax.wrapping_add(edi.wrapping_mul(4))); fl_b = ebx;
                if fl_a == fl_b { pc = 0x56A13B; continue; }
                pc = 0x56A0C4;
                continue;
            }
            0x56A0C4 => {
                ecx = eax;
                fl_a = ecx; fl_b = ebx;
                if fl_a == fl_b { pc = 0x56A0D9; continue; }
                pc = 0x56A0CA;
                continue;
            }
            0x56A0CA => {
                eax = self.m.r32(esi.wrapping_add(0x3584));
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                fl_c = (((eax as i32) >> (2 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (2 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = edi; fl_b = eax;
                if fl_a < fl_b { pc = 0x56A0DE; continue; }
                pc = 0x56A0D9;
                continue;
            }
            0x56A0D9 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56A0DE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x56A0DE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56A010, 0x56A0DE);
                pc = 0x56A0DE;
                continue;
            }
            0x56A0DE => {
                ecx = self.m.r32(esi.wrapping_add(0x3580));
                eax = self.m.r32(ecx.wrapping_add(edi.wrapping_mul(4)));
                fl_a = self.m.r32(eax.wrapping_add(4)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x56A0F8; continue; }
                pc = 0x56A0EC;
                continue;
            }
            0x56A0EC => {
                edx = self.m.r32(0x7A0F1C);
                self.m.w32(esp.wrapping_add(0x10), (edx));
                pc = 0x56A108;
                continue;
            }
            0x56A0F8 => {
                eax = self.m.r32(eax.wrapping_add(4));
                ebp = self.m.r32(eax);
                ecx = eax;
                eax = self.m.r32(ebp.wrapping_add(0x18));
                edx = esp.wrapping_add(0x10);
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56A108);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56A108); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56A010, 0x56A108);
                pc = 0x56A108;
                continue;
            }
            0x56A108 => {
                ecx = self.m.r32(esi.wrapping_add(0x3580));
                fl_a = ecx; fl_b = ebx;
                if fl_a == fl_b { pc = 0x56A121; continue; }
                pc = 0x56A112;
                continue;
            }
            0x56A112 => {
                eax = self.m.r32(esi.wrapping_add(0x3584));
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                fl_c = (((eax as i32) >> (2 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (2 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = edi; fl_b = eax;
                if fl_a < fl_b { pc = 0x56A126; continue; }
                pc = 0x56A121;
                continue;
            }
            0x56A121 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56A126);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x56A126); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56A010, 0x56A126);
                pc = 0x56A126;
                continue;
            }
            0x56A126 => {
                ecx = self.m.r32(esi.wrapping_add(0x3580));
                ecx = self.m.r32(ecx.wrapping_add(edi.wrapping_mul(4)));
                fl_a = ecx; fl_b = ebx;
                if fl_a == fl_b { pc = 0x56A13B; continue; }
                pc = 0x56A133;
                continue;
            }
            0x56A133 => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56A13B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56A13B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56A010, 0x56A13B);
                pc = 0x56A13B;
                continue;
            }
            0x56A13B => {
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                pc = 0x56A080;
                continue;
            }
            0x56A143 => {
                ecx = self.m.r32(esi.wrapping_add(0x3DA4));
                fl_a = ecx; fl_b = ebx;
                if fl_a == fl_b { pc = 0x56A156; continue; }
                pc = 0x56A14D;
                continue;
            }
            0x56A14D => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56A156);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56A156); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56A010, 0x56A156);
                pc = 0x56A156;
                continue;
            }
            0x56A156 => {
                ecx = self.m.r32(esi.wrapping_add(0x3DA0));
                fl_a = ecx; fl_b = ebx;
                if fl_a == fl_b { pc = 0x56A169; continue; }
                pc = 0x56A160;
                continue;
            }
            0x56A160 => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56A169);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56A169); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56A010, 0x56A169);
                pc = 0x56A169;
                continue;
            }
            0x56A169 => {
                ecx = self.m.r32(esi.wrapping_add(0x3D9C));
                fl_a = ecx; fl_b = ebx;
                if fl_a == fl_b { pc = 0x56A17C; continue; }
                pc = 0x56A173;
                continue;
            }
            0x56A173 => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56A17C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56A17C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56A010, 0x56A17C);
                pc = 0x56A17C;
                continue;
            }
            0x56A17C => {
                edi = self.m.r32(esi.wrapping_add(0x24DFC));
                fl_a = edi; fl_b = self.m.r32(esi.wrapping_add(0x24E00));
                ebx = esi.wrapping_add(0x24DF8);
                if fl_a <= fl_b { pc = 0x56A195; continue; }
                pc = 0x56A190;
                continue;
            }
            0x56A190 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56A195);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x56A195); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56A010, 0x56A195);
                pc = 0x56A195;
                continue;
            }
            0x56A195 => {
                ebp = self.m.r32(ebx.wrapping_add(8));
                fl_a = self.m.r32(ebx.wrapping_add(4)); fl_b = ebp;
                if fl_a <= fl_b { pc = 0x56A1A2; continue; }
                pc = 0x56A19D;
                continue;
            }
            0x56A19D => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56A1A2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x56A1A2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56A010, 0x56A1A2);
                pc = 0x56A1A2;
                continue;
            }
            0x56A1A2 => {
                fl_a = ebx; fl_b = ebx;
                if fl_a == fl_b { pc = 0x56A1AB; continue; }
                pc = 0x56A1A6;
                continue;
            }
            0x56A1A6 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56A1AB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x56A1AB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56A010, 0x56A1AB);
                pc = 0x56A1AB;
                continue;
            }
            0x56A1AB => {
                fl_a = edi; fl_b = ebp;
                if fl_a == fl_b { pc = 0x56A1D6; continue; }
                pc = 0x56A1AF;
                continue;
            }
            0x56A1AF => {
                fl_a = edi; fl_b = self.m.r32(ebx.wrapping_add(8));
                if fl_a < fl_b { pc = 0x56A1B9; continue; }
                pc = 0x56A1B4;
                continue;
            }
            0x56A1B4 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56A1B9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x56A1B9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56A010, 0x56A1B9);
                pc = 0x56A1B9;
                continue;
            }
            0x56A1B9 => {
                ecx = self.m.r32(edi);
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x56A1C7; continue; }
                pc = 0x56A1BF;
                continue;
            }
            0x56A1BF => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56A1C7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56A1C7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56A010, 0x56A1C7);
                pc = 0x56A1C7;
                continue;
            }
            0x56A1C7 => {
                fl_a = edi; fl_b = self.m.r32(ebx.wrapping_add(8));
                if fl_a < fl_b { pc = 0x56A1D1; continue; }
                pc = 0x56A1CC;
                continue;
            }
            0x56A1CC => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56A1D1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x56A1D1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56A010, 0x56A1D1);
                pc = 0x56A1D1;
                continue;
            }
            0x56A1D1 => {
                let addo = 4;
                edi = edi.wrapping_add(4);
                fl_a = edi; fl_b = addo;
                pc = 0x56A195;
                continue;
            }
            0x56A1D6 => {
                ecx = self.m.r32(0x79D6D4);
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x1C));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x1C);
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56A1E9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56A1E9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56A010, 0x56A1E9);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = 0;
                fl_a = 0; fl_b = 0;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x56A1ED;
                continue;
            }
            0x56A1ED => {
                eax = self.m.r32(esi.wrapping_add(0x24DFC));
                fl_a = eax; fl_b = ebx;
                if fl_a == fl_b { pc = 0x56A200; continue; }
                pc = 0x56A1F7;
                continue;
            }
            0x56A1F7 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56A1FD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x56A1FD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56A010, 0x56A1FD);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x56A200;
                continue;
            }
            0x56A200 => {
                self.m.w32(esi.wrapping_add(0x24DFC), (ebx));
                self.m.w32(esi.wrapping_add(0x24E00), (ebx));
                self.m.w32(esi.wrapping_add(0x24E04), (ebx));
                fl_a = self.m.r32(esi.wrapping_add(0x3DAC)); fl_b = ebx;
                self.m.w32(esi.wrapping_add(0x3DA8), (0x6640EC));
                if fl_a != fl_b { pc = 0x56A233; continue; }
                pc = 0x56A224;
                continue;
            }
            0x56A224 => {
                eax = self.m.r32(esi.wrapping_add(0x3DB0));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56A230);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x56A230); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56A010, 0x56A230);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x56A233;
                continue;
            }
            0x56A233 => {
                eax = self.m.r32(esi.wrapping_add(0x3580));
                fl_a = eax; fl_b = ebx;
                if fl_a == fl_b { pc = 0x56A246; continue; }
                pc = 0x56A23D;
                continue;
            }
            0x56A23D => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56A243);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x56A243); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56A010, 0x56A243);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x56A246;
                continue;
            }
            0x56A246 => {
                ecx = esi;
                self.m.w32(esi.wrapping_add(0x3580), (ebx));
                self.m.w32(esi.wrapping_add(0x3584), (ebx));
                self.m.w32(esi.wrapping_add(0x3588), (ebx));
                self.m.w32(esp.wrapping_add(0x1C), (0xFFFFFFFF));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56A267);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_522f60(&mut r) { self.gen_bt.push(0x56A267); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56A010, 0x56A267);
                ecx = self.m.r32(esp.wrapping_add(0x14));
                esi = self.m.r32(esp);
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

    /// WA 0x56a280 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_56a280(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x56A280, 0);
        let mut pc = 0x56A280u32;
        loop {
            match pc {
            0x56A280 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(8));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = 1;
                let addo = 0x3DD8;
                ebx = ebx.wrapping_add(0x3DD8);
                fl_a = ebx; fl_b = addo;
                pc = 0x56A293;
                continue;
            }
            0x56A293 => {
                eax = ebp.wrapping_sub(1);
                fl_a = eax; fl_b = 0x3FE;
                if fl_a > fl_b { pc = 0x56A2D6; continue; }
                pc = 0x56A29D;
                continue;
            }
            0x56A29D => {
                edi = self.m.r32(ebx);
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x56A2D6; continue; }
                pc = 0x56A2A3;
                continue;
            }
            0x56A2A3 => {
                eax = self.m.r32(edi.wrapping_add(0x6C));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x56A2C7; continue; }
                pc = 0x56A2AA;
                continue;
            }
            0x56A2AA => {
                ecx = self.m.r32(eax.wrapping_sub(4));
                esi = eax.wrapping_sub(4);
                { let v = 0x5732E0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x14; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56A2BE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1f53(&mut r) { self.gen_bt.push(0x56A2BE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56A280, 0x56A2BE);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56A2C4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x56A2C4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56A280, 0x56A2C4);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x56A2C7;
                continue;
            }
            0x56A2C7 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56A2CD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x56A2CD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56A280, 0x56A2CD);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                self.m.w32(ebx, (0));
                pc = 0x56A2D6;
                continue;
            }
            0x56A2D6 => {
                let addo = 1;
                ebp = ebp.wrapping_add(1);
                fl_a = ebp; fl_b = addo;
                let addo = 4;
                ebx = ebx.wrapping_add(4);
                fl_a = ebx; fl_b = addo;
                fl_a = ebp; fl_b = 0x400;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x56A293; continue; }
                pc = 0x56A2E4;
                continue;
            }
            0x56A2E4 => {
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

    /// WA 0x56a2f0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_56a2f0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x56A2F0, 0);
        let mut pc = 0x56A2F0u32;
        loop {
            match pc {
            0x56A2F0 => {
                eax = self.m.r32(edi.wrapping_add(0x6C));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x56A316; continue; }
                pc = 0x56A2F7;
                continue;
            }
            0x56A2F7 => {
                ecx = self.m.r32(eax.wrapping_sub(4));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax.wrapping_sub(4);
                { let v = 0x5732E0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x14; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56A30C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1f53(&mut r) { self.gen_bt.push(0x56A30C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56A2F0, 0x56A30C);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56A312);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x56A312); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56A2F0, 0x56A312);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x56A316;
                continue;
            }
            0x56A316 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56A31C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x56A31C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56A2F0, 0x56A31C);
                let addo = 4;
                esp = esp.wrapping_add(4);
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

    /// WA 0x56a330 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_56a330(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x56A330, 0);
        let mut pc = 0x56A330u32;
        loop {
            match pc {
            0x56A330 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = self.m.r32(esi.wrapping_add(0x3D98)); fl_b = 0;
                if fl_a == fl_b { pc = 0x56A35F; continue; }
                pc = 0x56A33A;
                continue;
            }
            0x56A33A => {
                edx = self.m.r32(esi.wrapping_add(0x3D9C));
                ecx = self.m.r32(0x79D6D4);
                edx = self.m.r32(edx.wrapping_add(8));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x48));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(4);
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56A355);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56A355); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56A330, 0x56A355);
                self.m.w32(esi.wrapping_add(0x3D98), (0));
                pc = 0x56A35F;
                continue;
            }
            0x56A35F => {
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

    /// WA 0x56a370 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_56a370(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x56A370, 0);
        let mut pc = 0x56A370u32;
        loop {
            match pc {
            0x56A370 => {
                fl_a = esp; fl_b = 0x1C;
                esp = esp.wrapping_sub(0x1C);
                fl_a = self.m.r32(esi.wrapping_add(0x3D98)); fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a != fl_b { pc = 0x56A44D; continue; }
                pc = 0x56A382;
                continue;
            }
            0x56A382 => {
                ecx = self.m.r32(0x79D6D4);
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0xC));
                edx = esp.wrapping_add(0x18);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x14);
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56A398);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56A398); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56A370, 0x56A398);
                ecx = self.m.r32(0x79D6D4);
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x44));
                edx = esp.wrapping_add(8);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x10);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x1C);
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56A3B3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56A3B3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56A370, 0x56A3B3);
                eax = self.m.r32(esi.wrapping_add(0x3D9C));
                fl_a = self.m.r32(eax.wrapping_add(4)); fl_b = 0;
                edx = self.m.r32(esp.wrapping_add(8));
                edi = self.m.r32(esp.wrapping_add(0xC));
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                ebx = self.m.r32(esp.wrapping_add(0x18));
                if fl_a == fl_b { pc = 0x56A3EF; continue; }
                pc = 0x56A3CF;
                continue;
            }
            0x56A3CF => {
                self.m.w32(eax.wrapping_add(0x14), (ebx));
                self.m.w32(eax.wrapping_add(0x18), (ecx));
                self.m.w32(eax.wrapping_add(8), (edi));
                self.m.w32(eax.wrapping_add(0x10), (edx));
                self.m.w32(eax.wrapping_add(0x1C), (0));
                self.m.w32(eax.wrapping_add(0x20), (0));
                self.m.w32(eax.wrapping_add(0x24), (ebx));
                self.m.w32(eax.wrapping_add(0x28), (ecx));
                pc = 0x56A3EF;
                continue;
            }
            0x56A3EF => {
                ebx = self.m.r32(esi.wrapping_add(0x3550));
                fl_a = ebx & ebx; fl_b = 0;
                edi = self.m.r32(esi.wrapping_add(0x355C));
                edx = self.m.r32(esi.wrapping_add(0x3558));
                ecx = self.m.r32(esi.wrapping_add(0x3554));
                eax = self.m.r32(esi.wrapping_add(0x3D9C));
                self.m.w32(eax.wrapping_add(0x1C), (ebx));
                self.m.w32(eax.wrapping_add(0x20), (ecx));
                self.m.w32(eax.wrapping_add(0x24), (edx));
                self.m.w32(eax.wrapping_add(0x28), (edi));
                if (fl_a as i32) >= 0 { pc = 0x56A424; continue; }
                pc = 0x56A41D;
                continue;
            }
            0x56A41D => {
                self.m.w32(eax.wrapping_add(0x1C), (0));
                pc = 0x56A424;
                continue;
            }
            0x56A424 => {
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x56A42F; continue; }
                pc = 0x56A428;
                continue;
            }
            0x56A428 => {
                self.m.w32(eax.wrapping_add(0x20), (0));
                pc = 0x56A42F;
                continue;
            }
            0x56A42F => {
                ecx = self.m.r32(eax.wrapping_add(0x14));
                fl_a = edx; fl_b = ecx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x56A439; continue; }
                pc = 0x56A436;
                continue;
            }
            0x56A436 => {
                self.m.w32(eax.wrapping_add(0x24), (ecx));
                pc = 0x56A439;
                continue;
            }
            0x56A439 => {
                ecx = self.m.r32(eax.wrapping_add(0x18));
                fl_a = edi; fl_b = ecx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x56A443; continue; }
                pc = 0x56A440;
                continue;
            }
            0x56A440 => {
                self.m.w32(eax.wrapping_add(0x28), (ecx));
                pc = 0x56A443;
                continue;
            }
            0x56A443 => {
                self.m.w32(esi.wrapping_add(0x3D98), (1));
                pc = 0x56A44D;
                continue;
            }
            0x56A44D => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x1C;
                esp = esp.wrapping_add(0x1C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x56a460 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_56a460(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x56A460, 0);
        let mut pc = 0x56A460u32;
        loop {
            match pc {
            0x56A460 => {
                eax = self.m.r32(ecx.wrapping_add(0x3548));
                edx = self.m.r32(esp.wrapping_add(4));
                self.m.w32(edx, (eax));
                eax = self.m.r32(ecx.wrapping_add(0x354C));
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

    /// WA 0x56a480 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_56a480(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x56A480, 0);
        let mut pc = 0x56A480u32;
        loop {
            match pc {
            0x56A480 => {
                eax = self.m.r32(esp.wrapping_add(4));
                edx = eax.wrapping_sub(1);
                fl_a = edx; fl_b = 0x3FE;
                if fl_a > fl_b { pc = 0x56A4B5; continue; }
                pc = 0x56A48F;
                continue;
            }
            0x56A48F => {
                fl_a = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x1008)); fl_b = 0;
                if fl_a != fl_b { pc = 0x56A4AD; continue; }
                pc = 0x56A499;
                continue;
            }
            0x56A499 => {
                fl_a = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x2008)); fl_b = 0;
                if fl_a != fl_b { pc = 0x56A4AD; continue; }
                pc = 0x56A4A3;
                continue;
            }
            0x56A4A3 => {
                fl_a = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x3DD4)); fl_b = 0;
                if fl_a == fl_b { pc = 0x56A4B5; continue; }
                pc = 0x56A4AD;
                continue;
            }
            0x56A4AD => {
                eax = 1;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x56A4B5 => {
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

    /// WA 0x56a4c0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_56a4c0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x56A4C0, 0);
        let mut pc = 0x56A4C0u32;
        loop {
            match pc {
            0x56A4C0 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0xC));
                fl_a = ebx & 0x800000; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                if fl_a == 0 { pc = 0x56A4DA; continue; }
                pc = 0x56A4D0;
                continue;
            }
            0x56A4D0 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x56A4DA => {
                ecx = self.m.r32(esp.wrapping_add(0xC));
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x14));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56A4E8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56A4E8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56A4C0, 0x56A4E8);
                self.m.w32(esp.wrapping_add(0x10), (eax));
                eax = ebx.wrapping_sub(1);
                fl_a = eax; fl_b = 0x3FE;
                if fl_a > fl_b { pc = 0x56A56B; continue; }
                pc = 0x56A4F6;
                continue;
            }
            0x56A4F6 => {
                edx = self.m.r32(esi);
                eax = self.m.r32(edx.wrapping_add(0x80));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56A503);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56A503); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56A4C0, 0x56A503);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x56A4D0; continue; }
                pc = 0x56A507;
                continue;
            }
            0x56A507 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax.wrapping_add(0x70);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56A510);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53e910(&mut r) { self.gen_bt.push(0x56A510); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56A4C0, 0x56A510);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x56A52F; continue; }
                pc = 0x56A514;
                continue;
            }
            0x56A514 => {
                self.m.w32(eax.wrapping_add(0x58), (esi));
                self.m.w16(eax.wrapping_add(0x66), (0) as u16);
                self.m.w32(eax.wrapping_add(0x6C), (0));
                self.m.w32(eax.wrapping_add(0x54), (0));
                edi = eax;
                pc = 0x56A531;
                continue;
            }
            0x56A52F => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x56A531;
                continue;
            }
            0x56A531 => {
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                edx = self.m.r32(esp.wrapping_add(0x14));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56A544);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5733b0(&mut r) { self.gen_bt.push(0x56A544); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56A4C0, 0x56A544);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x56A559; continue; }
                pc = 0x56A548;
                continue;
            }
            0x56A548 => {
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x56A551; continue; }
                pc = 0x56A54C;
                continue;
            }
            0x56A54C => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56A551);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_56a2f0(&mut r) { self.gen_bt.push(0x56A551); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56A4C0, 0x56A551);
                pc = 0x56A551;
                continue;
            }
            0x56A551 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x56A559 => {
                self.m.w32(esi.wrapping_add(ebx.wrapping_mul(4)).wrapping_add(0x3DD4), (edi));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x56A56B => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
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

    /// WA 0x56a580 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_56a580(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x56A580, 0);
        let mut pc = 0x56A580u32;
        loop {
            match pc {
            0x56A580 => {
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                fl_a = self.m.r32(esi.wrapping_add(0x3D98)); fl_b = 0;
                if fl_a == fl_b { pc = 0x56A5B4; continue; }
                pc = 0x56A58F;
                continue;
            }
            0x56A58F => {
                edx = self.m.r32(esi.wrapping_add(0x3D9C));
                ecx = self.m.r32(0x79D6D4);
                edx = self.m.r32(edx.wrapping_add(8));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x48));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(8);
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56A5AA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56A5AA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56A580, 0x56A5AA);
                self.m.w32(esi.wrapping_add(0x3D98), (0));
                pc = 0x56A5B4;
                continue;
            }
            0x56A5B4 => {
                ecx = self.m.r32(0x79D6D4);
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x34));
                edx = esp.wrapping_add(8);
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56A5C5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56A5C5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56A580, 0x56A5C5);
                esi = self.m.r32(esp);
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

    /// WA 0x56a5d0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_56a5d0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x56A5D0, 0);
        let mut pc = 0x56A5D0u32;
        loop {
            match pc {
            0x56A5D0 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0x10));
                esi = ecx;
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x14));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56A5E1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56A5E1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56A5D0, 0x56A5E1);
                fl_a = eax & eax; fl_b = 0;
                ebx = self.m.r32(esp.wrapping_add(0x14));
                if fl_a == 0 { pc = 0x56A5F4; continue; }
                pc = 0x56A5E9;
                continue;
            }
            0x56A5E9 => {
                edx = self.m.r32(esi);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(0x60));
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56A5F4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56A5F4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56A5D0, 0x56A5F4);
                pc = 0x56A5F4;
                continue;
            }
            0x56A5F4 => {
                fl_a = ebx & ebx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x56A603; continue; }
                pc = 0x56A5F8;
                continue;
            }
            0x56A5F8 => {
                self.m.w32(esi.wrapping_add(edi.wrapping_mul(4)).wrapping_add(0x3530), (0));
                pc = 0x56A603;
                continue;
            }
            0x56A603 => {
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

    /// WA 0x56a610 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_56a610(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x56A610, 0);
        let mut pc = 0x56A610u32;
        loop {
            match pc {
            0x56A610 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(8));
                fl_a = (((self.m.r16(eax.wrapping_add(0x606)) as u32)) & 0xFFFF); fl_b = ((0) & 0xFFFF);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                self.m.w16(eax.wrapping_add(0x70A), (0) as u16);
                if (fl_a as u16 as i16) <= (fl_b as u16 as i16) { pc = 0x56A6F4; continue; }
                pc = 0x56A62F;
                continue;
            }
            0x56A62F => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = (((self.m.r16(eax.wrapping_add(2)) as u32) as u16 as i16 as i32) as u32);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = (((self.m.r16(eax) as u32) as u16 as i16 as i32) as u32);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = (self.m.r8(eax.wrapping_add(0x608)) as u32);
                self.m.w32(esp.wrapping_add(0x10), (ebx));
                self.m.w16(eax.wrapping_add(0x70A), (1) as u16);
                ebx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x56A64F;
                continue;
            }
            0x56A64F => {
                ecx = edi.wrapping_mul(4);
                edx = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(4));
                self.m.w8(ecx.wrapping_add(esi.wrapping_mul(1)).wrapping_add(0x358D), ((edx & 0xFF)) as u8);
                self.m.w32(esp.wrapping_add(0x18), (edx));
                edx = (edx & !0xFF) | (((self.m.r8(esp.wrapping_add(0x1A)) as u32)) & 0xFF);
                self.m.w8(esi.wrapping_add(edi.wrapping_mul(4)).wrapping_add(0x3590), ((ebx & 0xFF)) as u8);
                self.m.w8(ecx.wrapping_add(esi.wrapping_mul(1)).wrapping_add(0x358E), (((edx >> 8) & 0xFF)) as u8);
                self.m.w8(ecx.wrapping_add(esi.wrapping_mul(1)).wrapping_add(0x358F), ((edx & 0xFF)) as u8);
                ecx = (self.m.r16(eax.wrapping_add(0x70A)) as u32);
                fl_a = (((ecx & 0xFFFF)) & 0xFFFF); fl_b = (((self.m.r16(eax.wrapping_add(0x606)) as u32)) & 0xFFFF);
                if (fl_a as u16 as i16) >= (fl_b as u16 as i16) { pc = 0x56A6A5; continue; }
                pc = 0x56A68E;
                continue;
            }
            0x56A68E => {
                edx = (((ecx & 0xFFFF) as u16 as i16 as i32) as u32);
                edi = (self.m.r8(edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x608)) as u32);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                self.m.w16(eax.wrapping_add(0x70A), ((ecx & 0xFFFF)) as u16);
                pc = 0x56A64F;
                continue;
            }
            0x56A6A5 => {
                fl_a = self.m.r32(esi.wrapping_add(0x3D90)); fl_b = ebp;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x56A6B3; continue; }
                pc = 0x56A6AD;
                continue;
            }
            0x56A6AD => {
                self.m.w32(esi.wrapping_add(0x3D90), (ebp));
                pc = 0x56A6B3;
                continue;
            }
            0x56A6B3 => {
                eax = self.m.r32(esp.wrapping_add(0x10));
                fl_a = self.m.r32(esi.wrapping_add(0x3D94)); fl_b = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x56A6C5; continue; }
                pc = 0x56A6BF;
                continue;
            }
            0x56A6BF => {
                self.m.w32(esi.wrapping_add(0x3D94), (eax));
                pc = 0x56A6C5;
                continue;
            }
            0x56A6C5 => {
                fl_a = self.m.r32(esp.wrapping_add(0x1C)); fl_b = ebx;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a == fl_b { pc = 0x56A6F4; continue; }
                pc = 0x56A6CE;
                continue;
            }
            0x56A6CE => {
                edx = self.m.r32(esi.wrapping_add(0x3D94));
                eax = self.m.r32(esi.wrapping_add(0x3D90));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56A6E0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_56cd20(&mut r) { self.gen_bt.push(0x56A6E0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56A610, 0x56A6E0);
                self.m.w32(esi.wrapping_add(0x3D90), (0x100));
                self.m.w32(esi.wrapping_add(0x3D94), (0xFFFFFFFF));
                pc = 0x56A6F4;
                continue;
            }
            0x56A6F4 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

    /// WA 0x56a700 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_56a700(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x56A700, 0);
        let mut pc = 0x56A700u32;
        loop {
            match pc {
            0x56A700 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                fl_a = esp; fl_b = 0x24;
                esp = esp.wrapping_sub(0x24);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                eax = self.m.r32(esi.wrapping_add(0x3550));
                ecx = self.m.r32(esi.wrapping_add(0x3554));
                ebx = self.m.r32(esi.wrapping_add(0x355C));
                self.m.w32(esp.wrapping_add(0xC), (eax));
                eax = self.m.r32(ebp.wrapping_add(8));
                self.m.w32(esp.wrapping_add(0x10), (ecx));
                ecx = eax.wrapping_add(edx.wrapping_mul(1));
                edx = self.m.r32(ebp.wrapping_add(0x10));
                self.m.w32(esp.wrapping_add(0x24), (ecx));
                ecx = self.m.r32(ebp.wrapping_add(0xC));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esi.wrapping_add(0x3558));
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                fl_a = eax; fl_b = edi;
                self.m.w32(esp.wrapping_add(0x2C), (ecx));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x56A7C4; continue; }
                pc = 0x56A748;
                continue;
            }
            0x56A748 => {
                edx = self.m.r32(esp.wrapping_add(0x10));
                fl_a = self.m.r32(esp.wrapping_add(0x28)); fl_b = edx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x56A7C4; continue; }
                pc = 0x56A752;
                continue;
            }
            0x56A752 => {
                fl_a = self.m.r32(ebp.wrapping_add(0xC)); fl_b = ebx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x56A7C4; continue; }
                pc = 0x56A757;
                continue;
            }
            0x56A757 => {
                edx = self.m.r32(esp.wrapping_add(0x14));
                fl_a = ecx; fl_b = edx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x56A7C4; continue; }
                pc = 0x56A75F;
                continue;
            }
            0x56A75F => {
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x10));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x56A769; continue; }
                pc = 0x56A765;
                continue;
            }
            0x56A765 => {
                self.m.w32(esp.wrapping_add(0x10), (eax));
                pc = 0x56A769;
                continue;
            }
            0x56A769 => {
                eax = self.m.r32(esp.wrapping_add(0x28));
                fl_a = eax; fl_b = edi;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x56A773; continue; }
                pc = 0x56A771;
                continue;
            }
            0x56A771 => {
                edi = eax;
                pc = 0x56A773;
                continue;
            }
            0x56A773 => {
                eax = self.m.r32(ebp.wrapping_add(0xC));
                fl_a = eax; fl_b = edx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x56A780; continue; }
                pc = 0x56A77A;
                continue;
            }
            0x56A77A => {
                self.m.w32(esp.wrapping_add(0x14), (eax));
                edx = eax;
                pc = 0x56A780;
                continue;
            }
            0x56A780 => {
                fl_a = ecx; fl_b = ebx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x56A786; continue; }
                pc = 0x56A784;
                continue;
            }
            0x56A784 => {
                ebx = ecx;
                pc = 0x56A786;
                continue;
            }
            0x56A786 => {
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = edi;
                if fl_a == fl_b { pc = 0x56A7C4; continue; }
                pc = 0x56A78C;
                continue;
            }
            0x56A78C => {
                fl_a = edx; fl_b = ebx;
                if fl_a == fl_b { pc = 0x56A7C4; continue; }
                pc = 0x56A790;
                continue;
            }
            0x56A790 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56A795);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_56a330(&mut r) { self.gen_bt.push(0x56A795); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56A700, 0x56A795);
                eax = self.m.r32(ebp.wrapping_add(0x18));
                ecx = self.m.r32(esp.wrapping_add(0x10));
                esi = self.m.r32(ebp.wrapping_add(0x14));
                eax = eax | 1;
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x18));
                fl_a = ebx; fl_b = eax;
                ebx = ebx.wrapping_sub(eax);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = edi; fl_b = ecx;
                edi = edi.wrapping_sub(ecx);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = eax;
                fl_a = edx; fl_b = self.m.r32(ebp.wrapping_add(0xC));
                edx = edx.wrapping_sub(self.m.r32(ebp.wrapping_add(0xC)));
                edi = esp.wrapping_add(0x18);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx;
                fl_a = edx; fl_b = self.m.r32(ebp.wrapping_add(8));
                edx = edx.wrapping_sub(self.m.r32(ebp.wrapping_add(8)));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56A7C4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_403c60(&mut r) { self.gen_bt.push(0x56A7C4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56A700, 0x56A7C4);
                pc = 0x56A7C4;
                continue;
            }
            0x56A7C4 => {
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

    /// WA 0x56a7d0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_56a7d0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x56A7D0, 0);
        let mut pc = 0x56A7D0u32;
        loop {
            match pc {
            0x56A7D0 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(ebp.wrapping_add(8));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                eax = self.m.r32(ebx.wrapping_add(0x3550));
                fl_a = esi; fl_b = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x56A7ED; continue; }
                pc = 0x56A7E7;
                continue;
            }
            0x56A7E7 => {
                let addo = edi;
                esi = esi.wrapping_add(edi);
                fl_a = esi; fl_b = addo;
                fl_a = esi; fl_b = eax;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x56A7E7; continue; }
                pc = 0x56A7ED;
                continue;
            }
            0x56A7ED => {
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x56A7F6; continue; }
                pc = 0x56A7EF;
                continue;
            }
            0x56A7EF => {
                pc = 0x56A7F0;
                continue;
            }
            0x56A7F0 => {
                fl_a = esi; fl_b = edi;
                esi = esi.wrapping_sub(edi);
                fl_a = esi; fl_b = eax;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x56A7F0; continue; }
                pc = 0x56A7F6;
                continue;
            }
            0x56A7F6 => {
                fl_a = esi; fl_b = self.m.r32(ebx.wrapping_add(0x3558));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x56A822; continue; }
                pc = 0x56A7FE;
                continue;
            }
            0x56A7FE => {
                pc = 0x56A800;
                continue;
            }
            0x56A800 => {
                eax = self.m.r32(ebp.wrapping_add(0x14));
                ecx = self.m.r32(ebp.wrapping_add(0x10));
                edx = self.m.r32(ebp.wrapping_add(0xC));
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edi;
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56A818);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_56a700(&mut r) { self.gen_bt.push(0x56A818); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56A7D0, 0x56A818);
                let addo = edi;
                esi = esi.wrapping_add(edi);
                fl_a = esi; fl_b = addo;
                fl_a = esi; fl_b = self.m.r32(ebx.wrapping_add(0x3558));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x56A800; continue; }
                pc = 0x56A822;
                continue;
            }
            0x56A822 => {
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

    /// WA 0x56a830 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_56a830(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x56A830, 0);
        let mut pc = 0x56A830u32;
        loop {
            match pc {
            0x56A830 => {
                fl_a = esp; fl_b = 0x338;
                esp = esp.wrapping_sub(0x338);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x300; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x4C);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56A84B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x56A84B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56A830, 0x56A84B);
                ebp = self.m.r32(esp.wrapping_add(0x358));
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = ebp.wrapping_add(0x4DF4);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56A865);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x56A865); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56A830, 0x56A865);
                let addo = 0x18;
                esp = esp.wrapping_add(0x18);
                fl_a = esp; fl_b = addo;
                edi = 1;
                pc = 0x56A86D;
                continue;
            }
            0x56A86D => {
                edx = self.m.r32(ebp);
                eax = self.m.r32(edx.wrapping_add(0x14));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56A878);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56A878); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56A830, 0x56A878);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x56A8E8; continue; }
                pc = 0x56A87C;
                continue;
            }
            0x56A87C => {
                esi = (self.m.r16(eax.wrapping_add(0x606)) as u32);
                fl_a = (((esi & 0xFFFF) & (esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                self.m.w16(eax.wrapping_add(0x70A), (0) as u16);
                if (fl_a as u16 as i16) <= 0 { pc = 0x56A8E8; continue; }
                pc = 0x56A891;
                continue;
            }
            0x56A891 => {
                ecx = (self.m.r8(eax.wrapping_add(0x608)) as u32);
                self.m.w16(eax.wrapping_add(0x70A), (1) as u16);
                pc = 0x56A8A1;
                continue;
            }
            0x56A8A1 => {
                edx = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(4));
                self.m.w32(esp.wrapping_add(0x20), (edx));
                edx = (edx & 0xFF);
                ecx = ecx.wrapping_add(ecx.wrapping_mul(2));
                self.m.w8(esp.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x48), ((edx & 0xFF)) as u8);
                edx = (self.m.r8(esp.wrapping_add(0x21)) as u32);
                self.m.w8(esp.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x49), ((edx & 0xFF)) as u8);
                edx = (self.m.r8(esp.wrapping_add(0x22)) as u32);
                self.m.w8(esp.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x4A), ((edx & 0xFF)) as u8);
                edx = (self.m.r16(eax.wrapping_add(0x70A)) as u32);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = (((esi & 0xFFFF)) & 0xFFFF);
                if (fl_a as u16 as i16) >= (fl_b as u16 as i16) { pc = 0x56A8E8; continue; }
                pc = 0x56A8D1;
                continue;
            }
            0x56A8D1 => {
                ecx = (((edx & 0xFFFF) as u16 as i16 as i32) as u32);
                ecx = (self.m.r8(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x608)) as u32);
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                self.m.w16(eax.wrapping_add(0x70A), ((edx & 0xFFFF)) as u16);
                pc = 0x56A8A1;
                continue;
            }
            0x56A8E8 => {
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = edi; fl_b = 4;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x56A86D; continue; }
                pc = 0x56A8F4;
                continue;
            }
            0x56A8F4 => {
                eax = esp.wrapping_add(0x49);
                self.m.w32(esp.wrapping_add(0x24), (ebx));
                self.m.w32(esp.wrapping_add(0x28), (eax));
                self.m.w32(esp.wrapping_add(0x34), (0x100));
                pc = 0x56A914;
                continue;
            }
            0x56A910 => {
                eax = self.m.r32(esp.wrapping_add(0x28));
                pc = 0x56A914;
                continue;
            }
            0x56A914 => {
                ecx = (self.m.r8(eax.wrapping_sub(1)) as u32);
                edx = (self.m.r8(eax) as u32);
                eax = (self.m.r8(eax.wrapping_add(1)) as u32);
                self.m.w32(esp.wrapping_add(0x44), (ecx));
                ecx = self.m.r32(esp.wrapping_add(0x24));
                esi = esp.wrapping_add(0x49);
                self.m.w32(esp.wrapping_add(0x40), (edx));
                self.m.w32(esp.wrapping_add(0x2C), (eax));
                self.m.w32(esp.wrapping_add(0x30), (esi));
                self.m.w32(esp.wrapping_add(0x3C), (ecx));
                self.m.w32(esp.wrapping_add(0x38), (0x100));
                pc = 0x56A954;
                continue;
            }
            0x56A950 => {
                esi = self.m.r32(esp.wrapping_add(0x30));
                pc = 0x56A954;
                continue;
            }
            0x56A954 => {
                edx = (self.m.r8(esi.wrapping_sub(1)) as u32);
                eax = self.m.r32(esp.wrapping_add(0x44));
                ecx = edx.wrapping_add(eax.wrapping_mul(1));
                fl_a = ecx; fl_b = 0xFF;
                if fl_a > fl_b { pc = 0x56A96B; continue; }
                pc = 0x56A967;
                continue;
            }
            0x56A967 => {
                eax = ecx;
                pc = 0x56A97A;
                continue;
            }
            0x56A96B => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx & ecx; fl_b = 0;
                eax = (eax & !0xFF) | ((((fl_a as i32) < 0) as u32) & 0xFF);
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                eax = eax & 0xFF;
                fl_a = eax; fl_b = 0;
                pc = 0x56A97A;
                continue;
            }
            0x56A97A => {
                ecx = (self.m.r8(esi) as u32);
                edx = (edx & !0xFF) | (((eax & 0xFF)) & 0xFF);
                eax = self.m.r32(esp.wrapping_add(0x40));
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = 0xFF;
                self.m.w8(esp.wrapping_add(0x18), ((edx & 0xFF)) as u8);
                if fl_a > fl_b { pc = 0x56A995; continue; }
                pc = 0x56A991;
                continue;
            }
            0x56A991 => {
                eax = ecx;
                pc = 0x56A9A4;
                continue;
            }
            0x56A995 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx & ecx; fl_b = 0;
                eax = (eax & !0xFF) | ((((fl_a as i32) < 0) as u32) & 0xFF);
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                eax = eax & 0xFF;
                fl_a = eax; fl_b = 0;
                pc = 0x56A9A4;
                continue;
            }
            0x56A9A4 => {
                ecx = (self.m.r8(esi.wrapping_add(1)) as u32);
                ebx = (ebx & !0xFF) | (((eax & 0xFF)) & 0xFF);
                eax = self.m.r32(esp.wrapping_add(0x2C));
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = 0xFF;
                self.m.w8(esp.wrapping_add(0x19), ((ebx & 0xFF)) as u8);
                if fl_a > fl_b { pc = 0x56A9C0; continue; }
                pc = 0x56A9BC;
                continue;
            }
            0x56A9BC => {
                eax = ecx;
                pc = 0x56A9CF;
                continue;
            }
            0x56A9C0 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx & ecx; fl_b = 0;
                eax = (eax & !0xFF) | ((((fl_a as i32) < 0) as u32) & 0xFF);
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                eax = eax & 0xFF;
                fl_a = eax; fl_b = 0;
                pc = 0x56A9CF;
                continue;
            }
            0x56A9CF => {
                ecx = (edx & 0xFF);
                self.m.w32(esp.wrapping_add(0x1C), (ecx));
                self.m.w8(esp.wrapping_add(0x1A), ((eax & 0xFF)) as u8);
                esi = 0x989680;
                self.m.w32(esp.wrapping_add(0x10), (0));
                ebp = (eax & 0xFF);
                ebx = (ebx & 0xFF);
                self.m.w32(esp.wrapping_add(0x14), (3));
                ecx = esp.wrapping_add(0x4C);
                pc = 0x56A9F9;
                continue;
            }
            0x56A9F9 => {
                eax = (self.m.r8(ecx.wrapping_sub(1)) as u32);
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x1C));
                eax = eax.wrapping_sub(self.m.r32(esp.wrapping_add(0x1C)));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edi = eax.wrapping_add(eax.wrapping_mul(2));
                eax = (self.m.r8(ecx.wrapping_add(1)) as u32);
                fl_a = eax; fl_b = ebp;
                eax = eax.wrapping_sub(ebp);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edi = edi.wrapping_add(eax.wrapping_mul(2));
                eax = (self.m.r8(ecx) as u32);
                fl_a = eax; fl_b = ebx;
                eax = eax.wrapping_sub(ebx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = eax.wrapping_add(eax.wrapping_mul(4));
                let addo = edx;
                edi = edi.wrapping_add(edx);
                fl_a = edi; fl_b = addo;
                fl_a = edi; fl_b = esi;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x56AA37; continue; }
                pc = 0x56AA2A;
                continue;
            }
            0x56AA2A => {
                eax = self.m.r32(esp.wrapping_add(0x14));
                let addo = 0xFFFFFFFE;
                eax = eax.wrapping_add(0xFFFFFFFE);
                fl_a = eax; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x10), (eax));
                esi = edi;
                pc = 0x56AA37;
                continue;
            }
            0x56AA37 => {
                eax = (self.m.r8(ecx.wrapping_add(2)) as u32);
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x1C));
                eax = eax.wrapping_sub(self.m.r32(esp.wrapping_add(0x1C)));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edi = eax.wrapping_add(eax.wrapping_mul(2));
                eax = (self.m.r8(ecx.wrapping_add(3)) as u32);
                fl_a = eax; fl_b = ebx;
                eax = eax.wrapping_sub(ebx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = eax.wrapping_add(eax.wrapping_mul(4));
                eax = (self.m.r8(ecx.wrapping_add(4)) as u32);
                fl_a = eax; fl_b = ebp;
                eax = eax.wrapping_sub(ebp);
                let addo = edx;
                edi = edi.wrapping_add(edx);
                fl_a = edi; fl_b = addo;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                eax = edi.wrapping_add(eax.wrapping_mul(2));
                fl_a = eax; fl_b = esi;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x56AA76; continue; }
                pc = 0x56AA69;
                continue;
            }
            0x56AA69 => {
                edx = self.m.r32(esp.wrapping_add(0x14));
                let addo = 0xFFFFFFFF;
                edx = edx.wrapping_add(0xFFFFFFFF);
                fl_a = edx; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x10), (edx));
                esi = eax;
                pc = 0x56AA76;
                continue;
            }
            0x56AA76 => {
                eax = (self.m.r8(ecx.wrapping_add(5)) as u32);
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x1C));
                eax = eax.wrapping_sub(self.m.r32(esp.wrapping_add(0x1C)));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edi = eax.wrapping_add(eax.wrapping_mul(2));
                eax = (self.m.r8(ecx.wrapping_add(6)) as u32);
                fl_a = eax; fl_b = ebx;
                eax = eax.wrapping_sub(ebx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                eax = eax.wrapping_add(eax.wrapping_mul(4));
                let addo = eax;
                edi = edi.wrapping_add(eax);
                fl_a = edi; fl_b = addo;
                eax = (self.m.r8(ecx.wrapping_add(7)) as u32);
                fl_a = eax; fl_b = ebp;
                eax = eax.wrapping_sub(ebp);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                eax = edi.wrapping_add(eax.wrapping_mul(2));
                fl_a = eax; fl_b = esi;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x56AAB2; continue; }
                pc = 0x56AAA8;
                continue;
            }
            0x56AAA8 => {
                edx = self.m.r32(esp.wrapping_add(0x14));
                self.m.w32(esp.wrapping_add(0x10), (edx));
                esi = eax;
                pc = 0x56AAB2;
                continue;
            }
            0x56AAB2 => {
                eax = (self.m.r8(ecx.wrapping_add(8)) as u32);
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x1C));
                eax = eax.wrapping_sub(self.m.r32(esp.wrapping_add(0x1C)));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edi = eax.wrapping_add(eax.wrapping_mul(2));
                eax = (self.m.r8(ecx.wrapping_add(9)) as u32);
                fl_a = eax; fl_b = ebx;
                eax = eax.wrapping_sub(ebx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                eax = eax.wrapping_add(eax.wrapping_mul(4));
                let addo = eax;
                edi = edi.wrapping_add(eax);
                fl_a = edi; fl_b = addo;
                eax = (self.m.r8(ecx.wrapping_add(0xA)) as u32);
                fl_a = eax; fl_b = ebp;
                eax = eax.wrapping_sub(ebp);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                eax = edi.wrapping_add(eax.wrapping_mul(2));
                fl_a = eax; fl_b = esi;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x56AAF1; continue; }
                pc = 0x56AAE4;
                continue;
            }
            0x56AAE4 => {
                edx = self.m.r32(esp.wrapping_add(0x14));
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x10), (edx));
                esi = eax;
                pc = 0x56AAF1;
                continue;
            }
            0x56AAF1 => {
                eax = (self.m.r8(ecx.wrapping_add(0xB)) as u32);
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x1C));
                eax = eax.wrapping_sub(self.m.r32(esp.wrapping_add(0x1C)));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edi = eax.wrapping_add(eax.wrapping_mul(2));
                eax = (self.m.r8(ecx.wrapping_add(0xC)) as u32);
                fl_a = eax; fl_b = ebx;
                eax = eax.wrapping_sub(ebx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                eax = eax.wrapping_add(eax.wrapping_mul(4));
                let addo = eax;
                edi = edi.wrapping_add(eax);
                fl_a = edi; fl_b = addo;
                eax = (self.m.r8(ecx.wrapping_add(0xD)) as u32);
                fl_a = eax; fl_b = ebp;
                eax = eax.wrapping_sub(ebp);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                eax = edi.wrapping_add(eax.wrapping_mul(2));
                fl_a = eax; fl_b = esi;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x56AB30; continue; }
                pc = 0x56AB23;
                continue;
            }
            0x56AB23 => {
                edx = self.m.r32(esp.wrapping_add(0x14));
                let addo = 2;
                edx = edx.wrapping_add(2);
                fl_a = edx; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x10), (edx));
                esi = eax;
                pc = 0x56AB30;
                continue;
            }
            0x56AB30 => {
                eax = self.m.r32(esp.wrapping_add(0x14));
                let addo = 5;
                eax = eax.wrapping_add(5);
                fl_a = eax; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x14), (eax));
                let addo = 0xFFFFFFFE;
                eax = eax.wrapping_add(0xFFFFFFFE);
                fl_a = eax; fl_b = addo;
                let addo = 0xF;
                ecx = ecx.wrapping_add(0xF);
                fl_a = ecx; fl_b = addo;
                fl_a = eax; fl_b = 0x100;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x56A9F9; continue; }
                pc = 0x56AB4C;
                continue;
            }
            0x56AB4C => {
                eax = self.m.r32(esp.wrapping_add(0x3C));
                ecx = (ecx & !0xFF) | (((self.m.r8(esp.wrapping_add(0x10)) as u32)) & 0xFF);
                let addo = 3;
                { let v = (self.m.r32(esp.wrapping_add(0x30)).wrapping_add(3)); self.m.w32(esp.wrapping_add(0x30), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x30)); fl_b = addo;
                self.m.w8(eax, ((ecx & 0xFF)) as u8);
                let addo = 0x100;
                eax = eax.wrapping_add(0x100);
                fl_a = eax; fl_b = addo;
                fl_a = self.m.r32(esp.wrapping_add(0x38)); fl_b = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x38)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(0x38), v); }
                self.m.w32(esp.wrapping_add(0x3C), (eax));
                if fl_a != fl_b { pc = 0x56A950; continue; }
                pc = 0x56AB6F;
                continue;
            }
            0x56AB6F => {
                let addo = 3;
                { let v = (self.m.r32(esp.wrapping_add(0x28)).wrapping_add(3)); self.m.w32(esp.wrapping_add(0x28), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x28)); fl_b = addo;
                eax = 1;
                let addo = eax;
                { let v = (self.m.r32(esp.wrapping_add(0x24)).wrapping_add(eax)); self.m.w32(esp.wrapping_add(0x24), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x24)); fl_b = addo;
                fl_a = self.m.r32(esp.wrapping_add(0x34)); fl_b = eax;
                { let v = (self.m.r32(esp.wrapping_add(0x34)).wrapping_sub(eax)); self.m.w32(esp.wrapping_add(0x34), v); }
                if fl_a != fl_b { pc = 0x56A910; continue; }
                pc = 0x56AB87;
                continue;
            }
            0x56AB87 => {
                ebp = eax;
                eax = self.m.r32(esp.wrapping_add(0x34C));
                fl_a = self.m.r32(eax.wrapping_add(0x24DF4)); fl_b = ebp;
                self.m.w32(esp.wrapping_add(0x1C), (3));
                if fl_a != fl_b { pc = 0x56ABA4; continue; }
                pc = 0x56ABA0;
                continue;
            }
            0x56ABA0 => {
                self.m.w32(esp.wrapping_add(0x1C), (ebp));
                pc = 0x56ABA4;
                continue;
            }
            0x56ABA4 => {
                let addo = 0x14DF4;
                eax = eax.wrapping_add(0x14DF4);
                fl_a = eax; fl_b = addo;
                ebx = esp.wrapping_add(0x48);
                self.m.w32(esp.wrapping_add(0x28), (eax));
                self.m.w32(esp.wrapping_add(0x24), (ebx));
                self.m.w32(esp.wrapping_add(0x30), (0x100));
                pc = 0x56ABBD;
                continue;
            }
            0x56ABBD => {
                edx = self.m.r32(esp.wrapping_add(0x28));
                edi = esp.wrapping_add(0x48);
                self.m.w32(esp.wrapping_add(0x34), (edi));
                self.m.w32(esp.wrapping_add(0x38), (edx));
                self.m.w32(esp.wrapping_add(0x3C), (0x100));
                pc = 0x56ABD5;
                continue;
            }
            0x56ABD5 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x56ABE0;
                continue;
            }
            0x56ABE0 => {
                eax = (self.m.r8(ebx.wrapping_add(esi.wrapping_mul(1))) as u32);
                ecx = (self.m.r8(edi.wrapping_add(esi.wrapping_mul(1))) as u32);
                edx = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x6A6B00));
                let addo = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x6A6B00));
                edx = edx.wrapping_add(self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x6A6B00)));
                fl_a = edx; fl_b = addo;
                { let v = 0xFFFFFFE0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = edx & edx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x30), (edx));
                { let v = (self.m.r32(esp.wrapping_add(0x30)) as i32 as f64); self.fpu.push(v); }
                if (fl_a as i32) >= 0 { pc = 0x56AC0A; continue; }
                pc = 0x56AC04;
                continue;
            }
            0x56AC04 => {
                { let v = self.fpu[self.fpu.len() - 1 - 0] + ({ let a = 0x6796F8; f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); let n = self.fpu.len(); self.fpu[n - 1] = v; }
                pc = 0x56AC0A;
                continue;
            }
            0x56AC0A => {
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                { let v = (self.fpu[self.fpu.len() - 1 - 0]).to_bits(); let a = esp; self.m.w32(a, v as u32); self.m.w32(a.wrapping_add(4), (v >> 32) as u32); }
                self.fpu.pop();
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56AC15);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d7b5d(&mut r) { self.gen_bt.push(0x56AC15); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56A830, 0x56AC15);
                { let v = ({ let a = 0x6796F0; f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); self.fpu.push(v); }
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56AC23);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_6064e0(&mut r) { self.gen_bt.push(0x56AC23); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56A830, 0x56AC23);
                { let v = self.fpu[self.fpu.len() - 1 - 0] * ({ let a = 0x6796E8; f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); let n = self.fpu.len(); self.fpu[n - 1] = v; }
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                { let v = (self.fpu[self.fpu.len() - 1 - 0]).to_bits(); let a = esp; self.m.w32(a, v as u32); self.m.w32(a.wrapping_add(4), (v >> 32) as u32); }
                self.fpu.pop();
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56AC34);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d3c00(&mut r) { self.gen_bt.push(0x56AC34); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56A830, 0x56AC34);
                self.m.w16(esp.wrapping_add(0x18), 0x27F);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                eax = (self.m.r16(esp.wrapping_add(0x10)) as u32);
                eax = eax | 0xC00;
                fl_a = eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x2C), (eax));
                { let v = (self.fpu[self.fpu.len() - 1 - 0]).round_ties_even() as i64 as i32 as u32; self.m.w32(esp.wrapping_add(0x2C), v); }
                self.fpu.pop();
                eax = (eax & !0xFF) | (((self.m.r8(esp.wrapping_add(0x2C)) as u32)) & 0xFF);
                self.m.w8(esp.wrapping_add(esi.wrapping_mul(1)).wrapping_add(0x18), ((eax & 0xFF)) as u8);
                let addo = ebp;
                esi = esi.wrapping_add(ebp);
                fl_a = esi; fl_b = addo;
                fl_a = esi; fl_b = 3;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x56ABE0; continue; }
                pc = 0x56AC68;
                continue;
            }
            0x56AC68 => {
                edi = (self.m.r8(esp.wrapping_add(0x18)) as u32);
                ebp = (self.m.r8(esp.wrapping_add(0x1A)) as u32);
                esi = 0x989680;
                self.m.w32(esp.wrapping_add(0x10), (0));
                self.m.w32(esp.wrapping_add(0x14), (3));
                ecx = esp.wrapping_add(0x4D);
                pc = 0x56AC8B;
                continue;
            }
            0x56AC8B => {
                eax = (self.m.r8(ecx.wrapping_sub(2)) as u32);
                fl_a = eax; fl_b = edi;
                eax = eax.wrapping_sub(edi);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ebx = eax;
                eax = (self.m.r8(ecx.wrapping_sub(1)) as u32);
                ebx = ebx ^ edx;
                fl_a = ebx; fl_b = 0;
                fl_a = ebx; fl_b = edx;
                ebx = ebx.wrapping_sub(edx);
                edx = (self.m.r8(esp.wrapping_add(0x19)) as u32);
                ebx = ebx.wrapping_mul(self.m.r32(esp.wrapping_add(0x1C)));
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = eax.wrapping_add(eax.wrapping_mul(4));
                eax = (self.m.r8(ecx) as u32);
                fl_a = eax; fl_b = ebp;
                eax = eax.wrapping_sub(ebp);
                let addo = edx;
                ebx = ebx.wrapping_add(edx);
                fl_a = ebx; fl_b = addo;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                eax = ebx.wrapping_add(eax.wrapping_mul(2));
                fl_a = eax; fl_b = esi;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x56ACD0; continue; }
                pc = 0x56ACC3;
                continue;
            }
            0x56ACC3 => {
                edx = self.m.r32(esp.wrapping_add(0x14));
                let addo = 0xFFFFFFFE;
                edx = edx.wrapping_add(0xFFFFFFFE);
                fl_a = edx; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x10), (edx));
                esi = eax;
                pc = 0x56ACD0;
                continue;
            }
            0x56ACD0 => {
                eax = (self.m.r8(ecx.wrapping_add(1)) as u32);
                fl_a = eax; fl_b = edi;
                eax = eax.wrapping_sub(edi);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ebx = eax;
                eax = (self.m.r8(ecx.wrapping_add(2)) as u32);
                ebx = ebx ^ edx;
                fl_a = ebx; fl_b = 0;
                fl_a = ebx; fl_b = edx;
                ebx = ebx.wrapping_sub(edx);
                edx = (self.m.r8(esp.wrapping_add(0x19)) as u32);
                ebx = ebx.wrapping_mul(self.m.r32(esp.wrapping_add(0x1C)));
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                eax = eax.wrapping_add(eax.wrapping_mul(4));
                let addo = eax;
                ebx = ebx.wrapping_add(eax);
                fl_a = ebx; fl_b = addo;
                eax = (self.m.r8(ecx.wrapping_add(3)) as u32);
                fl_a = eax; fl_b = ebp;
                eax = eax.wrapping_sub(ebp);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                eax = ebx.wrapping_add(eax.wrapping_mul(2));
                fl_a = eax; fl_b = esi;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x56AD16; continue; }
                pc = 0x56AD09;
                continue;
            }
            0x56AD09 => {
                edx = self.m.r32(esp.wrapping_add(0x14));
                let addo = 0xFFFFFFFF;
                edx = edx.wrapping_add(0xFFFFFFFF);
                fl_a = edx; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x10), (edx));
                esi = eax;
                pc = 0x56AD16;
                continue;
            }
            0x56AD16 => {
                eax = (self.m.r8(ecx.wrapping_add(4)) as u32);
                fl_a = eax; fl_b = edi;
                eax = eax.wrapping_sub(edi);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ebx = eax;
                eax = (self.m.r8(ecx.wrapping_add(5)) as u32);
                ebx = ebx ^ edx;
                fl_a = ebx; fl_b = 0;
                fl_a = ebx; fl_b = edx;
                ebx = ebx.wrapping_sub(edx);
                edx = (self.m.r8(esp.wrapping_add(0x19)) as u32);
                ebx = ebx.wrapping_mul(self.m.r32(esp.wrapping_add(0x1C)));
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                eax = eax.wrapping_add(eax.wrapping_mul(4));
                let addo = eax;
                ebx = ebx.wrapping_add(eax);
                fl_a = ebx; fl_b = addo;
                eax = (self.m.r8(ecx.wrapping_add(6)) as u32);
                fl_a = eax; fl_b = ebp;
                eax = eax.wrapping_sub(ebp);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                eax = ebx.wrapping_add(eax.wrapping_mul(2));
                fl_a = eax; fl_b = esi;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x56AD59; continue; }
                pc = 0x56AD4F;
                continue;
            }
            0x56AD4F => {
                edx = self.m.r32(esp.wrapping_add(0x14));
                self.m.w32(esp.wrapping_add(0x10), (edx));
                esi = eax;
                pc = 0x56AD59;
                continue;
            }
            0x56AD59 => {
                eax = (self.m.r8(ecx.wrapping_add(7)) as u32);
                fl_a = eax; fl_b = edi;
                eax = eax.wrapping_sub(edi);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ebx = eax;
                eax = (self.m.r8(ecx.wrapping_add(8)) as u32);
                ebx = ebx ^ edx;
                fl_a = ebx; fl_b = 0;
                fl_a = ebx; fl_b = edx;
                ebx = ebx.wrapping_sub(edx);
                edx = (self.m.r8(esp.wrapping_add(0x19)) as u32);
                ebx = ebx.wrapping_mul(self.m.r32(esp.wrapping_add(0x1C)));
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                eax = eax.wrapping_add(eax.wrapping_mul(4));
                let addo = eax;
                ebx = ebx.wrapping_add(eax);
                fl_a = ebx; fl_b = addo;
                eax = (self.m.r8(ecx.wrapping_add(9)) as u32);
                fl_a = eax; fl_b = ebp;
                eax = eax.wrapping_sub(ebp);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                eax = ebx.wrapping_add(eax.wrapping_mul(2));
                fl_a = eax; fl_b = esi;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x56AD9F; continue; }
                pc = 0x56AD92;
                continue;
            }
            0x56AD92 => {
                edx = self.m.r32(esp.wrapping_add(0x14));
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x10), (edx));
                esi = eax;
                pc = 0x56AD9F;
                continue;
            }
            0x56AD9F => {
                eax = (self.m.r8(ecx.wrapping_add(0xA)) as u32);
                fl_a = eax; fl_b = edi;
                eax = eax.wrapping_sub(edi);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ebx = eax;
                eax = (self.m.r8(ecx.wrapping_add(0xB)) as u32);
                ebx = ebx ^ edx;
                fl_a = ebx; fl_b = 0;
                fl_a = ebx; fl_b = edx;
                ebx = ebx.wrapping_sub(edx);
                edx = (self.m.r8(esp.wrapping_add(0x19)) as u32);
                ebx = ebx.wrapping_mul(self.m.r32(esp.wrapping_add(0x1C)));
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                eax = eax.wrapping_add(eax.wrapping_mul(4));
                let addo = eax;
                ebx = ebx.wrapping_add(eax);
                fl_a = ebx; fl_b = addo;
                eax = (self.m.r8(ecx.wrapping_add(0xC)) as u32);
                fl_a = eax; fl_b = ebp;
                eax = eax.wrapping_sub(ebp);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                eax = ebx.wrapping_add(eax.wrapping_mul(2));
                fl_a = eax; fl_b = esi;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x56ADE5; continue; }
                pc = 0x56ADD8;
                continue;
            }
            0x56ADD8 => {
                edx = self.m.r32(esp.wrapping_add(0x14));
                let addo = 2;
                edx = edx.wrapping_add(2);
                fl_a = edx; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x10), (edx));
                esi = eax;
                pc = 0x56ADE5;
                continue;
            }
            0x56ADE5 => {
                eax = self.m.r32(esp.wrapping_add(0x14));
                let addo = 5;
                eax = eax.wrapping_add(5);
                fl_a = eax; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x14), (eax));
                let addo = 0xFFFFFFFE;
                eax = eax.wrapping_add(0xFFFFFFFE);
                fl_a = eax; fl_b = addo;
                let addo = 0xF;
                ecx = ecx.wrapping_add(0xF);
                fl_a = ecx; fl_b = addo;
                fl_a = eax; fl_b = 0x100;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x56AC8B; continue; }
                pc = 0x56AE01;
                continue;
            }
            0x56AE01 => {
                eax = self.m.r32(esp.wrapping_add(0x38));
                ecx = (ecx & !0xFF) | (((self.m.r8(esp.wrapping_add(0x10)) as u32)) & 0xFF);
                edi = self.m.r32(esp.wrapping_add(0x34));
                ebx = self.m.r32(esp.wrapping_add(0x24));
                self.m.w8(eax, ((ecx & 0xFF)) as u8);
                let addo = 3;
                edi = edi.wrapping_add(3);
                fl_a = edi; fl_b = addo;
                let addo = 0x100;
                eax = eax.wrapping_add(0x100);
                fl_a = eax; fl_b = addo;
                ebp = 1;
                fl_a = self.m.r32(esp.wrapping_add(0x3C)); fl_b = ebp;
                { let v = (self.m.r32(esp.wrapping_add(0x3C)).wrapping_sub(ebp)); self.m.w32(esp.wrapping_add(0x3C), v); }
                self.m.w32(esp.wrapping_add(0x34), (edi));
                self.m.w32(esp.wrapping_add(0x38), (eax));
                if fl_a != fl_b { pc = 0x56ABD5; continue; }
                pc = 0x56AE32;
                continue;
            }
            0x56AE32 => {
                let addo = ebp;
                { let v = (self.m.r32(esp.wrapping_add(0x28)).wrapping_add(ebp)); self.m.w32(esp.wrapping_add(0x28), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x28)); fl_b = addo;
                let addo = 3;
                ebx = ebx.wrapping_add(3);
                fl_a = ebx; fl_b = addo;
                fl_a = self.m.r32(esp.wrapping_add(0x30)); fl_b = ebp;
                { let v = (self.m.r32(esp.wrapping_add(0x30)).wrapping_sub(ebp)); self.m.w32(esp.wrapping_add(0x30), v); }
                self.m.w32(esp.wrapping_add(0x24), (ebx));
                if fl_a != fl_b { pc = 0x56ABBD; continue; }
                pc = 0x56AE47;
                continue;
            }
            0x56AE47 => {
                esi = self.m.r32(esp.wrapping_add(0x34C));
                edx = self.m.r32(esi);
                eax = self.m.r32(edx.wrapping_add(0x14));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                self.m.w8(esp.wrapping_add(0x24), (0x1C) as u8);
                self.m.w8(esp.wrapping_add(0x25), (0x43) as u8);
                self.m.w8(esp.wrapping_add(0x26), (0x23) as u8);
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56AE67);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56AE67); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56A830, 0x56AE67);
                edx = self.m.r32(esp.wrapping_add(0x20));
                ecx = esp.wrapping_add(0x2C);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = 0;
                fl_a = 0; fl_b = 0;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                self.m.w32(esi.wrapping_add(0x3568), (ebx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56AE80);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541340(&mut r) { self.gen_bt.push(0x56AE80); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56A830, 0x56AE80);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(esi.wrapping_add(0x3570), (ebx));
                self.m.w32(esi.wrapping_add(0x356C), (eax));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x338;
                esp = esp.wrapping_add(0x338);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x56aea0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_56aea0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x56AEA0, 0);
        let mut pc = 0x56AEA0u32;
        loop {
            match pc {
            0x56AEA0 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                fl_a = edi & edi; fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(ebp.wrapping_add(0x10));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                if (fl_a as i32) <= 0 { pc = 0x56AEE3; continue; }
                pc = 0x56AEB1;
                continue;
            }
            0x56AEB1 => {
                fl_a = ebx & ebx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x56AEE3; continue; }
                pc = 0x56AEB5;
                continue;
            }
            0x56AEB5 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56AEBA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_56a370(&mut r) { self.gen_bt.push(0x56AEBA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56AEA0, 0x56AEBA);
                eax = self.m.r32(ebp.wrapping_add(0x20));
                ecx = self.m.r32(ebp.wrapping_add(0x24));
                edx = self.m.r32(ebp.wrapping_add(0x1C));
                esi = self.m.r32(esi.wrapping_add(0x3D9C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_add(0x18));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(ebp.wrapping_add(0x14));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(ebp.wrapping_add(0xC));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_add(8));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56AEE3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6910(&mut r) { self.gen_bt.push(0x56AEE3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56AEA0, 0x56AEE3);
                pc = 0x56AEE3;
                continue;
            }
            0x56AEE3 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x24);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x56aef0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_56aef0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x56AEF0, 0);
        let mut pc = 0x56AEF0u32;
        loop {
            match pc {
            0x56AEF0 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = 0;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x24));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x56AFA5; continue; }
                pc = 0x56AF04;
                continue;
            }
            0x56AF04 => {
                fl_a = edi & edi; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x56AFA5; continue; }
                pc = 0x56AF0C;
                continue;
            }
            0x56AF0C => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x14));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56AF16);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_56a370(&mut r) { self.gen_bt.push(0x56AF16); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56AEF0, 0x56AF16);
                fl_a = edi & edi; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x56AFA4; continue; }
                pc = 0x56AF1E;
                continue;
            }
            0x56AF1E => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x20));
                fl_a = ebx; fl_b = ebp;
                ebx = ebx.wrapping_sub(ebp);
                self.m.w32(esp.wrapping_add(0x10), (ebx));
                self.m.w32(esp.wrapping_add(0x20), (edi));
                pc = 0x56AF30;
                continue;
            }
            0x56AF30 => {
                fl_a = self.m.r32(esp.wrapping_add(0x24)); fl_b = 0;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x56AF99; continue; }
                pc = 0x56AF37;
                continue;
            }
            0x56AF37 => {
                edi = self.m.r32(esp.wrapping_add(0x1C));
                esi = self.m.r32(esp.wrapping_add(0x2C));
                eax = self.m.r32(esp.wrapping_add(0x24));
                let addo = ebp;
                ebx = ebx.wrapping_add(ebp);
                fl_a = ebx; fl_b = addo;
                fl_a = esi; fl_b = edi;
                esi = esi.wrapping_sub(edi);
                self.m.w32(esp.wrapping_add(0x30), (eax));
                pc = 0x56AF50;
                continue;
            }
            0x56AF50 => {
                ecx = edi;
                ecx = ecx ^ self.m.r32(0x7A087C);
                fl_a = ecx; fl_b = 0;
                ecx = ecx ^ ebx;
                fl_a = ecx; fl_b = 0;
                ecx = ecx ^ self.m.r32(esp.wrapping_add(0x34));
                fl_a = ecx; fl_b = 0;
                fl_a = (((ecx & 0xFF) & 1) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x56AF8B; continue; }
                pc = 0x56AF63;
                continue;
            }
            0x56AF63 => {
                ecx = self.m.r32(esp.wrapping_add(0x28));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x10));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi.wrapping_add(edi.wrapping_mul(1));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56AF73);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56AF73); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56AEF0, 0x56AF73);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x56AF8B; continue; }
                pc = 0x56AF77;
                continue;
            }
            0x56AF77 => {
                ecx = self.m.r32(esp.wrapping_add(0x18));
                ecx = self.m.r32(ecx.wrapping_add(0x3D9C));
                edx = self.m.r32(ecx);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(0x14));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56AF8B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56AF8B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56AEF0, 0x56AF8B);
                pc = 0x56AF8B;
                continue;
            }
            0x56AF8B => {
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = self.m.r32(esp.wrapping_add(0x30)); fl_b = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x30)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(0x30), v); }
                if fl_a != fl_b { pc = 0x56AF50; continue; }
                pc = 0x56AF95;
                continue;
            }
            0x56AF95 => {
                ebx = self.m.r32(esp.wrapping_add(0x10));
                pc = 0x56AF99;
                continue;
            }
            0x56AF99 => {
                let addo = 1;
                ebp = ebp.wrapping_add(1);
                fl_a = ebp; fl_b = addo;
                fl_a = self.m.r32(esp.wrapping_add(0x20)); fl_b = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x20)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(0x20), v); }
                if fl_a != fl_b { pc = 0x56AF30; continue; }
                pc = 0x56AFA3;
                continue;
            }
            0x56AFA3 => {
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x56AFA4;
                continue;
            }
            0x56AFA4 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x56AFA5;
                continue;
            }
            0x56AFA5 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x24);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x56afb0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_56afb0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x56AFB0, 0);
        let mut pc = 0x56AFB0u32;
        loop {
            match pc {
            0x56AFB0 => {
                fl_a = edi & edi; fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x10));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                if (fl_a as i32) <= 0 { pc = 0x56AFF2; continue; }
                pc = 0x56AFBC;
                continue;
            }
            0x56AFBC => {
                fl_a = ebx & ebx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x56AFF2; continue; }
                pc = 0x56AFC0;
                continue;
            }
            0x56AFC0 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56AFC5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_56a370(&mut r) { self.gen_bt.push(0x56AFC5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56AFB0, 0x56AFC5);
                eax = self.m.r32(esp.wrapping_add(0x24));
                ecx = self.m.r32(esp.wrapping_add(0x20));
                edx = self.m.r32(esp.wrapping_add(0x1C));
                esi = self.m.r32(esi.wrapping_add(0x3D9C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x1C));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x1C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56AFF2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6910(&mut r) { self.gen_bt.push(0x56AFF2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56AFB0, 0x56AFF2);
                pc = 0x56AFF2;
                continue;
            }
            0x56AFF2 => {
                esi = self.m.r32(esp);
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

    /// WA 0x56b000 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_56b000(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x56B000, 0);
        let mut pc = 0x56B000u32;
        loop {
            match pc {
            0x56B000 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x10));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0xC));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                eax = self.m.r32(ebp.wrapping_add(0x3550));
                fl_a = edi; fl_b = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x56B01E; continue; }
                pc = 0x56B018;
                continue;
            }
            0x56B018 => {
                let addo = ebx;
                edi = edi.wrapping_add(ebx);
                fl_a = edi; fl_b = addo;
                fl_a = edi; fl_b = eax;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x56B018; continue; }
                pc = 0x56B01E;
                continue;
            }
            0x56B01E => {
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x56B026; continue; }
                pc = 0x56B020;
                continue;
            }
            0x56B020 => {
                fl_a = edi; fl_b = ebx;
                edi = edi.wrapping_sub(ebx);
                fl_a = edi; fl_b = eax;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x56B020; continue; }
                pc = 0x56B026;
                continue;
            }
            0x56B026 => {
                esi = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56B02D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_56a370(&mut r) { self.gen_bt.push(0x56B02D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56B000, 0x56B02D);
                fl_a = edi; fl_b = self.m.r32(ebp.wrapping_add(0x3558));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x56B071; continue; }
                pc = 0x56B035;
                continue;
            }
            0x56B035 => {
                pc = 0x56B040;
                continue;
            }
            0x56B040 => {
                eax = self.m.r32(esp.wrapping_add(0x28));
                ecx = self.m.r32(esp.wrapping_add(0x24));
                edx = self.m.r32(esp.wrapping_add(0x20));
                esi = self.m.r32(ebp.wrapping_add(0x3D9C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x1C));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56B067);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6910(&mut r) { self.gen_bt.push(0x56B067); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56B000, 0x56B067);
                let addo = ebx;
                edi = edi.wrapping_add(ebx);
                fl_a = edi; fl_b = addo;
                fl_a = edi; fl_b = self.m.r32(ebp.wrapping_add(0x3558));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x56B040; continue; }
                pc = 0x56B071;
                continue;
            }
            0x56B071 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

    /// WA 0x56b080 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_56b080(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x56B080, 0);
        let mut pc = 0x56B080u32;
        loop {
            match pc {
            0x56B080 => {
                fl_a = esp; fl_b = 0x24;
                esp = esp.wrapping_sub(0x24);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = ecx;
                ecx = self.m.r32(esp.wrapping_add(0x34));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                esi = esi & 0xFFFF0000;
                fl_a = esi; fl_b = 0;
                ecx = ecx & 0xFFFF;
                fl_a = ecx; fl_b = 0;
                self.m.w32(esp.wrapping_add(8), (1));
                self.m.w32(esp.wrapping_add(0x24), (esi));
                if fl_a == 0 { pc = 0x56B61E; continue; }
                pc = 0x56B0AB;
                continue;
            }
            0x56B0AB => {
                fl_a = esi & 0x800000; fl_b = 0;
                if fl_a == 0 { pc = 0x56B0E0; continue; }
                pc = 0x56B0B3;
                continue;
            }
            0x56B0B3 => {
                edx = 0x10000;
                fl_a = edx; fl_b = self.m.r32(esp.wrapping_add(0x3C));
                edx = edx.wrapping_sub(self.m.r32(esp.wrapping_add(0x3C)));
                eax = ecx.wrapping_sub(0x1D5);
                fl_a = eax; fl_b = 2;
                if fl_a > fl_b { pc = 0x56B0E4; continue; }
                pc = 0x56B0C7;
                continue;
            }
            0x56B0C7 => {
                let addo = edx;
                edx = edx.wrapping_add(edx);
                fl_a = edx; fl_b = addo;
                let addo = edx;
                edx = edx.wrapping_add(edx);
                fl_a = edx; fl_b = addo;
                let addo = edx;
                edx = edx.wrapping_add(edx);
                fl_a = edx; fl_b = addo;
                eax = 0x38E38E39;
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                fl_c = (((edx as i32) >> (2 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (2 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = edx;
                fl_c = (eax >> (31 - 1)) & 1;
                eax = (eax >> (0x1F & 31));
                fl_a = eax; fl_b = 0;
                let addo = eax;
                edx = edx.wrapping_add(eax);
                fl_a = edx; fl_b = addo;
                pc = 0x56B0E4;
                continue;
            }
            0x56B0E0 => {
                edx = self.m.r32(esp.wrapping_add(0x3C));
                pc = 0x56B0E4;
                continue;
            }
            0x56B0E4 => {
                fl_a = esi & 0x2000000; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == 0 { pc = 0x56B12C; continue; }
                pc = 0x56B0ED;
                continue;
            }
            0x56B0ED => {
                eax = edx;
                fl_c = ((eax as u64) >> (32 - 5)) as u32 & 1;
                eax = eax.wrapping_shl(5 & 31);
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 0x1F;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_c = (((eax as i32) >> (5 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (5 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                let addo = 0x400;
                eax = eax.wrapping_add(0x400);
                fl_a = eax; fl_b = addo;
                eax = eax & 0xFFFF;
                fl_a = eax; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edi = 0xF800;
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = edi as i32 as i64; if d == 0 { return Err(Gap::Insn(0x56B10D)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                eax = edx;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                edx = eax;
                fl_a = edx & 0x400; fl_b = 0;
                if fl_a == 0 { pc = 0x56B12C; continue; }
                pc = 0x56B120;
                continue;
            }
            0x56B120 => {
                edx = edx & 0xFFFFFBFF;
                fl_a = edx; fl_b = 0;
                edx = edx | 0x8000;
                fl_a = edx; fl_b = 0;
                pc = 0x56B12C;
                continue;
            }
            0x56B12C => {
                fl_a = self.m.r32(ebp.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0x1008)); fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a != fl_b { pc = 0x56B145; continue; }
                pc = 0x56B137;
                continue;
            }
            0x56B137 => {
                fl_a = self.m.r32(ebp.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0x2008)); fl_b = 0;
                if fl_a == fl_b { pc = 0x56B56E; continue; }
                pc = 0x56B145;
                continue;
            }
            0x56B145 => {
                fl_a = esi & 0x1000000; fl_b = 0;
                if fl_a == 0 { pc = 0x56B196; continue; }
                pc = 0x56B14D;
                continue;
            }
            0x56B14D => {
                eax = edx.wrapping_mul(4).wrapping_add(0x8000);
                edx = eax;
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                edx = edx & 0xFFFF;
                fl_a = edx; fl_b = 0;
                eax = eax & 0x80000003;
                fl_a = eax; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x56B16B; continue; }
                pc = 0x56B166;
                continue;
            }
            0x56B166 => {
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                eax = eax | 0xFFFFFFFC;
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                pc = 0x56B16B;
                continue;
            }
            0x56B16B => {
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_sub(0);
                if fl_a == fl_b { pc = 0x56B18E; continue; }
                pc = 0x56B170;
                continue;
            }
            0x56B170 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                if fl_a == fl_b { pc = 0x56B184; continue; }
                pc = 0x56B175;
                continue;
            }
            0x56B175 => {
                fl_a = eax; fl_b = 2;
                eax = eax.wrapping_sub(2);
                if fl_a != fl_b { pc = 0x56B196; continue; }
                pc = 0x56B17A;
                continue;
            }
            0x56B17A => {
                self.m.w32(esp.wrapping_add(0x10), (0x40001));
                pc = 0x56B196;
                continue;
            }
            0x56B184 => {
                self.m.w32(esp.wrapping_add(0x10), (0xC0001));
                pc = 0x56B196;
                continue;
            }
            0x56B18E => {
                self.m.w32(esp.wrapping_add(0x10), (0x80001));
                pc = 0x56B196;
                continue;
            }
            0x56B196 => {
                eax = self.m.r32(ebp);
                esi = esp.wrapping_add(0x30);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = esp.wrapping_add(0x2C);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = esp.wrapping_add(0x2C);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = esp.wrapping_add(0x50);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = esp.wrapping_add(0x28);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = esp.wrapping_add(0x30);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = esp.wrapping_add(0x2C);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(eax.wrapping_add(0x84));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56B1C8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56B1C8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56B080, 0x56B1C8);
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x20), (eax));
                if fl_a == 0 { pc = 0x56B61C; continue; }
                pc = 0x56B1D4;
                continue;
            }
            0x56B1D4 => {
                ebx = self.m.r32(esp.wrapping_add(0x24));
                ecx = self.m.r32(esp.wrapping_add(0x18));
                fl_a = ecx; fl_b = ebx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x56B61C; continue; }
                pc = 0x56B1E4;
                continue;
            }
            0x56B1E4 => {
                esi = self.m.r32(esp.wrapping_add(0x28));
                edx = self.m.r32(esp.wrapping_add(0x44));
                fl_a = edx; fl_b = esi;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x56B61C; continue; }
                pc = 0x56B1F4;
                continue;
            }
            0x56B1F4 => {
                edi = ebx;
                fl_a = edi; fl_b = ecx;
                edi = edi.wrapping_sub(ecx);
                ecx = esi;
                fl_a = ecx; fl_b = edx;
                ecx = ecx.wrapping_sub(edx);
                edx = self.m.r32(esp.wrapping_add(0x2C));
                fl_a = edx & 0x400000; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x40), (ecx));
                if fl_a == 0 { pc = 0x56B283; continue; }
                pc = 0x56B20C;
                continue;
            }
            0x56B20C => {
                esi = self.m.r32(ebp.wrapping_add(0x3DA4));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56B226);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6910(&mut r) { self.gen_bt.push(0x56B226); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56B080, 0x56B226);
                eax = self.m.r32(ebp.wrapping_add(0x356C));
                fl_c = ((eax as u64) >> (32 - 8)) as u32 & 1;
                eax = eax.wrapping_shl(8 & 31);
                fl_a = eax; fl_b = 0;
                ebx = (self.m.r8(eax.wrapping_add(ebp.wrapping_mul(1)).wrapping_add(0x4DF4)) as u32);
                eax = eax.wrapping_add(ebp.wrapping_mul(1)).wrapping_add(0x4DF4);
                self.m.w8(eax, (0) as u8);
                ecx = self.m.r32(ebp.wrapping_add(0x356C));
                eax = self.m.r32(ebp.wrapping_add(0x3DA4));
                fl_c = ((ecx as u64) >> (32 - 8)) as u32 & 1;
                ecx = ecx.wrapping_shl(8 & 31);
                fl_a = ecx; fl_b = 0;
                edx = ecx.wrapping_add(ebp.wrapping_mul(1)).wrapping_add(0x4DF4);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56B25D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6590(&mut r) { self.gen_bt.push(0x56B25D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56B080, 0x56B25D);
                eax = self.m.r32(ebp.wrapping_add(0x356C));
                edx = self.m.r32(esp.wrapping_add(0x2C));
                fl_c = ((eax as u64) >> (32 - 8)) as u32 & 1;
                eax = eax.wrapping_shl(8 & 31);
                fl_a = eax; fl_b = 0;
                self.m.w8(eax.wrapping_add(ebp.wrapping_mul(1)).wrapping_add(0x4DF4), ((ebx & 0xFF)) as u8);
                ecx = self.m.r32(ebp.wrapping_add(0x3DA4));
                esi = self.m.r32(esp.wrapping_add(0x28));
                ebx = self.m.r32(esp.wrapping_add(0x24));
                self.m.w32(esp.wrapping_add(0x20), (ecx));
                pc = 0x56B283;
                continue;
            }
            0x56B283 => {
                fl_a = edx & 0x40000; fl_b = 0;
                if fl_a == 0 { pc = 0x56B293; continue; }
                pc = 0x56B28B;
                continue;
            }
            0x56B28B => {
                { let v = (self.m.r32(esp.wrapping_add(0x10)) | 0x10000); self.m.w32(esp.wrapping_add(0x10), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = 0;
                pc = 0x56B293;
                continue;
            }
            0x56B293 => {
                fl_a = edx & 0x80000; fl_b = 0;
                if fl_a == 0 { pc = 0x56B2A3; continue; }
                pc = 0x56B29B;
                continue;
            }
            0x56B29B => {
                { let v = (self.m.r32(esp.wrapping_add(0x10)) | 0x20000); self.m.w32(esp.wrapping_add(0x10), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = 0;
                pc = 0x56B2A3;
                continue;
            }
            0x56B2A3 => {
                eax = self.m.r32(esp.wrapping_add(0x10));
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                let addo = 0xFFFFFFFF;
                eax = eax.wrapping_add(0xFFFFFFFF);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0xE;
                if fl_a > fl_b { pc = 0x56B44D; continue; }
                pc = 0x56B2B6;
                continue;
            }
            0x56B2B6 => {
                edx = (self.m.r8(eax.wrapping_add(0x56B648)) as u32);
                pc = self.m.r32(edx.wrapping_mul(4).wrapping_add(0x56B628));
                continue;
            }
            0x56B2C4 => {
                eax = self.m.r32(esp.wrapping_add(0x14));
                ecx = self.m.r32(ebp.wrapping_add(0x3560));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                eax = self.m.r32(esp.wrapping_add(0x38));
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = ebx;
                ecx = ecx.wrapping_sub(ebx);
                pc = 0x56B46B;
                continue;
            }
            0x56B2E5 => {
                eax = self.m.r32(esp.wrapping_add(0x14));
                ecx = self.m.r32(esp.wrapping_add(0x38));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = self.m.r32(ebp.wrapping_add(0x3560));
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                let addo = self.m.r32(esp.wrapping_add(0x18));
                edx = edx.wrapping_add(self.m.r32(esp.wrapping_add(0x18)));
                fl_a = edx; fl_b = addo;
                fl_c = (((ecx as i32) >> (16 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (0x10 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                pc = 0x56B303;
                continue;
            }
            0x56B303 => {
                eax = self.m.r32(esp.wrapping_add(0x1C));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = eax;
                eax = self.m.r32(ebp.wrapping_add(0x3564));
                fl_c = (((edx as i32) >> (1 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (1 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                edx = self.m.r32(esp.wrapping_add(0x3C));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = esi;
                eax = eax.wrapping_sub(esi);
                pc = 0x56B489;
                continue;
            }
            0x56B326 => {
                eax = self.m.r32(esp.wrapping_add(0x14));
                ecx = self.m.r32(ebp.wrapping_add(0x3560));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                eax = self.m.r32(esp.wrapping_add(0x38));
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = ebx;
                ecx = ecx.wrapping_sub(ebx);
                pc = 0x56B303;
                continue;
            }
            0x56B344 => {
                eax = self.m.r32(esp.wrapping_add(0x1C));
                ecx = self.m.r32(esp.wrapping_add(0x38));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = self.m.r32(ebp.wrapping_add(0x3560));
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                let addo = self.m.r32(esp.wrapping_add(0x44));
                edx = edx.wrapping_add(self.m.r32(esp.wrapping_add(0x44)));
                fl_a = edx; fl_b = addo;
                fl_c = (((ecx as i32) >> (16 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (0x10 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                pc = 0x56B362;
                continue;
            }
            0x56B362 => {
                eax = self.m.r32(esp.wrapping_add(0x14));
                edi = self.m.r32(ebp.wrapping_add(0x3564));
                fl_a = esi; fl_b = self.m.r32(esp.wrapping_add(0x44));
                esi = esi.wrapping_sub(self.m.r32(esp.wrapping_add(0x44)));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = self.m.r32(esp.wrapping_add(0x18));
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = edi; fl_b = eax;
                edi = edi.wrapping_sub(eax);
                eax = self.m.r32(esp.wrapping_add(0x3C));
                let addo = edx;
                edi = edi.wrapping_add(edx);
                fl_a = edi; fl_b = addo;
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                let addo = edi;
                eax = eax.wrapping_add(edi);
                fl_a = eax; fl_b = addo;
                fl_a = ebx; fl_b = edx;
                ebx = ebx.wrapping_sub(edx);
                edi = esi;
                self.m.w32(esp.wrapping_add(0x40), (ebx));
                pc = 0x56B489;
                continue;
            }
            0x56B393 => {
                eax = self.m.r32(esp.wrapping_add(0x1C));
                ecx = self.m.r32(ebp.wrapping_add(0x3560));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                eax = self.m.r32(esp.wrapping_add(0x38));
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                eax = self.m.r32(esp.wrapping_add(0x14));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = eax;
                eax = self.m.r32(ebp.wrapping_add(0x3564));
                fl_c = (((edx as i32) >> (1 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (1 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                edx = self.m.r32(esp.wrapping_add(0x3C));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_a = ecx; fl_b = esi;
                ecx = ecx.wrapping_sub(esi);
                fl_a = esi; fl_b = self.m.r32(esp.wrapping_add(0x44));
                esi = esi.wrapping_sub(self.m.r32(esp.wrapping_add(0x44)));
                fl_a = eax; fl_b = ebx;
                eax = eax.wrapping_sub(ebx);
                fl_a = ebx; fl_b = self.m.r32(esp.wrapping_add(0x18));
                ebx = ebx.wrapping_sub(self.m.r32(esp.wrapping_add(0x18)));
                edi = esi;
                self.m.w32(esp.wrapping_add(0x40), (ebx));
                pc = 0x56B489;
                continue;
            }
            0x56B3E0 => {
                eax = self.m.r32(esp.wrapping_add(0x1C));
                edi = self.m.r32(esp.wrapping_add(0x44));
                ecx = self.m.r32(esp.wrapping_add(0x38));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = self.m.r32(ebp.wrapping_add(0x3560));
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                eax = self.m.r32(esp.wrapping_add(0x14));
                let addo = edi;
                edx = edx.wrapping_add(edi);
                fl_a = edx; fl_b = addo;
                fl_c = (((ecx as i32) >> (16 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (0x10 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = eax;
                eax = self.m.r32(ebp.wrapping_add(0x3564));
                fl_c = (((edx as i32) >> (1 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (1 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                edx = self.m.r32(esp.wrapping_add(0x3C));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_a = esi; fl_b = edi;
                esi = esi.wrapping_sub(edi);
                fl_a = eax; fl_b = ebx;
                eax = eax.wrapping_sub(ebx);
                fl_a = ebx; fl_b = self.m.r32(esp.wrapping_add(0x18));
                ebx = ebx.wrapping_sub(self.m.r32(esp.wrapping_add(0x18)));
                edi = esi;
                self.m.w32(esp.wrapping_add(0x40), (ebx));
                pc = 0x56B489;
                continue;
            }
            0x56B42C => {
                eax = self.m.r32(esp.wrapping_add(0x1C));
                ecx = self.m.r32(ebp.wrapping_add(0x3560));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                eax = self.m.r32(esp.wrapping_add(0x38));
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = esi;
                ecx = ecx.wrapping_sub(esi);
                pc = 0x56B362;
                continue;
            }
            0x56B44D => {
                eax = self.m.r32(esp.wrapping_add(0x14));
                ecx = self.m.r32(esp.wrapping_add(0x38));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = self.m.r32(ebp.wrapping_add(0x3560));
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                let addo = self.m.r32(esp.wrapping_add(0x18));
                edx = edx.wrapping_add(self.m.r32(esp.wrapping_add(0x18)));
                fl_a = edx; fl_b = addo;
                fl_c = (((ecx as i32) >> (16 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (0x10 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                pc = 0x56B46B;
                continue;
            }
            0x56B46B => {
                eax = self.m.r32(esp.wrapping_add(0x1C));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = self.m.r32(ebp.wrapping_add(0x3564));
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                eax = self.m.r32(esp.wrapping_add(0x3C));
                let addo = self.m.r32(esp.wrapping_add(0x44));
                edx = edx.wrapping_add(self.m.r32(esp.wrapping_add(0x44)));
                fl_a = edx; fl_b = addo;
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                pc = 0x56B489;
                continue;
            }
            0x56B489 => {
                edx = self.m.r32(esp.wrapping_add(0x2C));
                fl_a = edx & 0x200000; fl_b = 0;
                if fl_a == 0 { pc = 0x56B49D; continue; }
                pc = 0x56B495;
                continue;
            }
            0x56B495 => {
                edx = ebp.wrapping_add(0x4DF4);
                pc = 0x56B4AB;
                continue;
            }
            0x56B49D => {
                fl_a = edx & 0x4000000; fl_b = 0;
                if fl_a == 0 { pc = 0x56B4D2; continue; }
                pc = 0x56B4A5;
                continue;
            }
            0x56B4A5 => {
                edx = ebp.wrapping_add(0x14DF4);
                pc = 0x56B4AB;
                continue;
            }
            0x56B4AB => {
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x14));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x28));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x54));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56B4C8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_56aea0(&mut r) { self.gen_bt.push(0x56B4C8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56B080, 0x56B4C8);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x24;
                esp = esp.wrapping_add(0x24);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x56B4D2 => {
                fl_a = edx & 0x8000000; fl_b = 0;
                if fl_a == 0 { pc = 0x56B4FC; continue; }
                pc = 0x56B4DA;
                continue;
            }
            0x56B4DA => {
                edx = self.m.r32(esp.wrapping_add(0x20));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x58));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56B4F2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_56aef0(&mut r) { self.gen_bt.push(0x56B4F2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56B080, 0x56B4F2);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x24;
                esp = esp.wrapping_add(0x24);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x56B4FC => {
                fl_a = edx & 0x10000000; fl_b = 0;
                if fl_a == 0 { pc = 0x56B526; continue; }
                pc = 0x56B504;
                continue;
            }
            0x56B504 => {
                edx = self.m.r32(esp.wrapping_add(0x20));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x58));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56B51C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_56aef0(&mut r) { self.gen_bt.push(0x56B51C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56B080, 0x56B51C);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x24;
                esp = esp.wrapping_add(0x24);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x56B526 => {
                fl_a = edx & 0x10000; fl_b = 0;
                edx = self.m.r32(esp.wrapping_add(0x10));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x24));
                if fl_a == 0 { pc = 0x56B551; continue; }
                pc = 0x56B537;
                continue;
            }
            0x56B537 => {
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x48));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56B547);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_56b000(&mut r) { self.gen_bt.push(0x56B547); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56B080, 0x56B547);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x24;
                esp = esp.wrapping_add(0x24);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x56B551 => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x50));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56B564);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_56afb0(&mut r) { self.gen_bt.push(0x56B564); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56B080, 0x56B564);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x24;
                esp = esp.wrapping_add(0x24);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x56B56E => {
                eax = self.m.r32(ebp.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0x3DD4));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x56B61C; continue; }
                pc = 0x56B57D;
                continue;
            }
            0x56B57D => {
                ecx = esp.wrapping_add(0x28);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x28);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x4C);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x24);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x2C);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x28);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56B5A0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_573c50(&mut r) { self.gen_bt.push(0x56B5A0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56B080, 0x56B5A0);
                ecx = self.m.r32(esp.wrapping_add(0x38));
                ebx = eax;
                eax = self.m.r32(esp.wrapping_add(0x14));
                edi = self.m.r32(esp.wrapping_add(0x24));
                esi = self.m.r32(esp.wrapping_add(0x28));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = self.m.r32(ebp.wrapping_add(0x3560));
                fl_a = edi; fl_b = self.m.r32(esp.wrapping_add(0x18));
                edi = edi.wrapping_sub(self.m.r32(esp.wrapping_add(0x18)));
                fl_a = esi; fl_b = self.m.r32(esp.wrapping_add(0x44));
                esi = esi.wrapping_sub(self.m.r32(esp.wrapping_add(0x44)));
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                let addo = self.m.r32(esp.wrapping_add(0x18));
                edx = edx.wrapping_add(self.m.r32(esp.wrapping_add(0x18)));
                fl_a = edx; fl_b = addo;
                eax = self.m.r32(esp.wrapping_add(0x1C));
                fl_c = (((ecx as i32) >> (16 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (0x10 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = self.m.r32(ebp.wrapping_add(0x3564));
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                eax = self.m.r32(esp.wrapping_add(0x3C));
                let addo = self.m.r32(esp.wrapping_add(0x44));
                edx = edx.wrapping_add(self.m.r32(esp.wrapping_add(0x44)));
                fl_a = edx; fl_b = addo;
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_a = self.m.r32(esp.wrapping_add(0x2C)) & 0x10000; fl_b = 0;
                if fl_a == 0 { pc = 0x56B60D; continue; }
                pc = 0x56B5F8;
                continue;
            }
            0x56B5F8 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56B603);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_56a7d0(&mut r) { self.gen_bt.push(0x56B603); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56B080, 0x56B603);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x24;
                esp = esp.wrapping_add(0x24);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x56B60D => {
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edi;
                eax = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56B61C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_56a700(&mut r) { self.gen_bt.push(0x56B61C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56B080, 0x56B61C);
                pc = 0x56B61C;
                continue;
            }
            0x56B61C => {
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x56B61E;
                continue;
            }
            0x56B61E => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x24;
                esp = esp.wrapping_add(0x24);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x56b660 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_56b660(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x56B660, 0);
        let mut pc = 0x56B660u32;
        loop {
            match pc {
            0x56B660 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                fl_a = esp; fl_b = 0xC;
                esp = esp.wrapping_sub(0xC);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                ecx = self.m.r32(ebp.wrapping_add(0x1C));
                fl_a = ecx; fl_b = self.m.r32(ebp.wrapping_add(0x14));
                ecx = ecx.wrapping_sub(self.m.r32(ebp.wrapping_add(0x14)));
                ebx = self.m.r32(ebp.wrapping_add(0x24));
                eax = ecx;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esi.wrapping_add(0x3560));
                fl_a = edi; fl_b = eax;
                edi = edi.wrapping_sub(eax);
                eax = self.m.r32(ebp.wrapping_add(8));
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                let addo = eax;
                edi = edi.wrapping_add(eax);
                fl_a = edi; fl_b = addo;
                eax = self.m.r32(ebp.wrapping_add(0x20));
                fl_a = eax; fl_b = self.m.r32(ebp.wrapping_add(0x18));
                eax = eax.wrapping_sub(self.m.r32(ebp.wrapping_add(0x18)));
                self.m.w32(esp.wrapping_add(0x10), (ecx));
                self.m.w32(esp.wrapping_add(0xC), (eax));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = eax;
                eax = self.m.r32(esi.wrapping_add(0x3564));
                fl_c = (((edx as i32) >> (1 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (1 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = self.m.r32(ebp.wrapping_add(0xC));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_a = ebx & 0x200000; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (eax));
                if fl_a == 0 { pc = 0x56B717; continue; }
                pc = 0x56B6BF;
                continue;
            }
            0x56B6BF => {
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x56B7AE; continue; }
                pc = 0x56B6C7;
                continue;
            }
            0x56B6C7 => {
                fl_a = self.m.r32(esp.wrapping_add(0xC)); fl_b = 0;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x56B7AE; continue; }
                pc = 0x56B6D2;
                continue;
            }
            0x56B6D2 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56B6D7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_56a370(&mut r) { self.gen_bt.push(0x56B6D7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56B660, 0x56B6D7);
                ecx = self.m.r32(ebp.wrapping_add(0x18));
                edx = self.m.r32(ebp.wrapping_add(0x14));
                fl_c = (ebx >> (20 - 1)) & 1;
                ebx = (ebx >> (0x14 & 31));
                fl_a = ebx; fl_b = 0;
                ebx = !ebx;
                ebx = ebx & 1;
                fl_a = ebx; fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi.wrapping_add(0x4DF4);
                esi = self.m.r32(esi.wrapping_add(0x3D9C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_add(0x10));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x18));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x20));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x28));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56B70E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6910(&mut r) { self.gen_bt.push(0x56B70E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56B660, 0x56B70E);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x24);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x56B717 => {
                fl_a = ebx & 0x4000000; fl_b = 0;
                if fl_a == 0 { pc = 0x56B754; continue; }
                pc = 0x56B71F;
                continue;
            }
            0x56B71F => {
                fl_c = (ebx >> (20 - 1)) & 1;
                ebx = (ebx >> (0x14 & 31));
                fl_a = ebx; fl_b = 0;
                edx = esi.wrapping_add(0x14DF4);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(ebp.wrapping_add(0x18));
                ebx = !ebx;
                ebx = ebx & 1;
                fl_a = ebx; fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(ebp.wrapping_add(0x14));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(ebp.wrapping_add(0x10));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x20));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56B74B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_56aea0(&mut r) { self.gen_bt.push(0x56B74B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56B660, 0x56B74B);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x24);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x56B754 => {
                fl_a = ebx & 0x8000000; fl_b = 0;
                edx = self.m.r32(ebp.wrapping_add(0x18));
                if fl_a == 0 { pc = 0x56B763; continue; }
                pc = 0x56B75F;
                continue;
            }
            0x56B75F => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x56B76D;
                continue;
            }
            0x56B763 => {
                fl_a = ebx & 0x10000000; fl_b = 0;
                if fl_a == 0 { pc = 0x56B78C; continue; }
                pc = 0x56B76B;
                continue;
            }
            0x56B76B => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x56B76D;
                continue;
            }
            0x56B76D => {
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(ebp.wrapping_add(0x14));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(ebp.wrapping_add(0x10));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x24));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56B783);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_56aef0(&mut r) { self.gen_bt.push(0x56B783); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56B660, 0x56B783);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x24);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x56B78C => {
                fl_c = (ebx >> (20 - 1)) & 1;
                ebx = (ebx >> (0x14 & 31));
                fl_a = ebx; fl_b = 0;
                ebx = !ebx;
                ebx = ebx & 1;
                fl_a = ebx; fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(ebp.wrapping_add(0x14));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(ebp.wrapping_add(0x10));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x1C));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56B7AE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_56afb0(&mut r) { self.gen_bt.push(0x56B7AE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56B660, 0x56B7AE);
                pc = 0x56B7AE;
                continue;
            }
            0x56B7AE => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x24);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x56b7c0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_56b7c0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x56B7C0, 0);
        let mut pc = 0x56B7C0u32;
        loop {
            match pc {
            0x56B7C0 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56B7C8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_56a370(&mut r) { self.gen_bt.push(0x56B7C8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56B7C0, 0x56B7C8);
                edx = self.m.r32(esp.wrapping_add(0x18));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x18));
                ecx = self.m.r32(esp.wrapping_add(0x14));
                eax = self.m.r32(ecx);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esi.wrapping_add(0x3564));
                eax = self.m.r32(eax.wrapping_add(8));
                fl_c = ((edx as u64) >> (32 - 16)) as u32 & 1;
                edx = edx.wrapping_shl(0x10 & 31);
                fl_a = edx; fl_b = 0;
                let addo = self.m.r32(esp.wrapping_add(0x14));
                edx = edx.wrapping_add(self.m.r32(esp.wrapping_add(0x14)));
                fl_a = edx; fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esi.wrapping_add(0x3560));
                fl_c = ((edx as u64) >> (32 - 16)) as u32 & 1;
                edx = edx.wrapping_shl(0x10 & 31);
                fl_a = edx; fl_b = 0;
                let addo = self.m.r32(esp.wrapping_add(0x14));
                edx = edx.wrapping_add(self.m.r32(esp.wrapping_add(0x14)));
                fl_a = edx; fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esi.wrapping_add(0x3D9C));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56B806);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56B806); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56B7C0, 0x56B806);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x18);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x56b810 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_56b810(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x56B810, 0);
        let mut pc = 0x56B810u32;
        loop {
            match pc {
            0x56B810 => {
                eax = self.m.r32(ecx.wrapping_add(0x3560));
                let addo = eax;
                { let v = (self.m.r32(esp.wrapping_add(4)).wrapping_add(eax)); self.m.w32(esp.wrapping_add(4), v); }
                fl_a = self.m.r32(esp.wrapping_add(4)); fl_b = addo;
                edx = self.m.r32(ecx.wrapping_add(0x3564));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x14));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x10));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0x18));
                let addo = eax;
                edi = edi.wrapping_add(eax);
                fl_a = edi; fl_b = addo;
                eax = self.m.r32(ecx.wrapping_add(0x3550));
                let addo = edx;
                ebp = ebp.wrapping_add(edx);
                fl_a = ebp; fl_b = addo;
                let addo = edx;
                ebx = ebx.wrapping_add(edx);
                fl_a = ebx; fl_b = addo;
                fl_a = edi; fl_b = eax;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x56B8AC; continue; }
                pc = 0x56B83F;
                continue;
            }
            0x56B83F => {
                edx = self.m.r32(ecx.wrapping_add(0x3554));
                fl_a = ebx; fl_b = edx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x56B8AC; continue; }
                pc = 0x56B849;
                continue;
            }
            0x56B849 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ecx.wrapping_add(0x3558));
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = esi;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x56B8AB; continue; }
                pc = 0x56B856;
                continue;
            }
            0x56B856 => {
                esi = self.m.r32(ecx.wrapping_add(0x355C));
                fl_a = ebp; fl_b = esi;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x56B8AB; continue; }
                pc = 0x56B860;
                continue;
            }
            0x56B860 => {
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x56B86A; continue; }
                pc = 0x56B866;
                continue;
            }
            0x56B866 => {
                self.m.w32(esp.wrapping_add(0x14), (eax));
                pc = 0x56B86A;
                continue;
            }
            0x56B86A => {
                fl_a = ebp; fl_b = edx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x56B870; continue; }
                pc = 0x56B86E;
                continue;
            }
            0x56B86E => {
                ebp = edx;
                pc = 0x56B870;
                continue;
            }
            0x56B870 => {
                eax = self.m.r32(ecx.wrapping_add(0x3558));
                fl_a = edi; fl_b = eax;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x56B87C; continue; }
                pc = 0x56B87A;
                continue;
            }
            0x56B87A => {
                edi = eax;
                pc = 0x56B87C;
                continue;
            }
            0x56B87C => {
                fl_a = ebx; fl_b = esi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x56B882; continue; }
                pc = 0x56B880;
                continue;
            }
            0x56B880 => {
                ebx = esi;
                pc = 0x56B882;
                continue;
            }
            0x56B882 => {
                esi = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56B889);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_56a330(&mut r) { self.gen_bt.push(0x56B889); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56B810, 0x56B889);
                eax = self.m.r32(esp.wrapping_add(0x24));
                ecx = self.m.r32(0x79D6D4);
                esi = self.m.r32(ecx);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x18));
                fl_a = ebx; fl_b = ebp;
                ebx = ebx.wrapping_sub(ebp);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = edi; fl_b = eax;
                edi = edi.wrapping_sub(eax);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x4C));
                edx = esp.wrapping_add(0x28);
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56B8AB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56B8AB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56B810, 0x56B8AB);
                pc = 0x56B8AB;
                continue;
            }
            0x56B8AB => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x56B8AC;
                continue;
            }
            0x56B8AC => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

    /// WA 0x56b8c0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_56b8c0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x56B8C0, 0);
        let mut pc = 0x56B8C0u32;
        loop {
            match pc {
            0x56B8C0 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                fl_a = esp; fl_b = 0x34;
                esp = esp.wrapping_sub(0x34);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = ecx;
                ecx = self.m.r32(ebp.wrapping_add(0x10));
                eax = self.m.r32(ecx.wrapping_add(0x14));
                edx = self.m.r32(ecx.wrapping_add(0x18));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ebx.wrapping_add(0x357C);
                self.m.w32(esp.wrapping_add(0x30), (eax));
                eax = self.m.r32(esi.wrapping_add(4));
                fl_a = eax & eax; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x14), (ebx));
                self.m.w32(esp.wrapping_add(0x20), (edx));
                if fl_a == 0 { pc = 0x56B8FE; continue; }
                pc = 0x56B8F0;
                continue;
            }
            0x56B8F0 => {
                edi = self.m.r32(esi.wrapping_add(8));
                fl_a = edi; fl_b = eax;
                edi = edi.wrapping_sub(eax);
                fl_c = (((edi as i32) >> (2 - 1)) as u32) & 1;
                edi = (((edi as i32) >> (2 & 31)) as u32);
                fl_a = edi; fl_b = 0;
                if fl_a != 0 { pc = 0x56B9F2; continue; }
                pc = 0x56B8FE;
                continue;
            }
            0x56B8FE => {
                fl_a = edx & edx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x1C), (0));
                if (fl_a as i32) <= 0 { pc = 0x56B9EB; continue; }
                pc = 0x56B90E;
                continue;
            }
            0x56B90E => {
                ebx = edx;
                self.m.w32(esp.wrapping_add(0x18), (ebx));
                pc = 0x56B924;
                continue;
            }
            0x56B920 => {
                ebx = self.m.r32(esp.wrapping_add(0x18));
                pc = 0x56B924;
                continue;
            }
            0x56B924 => {
                { let v = 0xC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56B92B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ab8(&mut r) { self.gen_bt.push(0x56B92B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56B8C0, 0x56B92B);
                edi = 0;
                fl_a = 0; fl_b = 0;
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                fl_a = eax; fl_b = edi;
                if fl_a == fl_b { pc = 0x56B93F; continue; }
                pc = 0x56B934;
                continue;
            }
            0x56B934 => {
                self.m.w32(eax.wrapping_add(4), (edi));
                self.m.w32(eax, (0x643F64));
                edi = eax;
                pc = 0x56B93F;
                continue;
            }
            0x56B93F => {
                fl_a = ebx; fl_b = 0x400;
                self.m.w32(esp.wrapping_add(0x2C), (edi));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x56B950; continue; }
                pc = 0x56B94B;
                continue;
            }
            0x56B94B => {
                ebx = 0x400;
                pc = 0x56B950;
                continue;
            }
            0x56B950 => {
                fl_a = self.m.r32(edi.wrapping_add(4)); fl_b = 0;
                if fl_a != fl_b { pc = 0x56B966; continue; }
                pc = 0x56B956;
                continue;
            }
            0x56B956 => {
                ecx = self.m.r32(0x79D6D4);
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x58));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56B963);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56B963); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56B8C0, 0x56B963);
                self.m.w32(edi.wrapping_add(4), (eax));
                pc = 0x56B966;
                continue;
            }
            0x56B966 => {
                ecx = self.m.r32(edi.wrapping_add(4));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x14));
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x40; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x30);
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56B979);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56B979); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56B8C0, 0x56B979);
                fl_a = self.m.r32(esp.wrapping_add(0x24)); fl_b = 0;
                if fl_a == fl_b { pc = 0x56B9BB; continue; }
                pc = 0x56B980;
                continue;
            }
            0x56B980 => {
                fl_a = self.m.r32(edi.wrapping_add(4)); fl_b = 0;
                if fl_a != fl_b { pc = 0x56B996; continue; }
                pc = 0x56B986;
                continue;
            }
            0x56B986 => {
                ecx = self.m.r32(0x79D6D4);
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x58));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56B993);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56B993); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56B8C0, 0x56B993);
                self.m.w32(edi.wrapping_add(4), (eax));
                pc = 0x56B996;
                continue;
            }
            0x56B996 => {
                edi = self.m.r32(edi.wrapping_add(4));
                eax = self.m.r32(edi);
                eax = self.m.r32(eax.wrapping_add(0x14));
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x40; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x3C);
                ecx = edi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56B9AB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56B9AB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56B8C0, 0x56B9AB);
                eax = self.m.r32(esp.wrapping_add(0x30));
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x24), (eax));
                if fl_a != 0 { pc = 0x56BCB4; continue; }
                pc = 0x56B9BB;
                continue;
            }
            0x56B9BB => {
                ecx = esp.wrapping_add(0x2C);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56B9C5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_402e90(&mut r) { self.gen_bt.push(0x56B9C5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56B8C0, 0x56B9C5);
                eax = self.m.r32(esp.wrapping_add(0x1C));
                fl_a = self.m.r32(esp.wrapping_add(0x18)); fl_b = 0x400;
                { let v = (self.m.r32(esp.wrapping_add(0x18)).wrapping_sub(0x400)); self.m.w32(esp.wrapping_add(0x18), v); }
                let addo = 0x400;
                eax = eax.wrapping_add(0x400);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x20));
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x56B920; continue; }
                pc = 0x56B9E4;
                continue;
            }
            0x56B9E4 => {
                ecx = self.m.r32(ebp.wrapping_add(0x10));
                ebx = self.m.r32(esp.wrapping_add(0x14));
                pc = 0x56B9EB;
                continue;
            }
            0x56B9EB => {
                self.m.w8(ebx.wrapping_add(0x358C), (0) as u8);
                pc = 0x56B9F2;
                continue;
            }
            0x56B9F2 => {
                fl_a = (((self.m.r8(ebx.wrapping_add(0x358C)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x56BB64; continue; }
                pc = 0x56B9FF;
                continue;
            }
            0x56B9FF => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x10), (edx));
                self.m.w32(esp.wrapping_add(0x18), (edx));
                pc = 0x56BA10;
                continue;
            }
            0x56BA10 => {
                edi = self.m.r32(esi.wrapping_add(4));
                fl_a = edi & edi; fl_b = 0;
                if fl_a != 0 { pc = 0x56BA1B; continue; }
                pc = 0x56BA17;
                continue;
            }
            0x56BA17 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x56BA23;
                continue;
            }
            0x56BA1B => {
                eax = self.m.r32(esi.wrapping_add(8));
                fl_a = eax; fl_b = edi;
                eax = eax.wrapping_sub(edi);
                fl_c = (((eax as i32) >> (2 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (2 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                pc = 0x56BA23;
                continue;
            }
            0x56BA23 => {
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x56BB5D; continue; }
                pc = 0x56BA2D;
                continue;
            }
            0x56BA2D => {
                edi = self.m.r32(esp.wrapping_add(0x20));
                eax = edx.wrapping_add(0x400);
                fl_a = edi; fl_b = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x56BA3D; continue; }
                pc = 0x56BA3B;
                continue;
            }
            0x56BA3B => {
                eax = edi;
                pc = 0x56BA3D;
                continue;
            }
            0x56BA3D => {
                edi = self.m.r32(ecx.wrapping_add(0x10));
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = self.m.r32(ecx.wrapping_add(8));
                self.m.w32(esp.wrapping_add(0x28), (eax));
                eax = self.m.r32(esi.wrapping_add(4));
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x2C), (edx));
                if fl_a == 0 { pc = 0x56BA62; continue; }
                pc = 0x56BA54;
                continue;
            }
            0x56BA54 => {
                ecx = self.m.r32(esi.wrapping_add(8));
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                fl_c = (((ecx as i32) >> (2 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (2 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = ecx;
                if fl_a < fl_b { pc = 0x56BA67; continue; }
                pc = 0x56BA62;
                continue;
            }
            0x56BA62 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56BA67);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x56BA67); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56B8C0, 0x56BA67);
                pc = 0x56BA67;
                continue;
            }
            0x56BA67 => {
                eax = self.m.r32(esi.wrapping_add(4));
                ecx = self.m.r32(esp.wrapping_add(0x10));
                ebx = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(4)));
                fl_a = self.m.r32(ebx.wrapping_add(4)); fl_b = 0;
                if fl_a != fl_b { pc = 0x56BA87; continue; }
                pc = 0x56BA77;
                continue;
            }
            0x56BA77 => {
                ecx = self.m.r32(0x79D6D4);
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x58));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56BA84);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56BA84); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56B8C0, 0x56BA84);
                self.m.w32(ebx.wrapping_add(4), (eax));
                pc = 0x56BA87;
                continue;
            }
            0x56BA87 => {
                ebx = self.m.r32(ebx.wrapping_add(4));
                eax = self.m.r32(ebx);
                eax = self.m.r32(eax.wrapping_add(0xC));
                ecx = esp.wrapping_add(0x30);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x20);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x40);
                ecx = ebx;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56BAA1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56BAA1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56B8C0, 0x56BAA1);
                eax = self.m.r32(esp.wrapping_add(0x34));
                fl_a = eax; fl_b = 8;
                if fl_a != fl_b { pc = 0x56BACC; continue; }
                pc = 0x56BAAA;
                continue;
            }
            0x56BAAA => {
                eax = self.m.r32(esp.wrapping_add(0x18));
                ecx = self.m.r32(esp.wrapping_add(0x28));
                eax = eax.wrapping_mul(edi);
                edx = self.m.r32(esp.wrapping_add(0x30));
                let addo = self.m.r32(esp.wrapping_add(0x2C));
                eax = eax.wrapping_add(self.m.r32(esp.wrapping_add(0x2C)));
                fl_a = eax; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x20));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56BACA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b2a5e(&mut r) { self.gen_bt.push(0x56BACA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56B8C0, 0x56BACA);
                pc = 0x56BAF3;
                continue;
            }
            0x56BACC => {
                fl_a = eax; fl_b = 0x40;
                if fl_a != fl_b { pc = 0x56BAF3; continue; }
                pc = 0x56BAD1;
                continue;
            }
            0x56BAD1 => {
                edx = self.m.r32(esp.wrapping_add(0x28));
                ecx = self.m.r32(esp.wrapping_add(0x30));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x20));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x20));
                eax = eax.wrapping_mul(edi);
                let addo = self.m.r32(esp.wrapping_add(0x34));
                eax = eax.wrapping_add(self.m.r32(esp.wrapping_add(0x34)));
                fl_a = eax; fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56BAF3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b2b5d(&mut r) { self.gen_bt.push(0x56BAF3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56B8C0, 0x56BAF3);
                pc = 0x56BAF3;
                continue;
            }
            0x56BAF3 => {
                ecx = self.m.r32(esi.wrapping_add(4));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x56BB08; continue; }
                pc = 0x56BAFA;
                continue;
            }
            0x56BAFA => {
                eax = self.m.r32(esi.wrapping_add(8));
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                fl_c = (((eax as i32) >> (2 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (2 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = eax;
                if fl_a < fl_b { pc = 0x56BB0D; continue; }
                pc = 0x56BB08;
                continue;
            }
            0x56BB08 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56BB0D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x56BB0D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56B8C0, 0x56BB0D);
                pc = 0x56BB0D;
                continue;
            }
            0x56BB0D => {
                eax = self.m.r32(esi.wrapping_add(4));
                ecx = self.m.r32(esp.wrapping_add(0x10));
                edi = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(4)));
                fl_a = self.m.r32(edi.wrapping_add(4)); fl_b = 0;
                ebx = self.m.r32(esp.wrapping_add(0x1C));
                if fl_a != fl_b { pc = 0x56BB31; continue; }
                pc = 0x56BB21;
                continue;
            }
            0x56BB21 => {
                ecx = self.m.r32(0x79D6D4);
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x58));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56BB2E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56BB2E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56B8C0, 0x56BB2E);
                self.m.w32(edi.wrapping_add(4), (eax));
                pc = 0x56BB31;
                continue;
            }
            0x56BB31 => {
                ecx = self.m.r32(edi.wrapping_add(4));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x10));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x40);
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56BB40);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56BB40); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56B8C0, 0x56BB40);
                let addo = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x10)).wrapping_add(1)); self.m.w32(esp.wrapping_add(0x10), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = addo;
                let addo = 0x400;
                { let v = (self.m.r32(esp.wrapping_add(0x18)).wrapping_add(0x400)); self.m.w32(esp.wrapping_add(0x18), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x18)); fl_b = addo;
                edx = self.m.r32(esp.wrapping_add(0x18));
                ecx = self.m.r32(ebp.wrapping_add(0x10));
                ebx = self.m.r32(esp.wrapping_add(0x14));
                pc = 0x56BA10;
                continue;
            }
            0x56BB5D => {
                self.m.w8(ebx.wrapping_add(0x358C), (1) as u8);
                pc = 0x56BB64;
                continue;
            }
            0x56BB64 => {
                eax = self.m.r32(ebp.wrapping_add(8));
                eax = eax & 0x8000003F;
                fl_a = eax; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x56BB73; continue; }
                pc = 0x56BB6E;
                continue;
            }
            0x56BB6E => {
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                eax = eax | 0xFFFFFFC0;
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                pc = 0x56BB73;
                continue;
            }
            0x56BB73 => {
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(ebp.wrapping_add(8), (eax));
                if (fl_a as i32) <= 0 { pc = 0x56BB80; continue; }
                pc = 0x56BB7A;
                continue;
            }
            0x56BB7A => {
                fl_a = eax; fl_b = 0x40;
                eax = eax.wrapping_sub(0x40);
                self.m.w32(ebp.wrapping_add(8), (eax));
                pc = 0x56BB80;
                continue;
            }
            0x56BB80 => {
                ecx = self.m.r32(ebx.wrapping_add(0x3564));
                let addo = self.m.r32(ebp.wrapping_add(0xC));
                ecx = ecx.wrapping_add(self.m.r32(ebp.wrapping_add(0xC)));
                fl_a = ecx; fl_b = addo;
                fl_a = 0; fl_b = ecx;
                ecx = 0u32.wrapping_sub(ecx);
                eax = ecx.wrapping_add(0x20000);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 0x3FF;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                edx = self.m.r32(ebx.wrapping_add(0x354C));
                edi = eax;
                eax = edx.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x20000);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 0x3FF;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_c = (((edi as i32) >> (10 - 1)) as u32) & 1;
                edi = (((edi as i32) >> (0xA & 31)) as u32);
                fl_a = edi; fl_b = 0;
                fl_c = (((eax as i32) >> (10 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0xA & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = edi; fl_b = 0x80;
                edi = edi.wrapping_sub(0x80);
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = 0x80;
                eax = eax.wrapping_sub(0x80);
                fl_a = edi & edi; fl_b = 0;
                ecx = (ecx & !0xFF) | ((((fl_a as i32) <= 0) as u32) & 0xFF);
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                fl_a = ecx; fl_b = 1;
                ecx = ecx.wrapping_sub(1);
                edi = edi & ecx;
                fl_a = edi; fl_b = 0;
                ecx = self.m.r32(esi.wrapping_add(4));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x56BBDE; continue; }
                pc = 0x56BBDA;
                continue;
            }
            0x56BBDA => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x56BBE6;
                continue;
            }
            0x56BBDE => {
                edx = self.m.r32(esi.wrapping_add(8));
                fl_a = edx; fl_b = ecx;
                edx = edx.wrapping_sub(ecx);
                fl_c = (((edx as i32) >> (2 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (2 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                pc = 0x56BBE6;
                continue;
            }
            0x56BBE6 => {
                let addo = 0xFFFFFFFF;
                edx = edx.wrapping_add(0xFFFFFFFF);
                fl_a = edx; fl_b = addo;
                fl_a = eax; fl_b = edx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x56BC04; continue; }
                pc = 0x56BBED;
                continue;
            }
            0x56BBED => {
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x56BBF5; continue; }
                pc = 0x56BBF1;
                continue;
            }
            0x56BBF1 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x56BBFD;
                continue;
            }
            0x56BBF5 => {
                eax = self.m.r32(esi.wrapping_add(8));
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                fl_c = (((eax as i32) >> (2 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (2 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                pc = 0x56BBFD;
                continue;
            }
            0x56BBFD => {
                let addo = 0xFFFFFFFF;
                eax = eax.wrapping_add(0xFFFFFFFF);
                fl_a = eax; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                pc = 0x56BC04;
                continue;
            }
            0x56BC04 => {
                fl_a = edi; fl_b = eax;
                ebx = edi;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x56BCB4; continue; }
                pc = 0x56BC0E;
                continue;
            }
            0x56BC0E => {
                fl_c = ((edi as u64) >> (32 - 10)) as u32 & 1;
                edi = edi.wrapping_shl(0xA & 31);
                fl_a = edi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x18), (edi));
                pc = 0x56BC20;
                continue;
            }
            0x56BC20 => {
                edx = self.m.r32(esp.wrapping_add(0x20));
                ecx = edi.wrapping_add(0x400);
                fl_a = edx; fl_b = ecx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x56BC30; continue; }
                pc = 0x56BC2E;
                continue;
            }
            0x56BC2E => {
                ecx = edx;
                pc = 0x56BC30;
                continue;
            }
            0x56BC30 => {
                edx = self.m.r32(esp.wrapping_add(0x14));
                fl_a = ecx; fl_b = edi;
                ecx = ecx.wrapping_sub(edi);
                edi = self.m.r32(ebp.wrapping_add(8));
                fl_a = edi; fl_b = self.m.r32(edx.wrapping_add(0x3548));
                self.m.w32(esp.wrapping_add(0x34), (ecx));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x56BC9B; continue; }
                pc = 0x56BC45;
                continue;
            }
            0x56BC45 => {
                ecx = self.m.r32(esi.wrapping_add(4));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x56BC58; continue; }
                pc = 0x56BC4C;
                continue;
            }
            0x56BC4C => {
                eax = self.m.r32(esi.wrapping_add(8));
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                fl_c = (((eax as i32) >> (2 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (2 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = ebx; fl_b = eax;
                if fl_a < fl_b { pc = 0x56BC5D; continue; }
                pc = 0x56BC58;
                continue;
            }
            0x56BC58 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56BC5D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x56BC5D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56B8C0, 0x56BC5D);
                pc = 0x56BC5D;
                continue;
            }
            0x56BC5D => {
                eax = self.m.r32(esi.wrapping_add(4));
                ecx = self.m.r32(eax.wrapping_add(ebx.wrapping_mul(4)));
                eax = self.m.r32(esp.wrapping_add(0x14));
                edx = self.m.r32(esp.wrapping_add(0x34));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(eax.wrapping_add(0x3564));
                let addo = self.m.r32(esp.wrapping_add(0x20));
                ecx = ecx.wrapping_add(self.m.r32(esp.wrapping_add(0x20)));
                fl_a = ecx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = self.m.r32(ebp.wrapping_add(0xC));
                ecx = ecx.wrapping_add(self.m.r32(ebp.wrapping_add(0xC)));
                fl_a = ecx; fl_b = addo;
                edx = 0x40;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56BC88);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_56a700(&mut r) { self.gen_bt.push(0x56BC88); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56B8C0, 0x56BC88);
                edx = self.m.r32(esp.wrapping_add(0x14));
                let addo = 0x40;
                edi = edi.wrapping_add(0x40);
                fl_a = edi; fl_b = addo;
                fl_a = edi; fl_b = self.m.r32(edx.wrapping_add(0x3548));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x56BC45; continue; }
                pc = 0x56BC97;
                continue;
            }
            0x56BC97 => {
                eax = self.m.r32(esp.wrapping_add(0x1C));
                pc = 0x56BC9B;
                continue;
            }
            0x56BC9B => {
                edi = self.m.r32(esp.wrapping_add(0x18));
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                let addo = 0x400;
                edi = edi.wrapping_add(0x400);
                fl_a = edi; fl_b = addo;
                fl_a = ebx; fl_b = eax;
                self.m.w32(esp.wrapping_add(0x18), (edi));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x56BC20; continue; }
                pc = 0x56BCB4;
                continue;
            }
            0x56BCB4 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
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

    /// WA 0x56bcc0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_56bcc0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x56BCC0, 0);
        let mut pc = 0x56BCC0u32;
        loop {
            match pc {
            0x56BCC0 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(ebp.wrapping_add(0xC));
                fl_a = edi & edi; fl_b = 0;
                esi = ecx;
                if (fl_a as i32) <= 0 { pc = 0x56BD0E; continue; }
                pc = 0x56BCD3;
                continue;
            }
            0x56BCD3 => {
                eax = self.m.r32(ebp.wrapping_add(8));
                ecx = 0x8B1370;
                edx = 0x8B1374;
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                pc = 0x56BCE4;
                continue;
            }
            0x56BCE4 => {
                ebx = self.m.r32(esi.wrapping_add(0x3560));
                fl_c = ((ebx as u64) >> (32 - 16)) as u32 & 1;
                ebx = ebx.wrapping_shl(0x10 & 31);
                fl_a = ebx; fl_b = 0;
                let addo = self.m.r32(eax);
                ebx = ebx.wrapping_add(self.m.r32(eax));
                fl_a = ebx; fl_b = addo;
                let addo = 8;
                eax = eax.wrapping_add(8);
                fl_a = eax; fl_b = addo;
                self.m.w32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(8), (ebx));
                ebx = self.m.r32(esi.wrapping_add(0x3564));
                fl_c = ((ebx as u64) >> (32 - 16)) as u32 & 1;
                ebx = ebx.wrapping_shl(0x10 & 31);
                fl_a = ebx; fl_b = 0;
                let addo = self.m.r32(eax.wrapping_sub(4));
                ebx = ebx.wrapping_add(self.m.r32(eax.wrapping_sub(4)));
                fl_a = ebx; fl_b = addo;
                fl_a = edi; fl_b = 1;
                edi = edi.wrapping_sub(1);
                self.m.w32(edx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(8), (ebx));
                if fl_a != fl_b { pc = 0x56BCE4; continue; }
                pc = 0x56BD0B;
                continue;
            }
            0x56BD0B => {
                edi = self.m.r32(ebp.wrapping_add(0xC));
                pc = 0x56BD0E;
                continue;
            }
            0x56BD0E => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56BD13);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_56a370(&mut r) { self.gen_bt.push(0x56BD13); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56BCC0, 0x56BD13);
                esi = self.m.r32(esi.wrapping_add(0x3D9C));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x8B1370; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56BD26);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f7ba0(&mut r) { self.gen_bt.push(0x56BD26); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56BCC0, 0x56BD26);
                fl_a = eax; fl_b = 3;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x56BD43; continue; }
                pc = 0x56BD2B;
                continue;
            }
            0x56BD2B => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56BD33);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f7d00(&mut r) { self.gen_bt.push(0x56BD33); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56BCC0, 0x56BD33);
                fl_a = eax; fl_b = 3;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x56BD43; continue; }
                pc = 0x56BD38;
                continue;
            }
            0x56BD38 => {
                ecx = self.m.r32(ebp.wrapping_add(0x10));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56BD43);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f7e90(&mut r) { self.gen_bt.push(0x56BD43); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56BCC0, 0x56BD43);
                pc = 0x56BD43;
                continue;
            }
            0x56BD43 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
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

    /// WA 0x56bd50 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_56bd50(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x56BD50, 0);
        let mut pc = 0x56BD50u32;
        loop {
            match pc {
            0x56BD50 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0xC));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x14));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                eax = self.m.r32(esi.wrapping_add(0x3560));
                ecx = self.m.r32(esi.wrapping_add(0x3564));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0x14));
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                fl_c = ((ecx as u64) >> (32 - 16)) as u32 & 1;
                ecx = ecx.wrapping_shl(0x10 & 31);
                fl_a = ecx; fl_b = 0;
                let addo = ecx;
                { let v = (self.m.r32(esp.wrapping_add(0x20)).wrapping_add(ecx)); self.m.w32(esp.wrapping_add(0x20), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x20)); fl_b = addo;
                let addo = eax;
                edi = edi.wrapping_add(eax);
                fl_a = edi; fl_b = addo;
                let addo = ecx;
                ebx = ebx.wrapping_add(ecx);
                fl_a = ebx; fl_b = addo;
                let addo = eax;
                ebp = ebp.wrapping_add(eax);
                fl_a = ebp; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56BD83);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_56a370(&mut r) { self.gen_bt.push(0x56BD83); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56BD50, 0x56BD83);
                eax = self.m.r32(esp.wrapping_add(0x24));
                ecx = self.m.r32(esp.wrapping_add(0x20));
                edx = self.m.r32(esi.wrapping_add(0x3D9C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56BD9C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f7500(&mut r) { self.gen_bt.push(0x56BD9C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56BD50, 0x56BD9C);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

    /// WA 0x56bdb0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_56bdb0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x56BDB0, 0);
        let mut pc = 0x56BDB0u32;
        loop {
            match pc {
            0x56BDB0 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0xC));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x14));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                eax = self.m.r32(esi.wrapping_add(0x3560));
                ecx = self.m.r32(esi.wrapping_add(0x3564));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0x14));
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                fl_c = ((ecx as u64) >> (32 - 16)) as u32 & 1;
                ecx = ecx.wrapping_shl(0x10 & 31);
                fl_a = ecx; fl_b = 0;
                let addo = ecx;
                { let v = (self.m.r32(esp.wrapping_add(0x20)).wrapping_add(ecx)); self.m.w32(esp.wrapping_add(0x20), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x20)); fl_b = addo;
                let addo = eax;
                edi = edi.wrapping_add(eax);
                fl_a = edi; fl_b = addo;
                let addo = ecx;
                ebx = ebx.wrapping_add(ecx);
                fl_a = ebx; fl_b = addo;
                let addo = eax;
                ebp = ebp.wrapping_add(eax);
                fl_a = ebp; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56BDE3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_56a370(&mut r) { self.gen_bt.push(0x56BDE3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56BDB0, 0x56BDE3);
                eax = self.m.r32(esp.wrapping_add(0x28));
                ecx = self.m.r32(esp.wrapping_add(0x24));
                edx = self.m.r32(esp.wrapping_add(0x20));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x3D9C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56BE01);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f7a60(&mut r) { self.gen_bt.push(0x56BE01); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56BDB0, 0x56BE01);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

    /// WA 0x56be10 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_56be10(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x56BE10, 0);
        let mut pc = 0x56BE10u32;
        loop {
            match pc {
            0x56BE10 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                edi = self.m.r32(esi.wrapping_add(0x3560));
                ebx = self.m.r32(esi.wrapping_add(0x3564));
                fl_c = ((edi as u64) >> (32 - 16)) as u32 & 1;
                edi = edi.wrapping_shl(0x10 & 31);
                fl_a = edi; fl_b = 0;
                let addo = self.m.r32(esp.wrapping_add(0x10));
                edi = edi.wrapping_add(self.m.r32(esp.wrapping_add(0x10)));
                fl_a = edi; fl_b = addo;
                fl_c = ((ebx as u64) >> (32 - 16)) as u32 & 1;
                ebx = ebx.wrapping_shl(0x10 & 31);
                fl_a = ebx; fl_b = 0;
                let addo = self.m.r32(esp.wrapping_add(0x14));
                ebx = ebx.wrapping_add(self.m.r32(esp.wrapping_add(0x14)));
                fl_a = ebx; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56BE34);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_56a370(&mut r) { self.gen_bt.push(0x56BE34); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56BE10, 0x56BE34);
                eax = self.m.r32(esp.wrapping_add(0x20));
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x56BE6C; continue; }
                pc = 0x56BE3C;
                continue;
            }
            0x56BE3C => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = eax.wrapping_add(1);
                pc = 0x56BE40;
                continue;
            }
            0x56BE40 => {
                edx = self.m.r32(esp.wrapping_add(0x28));
                ecx = self.m.r32(esi.wrapping_add(0x3D9C));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x14));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ebx;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edi;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56BE5E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56BE5E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56BE10, 0x56BE5E);
                let addo = self.m.r32(esp.wrapping_add(0x1C));
                edi = edi.wrapping_add(self.m.r32(esp.wrapping_add(0x1C)));
                fl_a = edi; fl_b = addo;
                let addo = self.m.r32(esp.wrapping_add(0x20));
                ebx = ebx.wrapping_add(self.m.r32(esp.wrapping_add(0x20)));
                fl_a = ebx; fl_b = addo;
                fl_a = ebp; fl_b = 1;
                ebp = ebp.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x56BE40; continue; }
                pc = 0x56BE6B;
                continue;
            }
            0x56BE6B => {
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x56BE6C;
                continue;
            }
            0x56BE6C => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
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

    /// WA 0x56be80 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_56be80(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x56BE80, 0);
        let mut pc = 0x56BE80u32;
        loop {
            match pc {
            0x56BE80 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x10));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0x18));
                esi = ecx;
                let addo = self.m.r32(esi.wrapping_add(0x3560));
                edi = edi.wrapping_add(self.m.r32(esi.wrapping_add(0x3560)));
                fl_a = edi; fl_b = addo;
                let addo = self.m.r32(esi.wrapping_add(0x3564));
                ebx = ebx.wrapping_add(self.m.r32(esi.wrapping_add(0x3564)));
                fl_a = ebx; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56BEA0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_56a370(&mut r) { self.gen_bt.push(0x56BEA0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56BE80, 0x56BEA0);
                ebp = self.m.r32(esp.wrapping_add(0x24));
                ecx = self.m.r32(esi.wrapping_add(0x3D9C));
                edx = self.m.r32(ecx);
                eax = ebx.wrapping_sub(1);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x24), (eax));
                eax = self.m.r32(edx.wrapping_add(0x14));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56BEBB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56BEBB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56BE80, 0x56BEBB);
                ecx = self.m.r32(esi.wrapping_add(0x3D9C));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x14));
                edx = edi.wrapping_add(1);
                self.m.w32(esp.wrapping_add(0x18), (edx));
                edx = self.m.r32(esp.wrapping_add(0x1C));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x20));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56BEDA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56BEDA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56BE80, 0x56BEDA);
                ecx = self.m.r32(esi.wrapping_add(0x3D9C));
                edx = self.m.r32(ecx);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edi.wrapping_sub(1);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x2C), (eax));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(0x14));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56BEF1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56BEF1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56BE80, 0x56BEF1);
                ecx = self.m.r32(esi.wrapping_add(0x3D9C));
                edx = self.m.r32(ecx);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edi.wrapping_add(2);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x18), (eax));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(0x14));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56BF08);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56BF08); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56BE80, 0x56BF08);
                ecx = self.m.r32(esi.wrapping_add(0x3D9C));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x14));
                eax = ebx.wrapping_add(1);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x24), (eax));
                eax = self.m.r32(esp.wrapping_add(0x2C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56BF23);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56BF23); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56BE80, 0x56BF23);
                edx = self.m.r32(esp.wrapping_add(0x1C));
                ecx = self.m.r32(esi.wrapping_add(0x3D9C));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x14));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x18));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56BF3B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56BF3B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56BE80, 0x56BF3B);
                ecx = self.m.r32(esi.wrapping_add(0x3D9C));
                edx = self.m.r32(ecx);
                eax = ebx.wrapping_add(2);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x2C), (eax));
                eax = self.m.r32(edx.wrapping_add(0x14));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56BF52);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56BF52); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56BE80, 0x56BF52);
                ecx = self.m.r32(esi.wrapping_add(0x3D9C));
                edx = self.m.r32(ecx);
                eax = self.m.r32(esp.wrapping_add(0x24));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(edx.wrapping_add(0x14));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x20));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56BF6A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56BF6A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56BE80, 0x56BF6A);
                ebp = self.m.r32(esp.wrapping_add(0x20));
                ecx = self.m.r32(esi.wrapping_add(0x3D9C));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x14));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56BF7E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56BF7E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56BE80, 0x56BF7E);
                ecx = self.m.r32(esi.wrapping_add(0x3D9C));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x14));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x20));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56BF92);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56BF92); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56BE80, 0x56BF92);
                ecx = self.m.r32(esi.wrapping_add(0x3D9C));
                edx = self.m.r32(esp.wrapping_add(0x1C));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x14));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56BFA6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56BFA6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56BE80, 0x56BFA6);
                esi = self.m.r32(esi.wrapping_add(0x3D9C));
                eax = self.m.r32(esp.wrapping_add(0x1C));
                edx = self.m.r32(esi);
                edx = self.m.r32(edx.wrapping_add(0x14));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56BFBC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56BFBC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56BE80, 0x56BFBC);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x56bfd0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_56bfd0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x56BFD0, 0);
        let mut pc = 0x56BFD0u32;
        loop {
            match pc {
            0x56BFD0 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0xC));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0x14));
                esi = ecx;
                let addo = self.m.r32(esi.wrapping_add(0x3560));
                edi = edi.wrapping_add(self.m.r32(esi.wrapping_add(0x3560)));
                fl_a = edi; fl_b = addo;
                let addo = self.m.r32(esi.wrapping_add(0x3564));
                ebx = ebx.wrapping_add(self.m.r32(esi.wrapping_add(0x3564)));
                fl_a = ebx; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56BFEF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_56a370(&mut r) { self.gen_bt.push(0x56BFEF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56BFD0, 0x56BFEF);
                ebp = self.m.r32(esp.wrapping_add(0x20));
                fl_a = ebp & ebp; fl_b = 0;
                if fl_a == 0 { pc = 0x56C043; continue; }
                pc = 0x56BFF7;
                continue;
            }
            0x56BFF7 => {
                ecx = self.m.r32(esi.wrapping_add(0x3D9C));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x14));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edi.wrapping_sub(1);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56C00A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56C00A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56BFD0, 0x56C00A);
                ecx = self.m.r32(esi.wrapping_add(0x3D9C));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x14));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edi.wrapping_add(1);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56C01D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56C01D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56BFD0, 0x56C01D);
                ecx = self.m.r32(esi.wrapping_add(0x3D9C));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x14));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ebx.wrapping_sub(1);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56C030);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56C030); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56BFD0, 0x56C030);
                ecx = self.m.r32(esi.wrapping_add(0x3D9C));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x14));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx.wrapping_add(1);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56C043);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56C043); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56BFD0, 0x56C043);
                pc = 0x56C043;
                continue;
            }
            0x56C043 => {
                edx = self.m.r32(esp.wrapping_add(0x1C));
                ecx = self.m.r32(esi.wrapping_add(0x3D9C));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x14));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56C057);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56C057); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56BFD0, 0x56C057);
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
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

}
