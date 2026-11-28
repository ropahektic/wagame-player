//! Part of wagen.rs (generated: do not edit).

use crate::wa::call::Regs;
use crate::wa::{Gap, Wa};

impl Wa {
    /// WA 0x5b452f (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5b452f(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5B452F, 0);
        let mut pc = 0x5B452Fu32;
        loop {
            match pc {
            0x5B452F => {
                { let t = esp; for v in [eax, ecx, edx, ebx, t, ebp, esi, edi] { esp = esp.wrapping_sub(4); self.m.w32(esp, v); } }
                edi = self.m.r32(esp.wrapping_add(0x24));
                esi = self.m.r32(esp.wrapping_add(0x28));
                ebx = self.m.r32(esp.wrapping_add(0x44));
                ebp = self.m.r32(esp.wrapping_add(0x2C));
                edx = (edx & !0xFF) | (((self.m.r8(esp.wrapping_add(0x3C)) as u32)) & 0xFF);
                edx = (edx & !0xFF00) | ((((self.m.r8(esp.wrapping_add(0x4C)) as u32)) & 0xFF) << 8);
                ecx = self.m.r32(esp.wrapping_add(0x40));
                pc = 0x5B454C;
                continue;
            }
            0x5B454C => {
                eax = self.m.r32(edi);
                eax = eax & self.m.r32(ebp);
                fl_a = eax; fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5B46F7; continue; }
                pc = 0x5B4559;
                continue;
            }
            0x5B4559 => {
                fl_a = eax & 1; fl_b = 0;
                if fl_a == 0 { pc = 0x5B4564; continue; }
                pc = 0x5B4560;
                continue;
            }
            0x5B4560 => {
                self.m.w8(esi, ((edx & 0xFF)) as u8);
                self.m.w8(ebx, (((edx >> 8) & 0xFF)) as u8);
                pc = 0x5B4564;
                continue;
            }
            0x5B4564 => {
                fl_a = eax & 2; fl_b = 0;
                if fl_a == 0 { pc = 0x5B4571; continue; }
                pc = 0x5B456B;
                continue;
            }
            0x5B456B => {
                self.m.w8(esi.wrapping_add(1), ((edx & 0xFF)) as u8);
                self.m.w8(ebx.wrapping_add(1), (((edx >> 8) & 0xFF)) as u8);
                pc = 0x5B4571;
                continue;
            }
            0x5B4571 => {
                fl_a = eax & 4; fl_b = 0;
                if fl_a == 0 { pc = 0x5B457E; continue; }
                pc = 0x5B4578;
                continue;
            }
            0x5B4578 => {
                self.m.w8(esi.wrapping_add(2), ((edx & 0xFF)) as u8);
                self.m.w8(ebx.wrapping_add(2), (((edx >> 8) & 0xFF)) as u8);
                pc = 0x5B457E;
                continue;
            }
            0x5B457E => {
                fl_a = eax & 8; fl_b = 0;
                if fl_a == 0 { pc = 0x5B458B; continue; }
                pc = 0x5B4585;
                continue;
            }
            0x5B4585 => {
                self.m.w8(esi.wrapping_add(3), ((edx & 0xFF)) as u8);
                self.m.w8(ebx.wrapping_add(3), (((edx >> 8) & 0xFF)) as u8);
                pc = 0x5B458B;
                continue;
            }
            0x5B458B => {
                fl_a = eax & 0x10; fl_b = 0;
                if fl_a == 0 { pc = 0x5B4598; continue; }
                pc = 0x5B4592;
                continue;
            }
            0x5B4592 => {
                self.m.w8(esi.wrapping_add(4), ((edx & 0xFF)) as u8);
                self.m.w8(ebx.wrapping_add(4), (((edx >> 8) & 0xFF)) as u8);
                pc = 0x5B4598;
                continue;
            }
            0x5B4598 => {
                fl_a = eax & 0x20; fl_b = 0;
                if fl_a == 0 { pc = 0x5B45A5; continue; }
                pc = 0x5B459F;
                continue;
            }
            0x5B459F => {
                self.m.w8(esi.wrapping_add(5), ((edx & 0xFF)) as u8);
                self.m.w8(ebx.wrapping_add(5), (((edx >> 8) & 0xFF)) as u8);
                pc = 0x5B45A5;
                continue;
            }
            0x5B45A5 => {
                fl_a = eax & 0x40; fl_b = 0;
                if fl_a == 0 { pc = 0x5B45B2; continue; }
                pc = 0x5B45AC;
                continue;
            }
            0x5B45AC => {
                self.m.w8(esi.wrapping_add(6), ((edx & 0xFF)) as u8);
                self.m.w8(ebx.wrapping_add(6), (((edx >> 8) & 0xFF)) as u8);
                pc = 0x5B45B2;
                continue;
            }
            0x5B45B2 => {
                fl_a = eax & 0x80; fl_b = 0;
                if fl_a == 0 { pc = 0x5B45BF; continue; }
                pc = 0x5B45B9;
                continue;
            }
            0x5B45B9 => {
                self.m.w8(esi.wrapping_add(7), ((edx & 0xFF)) as u8);
                self.m.w8(ebx.wrapping_add(7), (((edx >> 8) & 0xFF)) as u8);
                pc = 0x5B45BF;
                continue;
            }
            0x5B45BF => {
                fl_a = eax & 0x100; fl_b = 0;
                if fl_a == 0 { pc = 0x5B45CC; continue; }
                pc = 0x5B45C6;
                continue;
            }
            0x5B45C6 => {
                self.m.w8(esi.wrapping_add(8), ((edx & 0xFF)) as u8);
                self.m.w8(ebx.wrapping_add(8), (((edx >> 8) & 0xFF)) as u8);
                pc = 0x5B45CC;
                continue;
            }
            0x5B45CC => {
                fl_a = eax & 0x200; fl_b = 0;
                if fl_a == 0 { pc = 0x5B45D9; continue; }
                pc = 0x5B45D3;
                continue;
            }
            0x5B45D3 => {
                self.m.w8(esi.wrapping_add(9), ((edx & 0xFF)) as u8);
                self.m.w8(ebx.wrapping_add(9), (((edx >> 8) & 0xFF)) as u8);
                pc = 0x5B45D9;
                continue;
            }
            0x5B45D9 => {
                fl_a = eax & 0x400; fl_b = 0;
                if fl_a == 0 { pc = 0x5B45E6; continue; }
                pc = 0x5B45E0;
                continue;
            }
            0x5B45E0 => {
                self.m.w8(esi.wrapping_add(0xA), ((edx & 0xFF)) as u8);
                self.m.w8(ebx.wrapping_add(0xA), (((edx >> 8) & 0xFF)) as u8);
                pc = 0x5B45E6;
                continue;
            }
            0x5B45E6 => {
                fl_a = eax & 0x800; fl_b = 0;
                if fl_a == 0 { pc = 0x5B45F3; continue; }
                pc = 0x5B45ED;
                continue;
            }
            0x5B45ED => {
                self.m.w8(esi.wrapping_add(0xB), ((edx & 0xFF)) as u8);
                self.m.w8(ebx.wrapping_add(0xB), (((edx >> 8) & 0xFF)) as u8);
                pc = 0x5B45F3;
                continue;
            }
            0x5B45F3 => {
                fl_a = eax & 0x1000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B4600; continue; }
                pc = 0x5B45FA;
                continue;
            }
            0x5B45FA => {
                self.m.w8(esi.wrapping_add(0xC), ((edx & 0xFF)) as u8);
                self.m.w8(ebx.wrapping_add(0xC), (((edx >> 8) & 0xFF)) as u8);
                pc = 0x5B4600;
                continue;
            }
            0x5B4600 => {
                fl_a = eax & 0x2000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B460D; continue; }
                pc = 0x5B4607;
                continue;
            }
            0x5B4607 => {
                self.m.w8(esi.wrapping_add(0xD), ((edx & 0xFF)) as u8);
                self.m.w8(ebx.wrapping_add(0xD), (((edx >> 8) & 0xFF)) as u8);
                pc = 0x5B460D;
                continue;
            }
            0x5B460D => {
                fl_a = eax & 0x4000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B461A; continue; }
                pc = 0x5B4614;
                continue;
            }
            0x5B4614 => {
                self.m.w8(esi.wrapping_add(0xE), ((edx & 0xFF)) as u8);
                self.m.w8(ebx.wrapping_add(0xE), (((edx >> 8) & 0xFF)) as u8);
                pc = 0x5B461A;
                continue;
            }
            0x5B461A => {
                fl_a = eax & 0x8000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B4627; continue; }
                pc = 0x5B4621;
                continue;
            }
            0x5B4621 => {
                self.m.w8(esi.wrapping_add(0xF), ((edx & 0xFF)) as u8);
                self.m.w8(ebx.wrapping_add(0xF), (((edx >> 8) & 0xFF)) as u8);
                pc = 0x5B4627;
                continue;
            }
            0x5B4627 => {
                fl_a = eax & 0x10000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B4634; continue; }
                pc = 0x5B462E;
                continue;
            }
            0x5B462E => {
                self.m.w8(esi.wrapping_add(0x10), ((edx & 0xFF)) as u8);
                self.m.w8(ebx.wrapping_add(0x10), (((edx >> 8) & 0xFF)) as u8);
                pc = 0x5B4634;
                continue;
            }
            0x5B4634 => {
                fl_a = eax & 0x20000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B4641; continue; }
                pc = 0x5B463B;
                continue;
            }
            0x5B463B => {
                self.m.w8(esi.wrapping_add(0x11), ((edx & 0xFF)) as u8);
                self.m.w8(ebx.wrapping_add(0x11), (((edx >> 8) & 0xFF)) as u8);
                pc = 0x5B4641;
                continue;
            }
            0x5B4641 => {
                fl_a = eax & 0x40000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B464E; continue; }
                pc = 0x5B4648;
                continue;
            }
            0x5B4648 => {
                self.m.w8(esi.wrapping_add(0x12), ((edx & 0xFF)) as u8);
                self.m.w8(ebx.wrapping_add(0x12), (((edx >> 8) & 0xFF)) as u8);
                pc = 0x5B464E;
                continue;
            }
            0x5B464E => {
                fl_a = eax & 0x80000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B465B; continue; }
                pc = 0x5B4655;
                continue;
            }
            0x5B4655 => {
                self.m.w8(esi.wrapping_add(0x13), ((edx & 0xFF)) as u8);
                self.m.w8(ebx.wrapping_add(0x13), (((edx >> 8) & 0xFF)) as u8);
                pc = 0x5B465B;
                continue;
            }
            0x5B465B => {
                fl_a = eax & 0x100000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B4668; continue; }
                pc = 0x5B4662;
                continue;
            }
            0x5B4662 => {
                self.m.w8(esi.wrapping_add(0x14), ((edx & 0xFF)) as u8);
                self.m.w8(ebx.wrapping_add(0x14), (((edx >> 8) & 0xFF)) as u8);
                pc = 0x5B4668;
                continue;
            }
            0x5B4668 => {
                fl_a = eax & 0x200000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B4675; continue; }
                pc = 0x5B466F;
                continue;
            }
            0x5B466F => {
                self.m.w8(esi.wrapping_add(0x15), ((edx & 0xFF)) as u8);
                self.m.w8(ebx.wrapping_add(0x15), (((edx >> 8) & 0xFF)) as u8);
                pc = 0x5B4675;
                continue;
            }
            0x5B4675 => {
                fl_a = eax & 0x400000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B4682; continue; }
                pc = 0x5B467C;
                continue;
            }
            0x5B467C => {
                self.m.w8(esi.wrapping_add(0x16), ((edx & 0xFF)) as u8);
                self.m.w8(ebx.wrapping_add(0x16), (((edx >> 8) & 0xFF)) as u8);
                pc = 0x5B4682;
                continue;
            }
            0x5B4682 => {
                fl_a = eax & 0x800000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B468F; continue; }
                pc = 0x5B4689;
                continue;
            }
            0x5B4689 => {
                self.m.w8(esi.wrapping_add(0x17), ((edx & 0xFF)) as u8);
                self.m.w8(ebx.wrapping_add(0x17), (((edx >> 8) & 0xFF)) as u8);
                pc = 0x5B468F;
                continue;
            }
            0x5B468F => {
                fl_a = eax & 0x1000000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B469C; continue; }
                pc = 0x5B4696;
                continue;
            }
            0x5B4696 => {
                self.m.w8(esi.wrapping_add(0x18), ((edx & 0xFF)) as u8);
                self.m.w8(ebx.wrapping_add(0x18), (((edx >> 8) & 0xFF)) as u8);
                pc = 0x5B469C;
                continue;
            }
            0x5B469C => {
                fl_a = eax & 0x2000000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B46A9; continue; }
                pc = 0x5B46A3;
                continue;
            }
            0x5B46A3 => {
                self.m.w8(esi.wrapping_add(0x19), ((edx & 0xFF)) as u8);
                self.m.w8(ebx.wrapping_add(0x19), (((edx >> 8) & 0xFF)) as u8);
                pc = 0x5B46A9;
                continue;
            }
            0x5B46A9 => {
                fl_a = eax & 0x4000000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B46B6; continue; }
                pc = 0x5B46B0;
                continue;
            }
            0x5B46B0 => {
                self.m.w8(esi.wrapping_add(0x1A), ((edx & 0xFF)) as u8);
                self.m.w8(ebx.wrapping_add(0x1A), (((edx >> 8) & 0xFF)) as u8);
                pc = 0x5B46B6;
                continue;
            }
            0x5B46B6 => {
                fl_a = eax & 0x8000000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B46C3; continue; }
                pc = 0x5B46BD;
                continue;
            }
            0x5B46BD => {
                self.m.w8(esi.wrapping_add(0x1B), ((edx & 0xFF)) as u8);
                self.m.w8(ebx.wrapping_add(0x1B), (((edx >> 8) & 0xFF)) as u8);
                pc = 0x5B46C3;
                continue;
            }
            0x5B46C3 => {
                fl_a = eax & 0x10000000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B46D0; continue; }
                pc = 0x5B46CA;
                continue;
            }
            0x5B46CA => {
                self.m.w8(esi.wrapping_add(0x1C), ((edx & 0xFF)) as u8);
                self.m.w8(ebx.wrapping_add(0x1C), (((edx >> 8) & 0xFF)) as u8);
                pc = 0x5B46D0;
                continue;
            }
            0x5B46D0 => {
                fl_a = eax & 0x20000000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B46DD; continue; }
                pc = 0x5B46D7;
                continue;
            }
            0x5B46D7 => {
                self.m.w8(esi.wrapping_add(0x1D), ((edx & 0xFF)) as u8);
                self.m.w8(ebx.wrapping_add(0x1D), (((edx >> 8) & 0xFF)) as u8);
                pc = 0x5B46DD;
                continue;
            }
            0x5B46DD => {
                fl_a = eax & 0x40000000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B46EA; continue; }
                pc = 0x5B46E4;
                continue;
            }
            0x5B46E4 => {
                self.m.w8(esi.wrapping_add(0x1E), ((edx & 0xFF)) as u8);
                self.m.w8(ebx.wrapping_add(0x1E), (((edx >> 8) & 0xFF)) as u8);
                pc = 0x5B46EA;
                continue;
            }
            0x5B46EA => {
                fl_a = eax & 0x80000000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B46F7; continue; }
                pc = 0x5B46F1;
                continue;
            }
            0x5B46F1 => {
                self.m.w8(esi.wrapping_add(0x1F), ((edx & 0xFF)) as u8);
                self.m.w8(ebx.wrapping_add(0x1F), (((edx >> 8) & 0xFF)) as u8);
                pc = 0x5B46F7;
                continue;
            }
            0x5B46F7 => {
                let addo = 4;
                edi = edi.wrapping_add(4);
                fl_a = edi; fl_b = addo;
                let addo = 0x20;
                esi = esi.wrapping_add(0x20);
                fl_a = esi; fl_b = addo;
                let addo = 0x20;
                ebx = ebx.wrapping_add(0x20);
                fl_a = ebx; fl_b = addo;
                let addo = 4;
                ebp = ebp.wrapping_add(4);
                fl_a = ebp; fl_b = addo;
                ecx = ecx.wrapping_sub(1);
                fl_a = ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x5B454C; continue; }
                pc = 0x5B470A;
                continue;
            }
            0x5B470A => {
                for k in 0..8 { let v = self.m.r32(esp); esp = esp.wrapping_add(4); match k { 0 => edi = v, 1 => esi = v, 2 => ebp = v, 4 => ebx = v, 5 => edx = v, 6 => ecx = v, 7 => eax = v, _ => {} } }
                eax = 1;
                esp = esp.wrapping_add(0x30);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5b4713 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5b4713(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5B4713, 0);
        let mut pc = 0x5B4713u32;
        loop {
            match pc {
            0x5B4713 => {
                { let t = esp; for v in [eax, ecx, edx, ebx, t, ebp, esi, edi] { esp = esp.wrapping_sub(4); self.m.w32(esp, v); } }
                edi = self.m.r32(esp.wrapping_add(0x24));
                esi = self.m.r32(esp.wrapping_add(0x28));
                ebp = self.m.r32(esp.wrapping_add(0x44));
                edx = self.m.r32(esp.wrapping_add(0x30));
                ecx = self.m.r32(esp.wrapping_add(0x40));
                ebx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5B472A;
                continue;
            }
            0x5B472A => {
                eax = self.m.r32(edi);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5B4910; continue; }
                pc = 0x5B4734;
                continue;
            }
            0x5B4734 => {
                eax = !eax;
                if fl_a == 0 { pc = 0x5B48DF; continue; }
                pc = 0x5B473C;
                continue;
            }
            0x5B473C => {
                fl_a = eax & 1; fl_b = 0;
                if fl_a != 0 { pc = 0x5B4748; continue; }
                pc = 0x5B4743;
                continue;
            }
            0x5B4743 => {
                self.m.w8(esi, ((ebx & 0xFF)) as u8);
                self.m.w8(ebp, ((ebx & 0xFF)) as u8);
                pc = 0x5B4748;
                continue;
            }
            0x5B4748 => {
                fl_a = eax & 2; fl_b = 0;
                if fl_a != 0 { pc = 0x5B4755; continue; }
                pc = 0x5B474F;
                continue;
            }
            0x5B474F => {
                self.m.w8(esi.wrapping_add(1), ((ebx & 0xFF)) as u8);
                self.m.w8(ebp.wrapping_add(1), ((ebx & 0xFF)) as u8);
                pc = 0x5B4755;
                continue;
            }
            0x5B4755 => {
                fl_a = eax & 4; fl_b = 0;
                if fl_a != 0 { pc = 0x5B4762; continue; }
                pc = 0x5B475C;
                continue;
            }
            0x5B475C => {
                self.m.w8(esi.wrapping_add(2), ((ebx & 0xFF)) as u8);
                self.m.w8(ebp.wrapping_add(2), ((ebx & 0xFF)) as u8);
                pc = 0x5B4762;
                continue;
            }
            0x5B4762 => {
                fl_a = eax & 8; fl_b = 0;
                if fl_a != 0 { pc = 0x5B476F; continue; }
                pc = 0x5B4769;
                continue;
            }
            0x5B4769 => {
                self.m.w8(esi.wrapping_add(3), ((ebx & 0xFF)) as u8);
                self.m.w8(ebp.wrapping_add(3), ((ebx & 0xFF)) as u8);
                pc = 0x5B476F;
                continue;
            }
            0x5B476F => {
                fl_a = eax & 0x10; fl_b = 0;
                if fl_a != 0 { pc = 0x5B477C; continue; }
                pc = 0x5B4776;
                continue;
            }
            0x5B4776 => {
                self.m.w8(esi.wrapping_add(4), ((ebx & 0xFF)) as u8);
                self.m.w8(ebp.wrapping_add(4), ((ebx & 0xFF)) as u8);
                pc = 0x5B477C;
                continue;
            }
            0x5B477C => {
                fl_a = eax & 0x20; fl_b = 0;
                if fl_a != 0 { pc = 0x5B4789; continue; }
                pc = 0x5B4783;
                continue;
            }
            0x5B4783 => {
                self.m.w8(esi.wrapping_add(5), ((ebx & 0xFF)) as u8);
                self.m.w8(ebp.wrapping_add(5), ((ebx & 0xFF)) as u8);
                pc = 0x5B4789;
                continue;
            }
            0x5B4789 => {
                fl_a = eax & 0x40; fl_b = 0;
                if fl_a != 0 { pc = 0x5B4796; continue; }
                pc = 0x5B4790;
                continue;
            }
            0x5B4790 => {
                self.m.w8(esi.wrapping_add(6), ((ebx & 0xFF)) as u8);
                self.m.w8(ebp.wrapping_add(6), ((ebx & 0xFF)) as u8);
                pc = 0x5B4796;
                continue;
            }
            0x5B4796 => {
                fl_a = eax & 0x80; fl_b = 0;
                if fl_a != 0 { pc = 0x5B47A3; continue; }
                pc = 0x5B479D;
                continue;
            }
            0x5B479D => {
                self.m.w8(esi.wrapping_add(7), ((ebx & 0xFF)) as u8);
                self.m.w8(ebp.wrapping_add(7), ((ebx & 0xFF)) as u8);
                pc = 0x5B47A3;
                continue;
            }
            0x5B47A3 => {
                fl_a = eax & 0x100; fl_b = 0;
                if fl_a != 0 { pc = 0x5B47B0; continue; }
                pc = 0x5B47AA;
                continue;
            }
            0x5B47AA => {
                self.m.w8(esi.wrapping_add(8), ((ebx & 0xFF)) as u8);
                self.m.w8(ebp.wrapping_add(8), ((ebx & 0xFF)) as u8);
                pc = 0x5B47B0;
                continue;
            }
            0x5B47B0 => {
                fl_a = eax & 0x200; fl_b = 0;
                if fl_a != 0 { pc = 0x5B47BD; continue; }
                pc = 0x5B47B7;
                continue;
            }
            0x5B47B7 => {
                self.m.w8(esi.wrapping_add(9), ((ebx & 0xFF)) as u8);
                self.m.w8(ebp.wrapping_add(9), ((ebx & 0xFF)) as u8);
                pc = 0x5B47BD;
                continue;
            }
            0x5B47BD => {
                fl_a = eax & 0x400; fl_b = 0;
                if fl_a != 0 { pc = 0x5B47CA; continue; }
                pc = 0x5B47C4;
                continue;
            }
            0x5B47C4 => {
                self.m.w8(esi.wrapping_add(0xA), ((ebx & 0xFF)) as u8);
                self.m.w8(ebp.wrapping_add(0xA), ((ebx & 0xFF)) as u8);
                pc = 0x5B47CA;
                continue;
            }
            0x5B47CA => {
                fl_a = eax & 0x800; fl_b = 0;
                if fl_a != 0 { pc = 0x5B47D7; continue; }
                pc = 0x5B47D1;
                continue;
            }
            0x5B47D1 => {
                self.m.w8(esi.wrapping_add(0xB), ((ebx & 0xFF)) as u8);
                self.m.w8(ebp.wrapping_add(0xB), ((ebx & 0xFF)) as u8);
                pc = 0x5B47D7;
                continue;
            }
            0x5B47D7 => {
                fl_a = eax & 0x1000; fl_b = 0;
                if fl_a != 0 { pc = 0x5B47E4; continue; }
                pc = 0x5B47DE;
                continue;
            }
            0x5B47DE => {
                self.m.w8(esi.wrapping_add(0xC), ((ebx & 0xFF)) as u8);
                self.m.w8(ebp.wrapping_add(0xC), ((ebx & 0xFF)) as u8);
                pc = 0x5B47E4;
                continue;
            }
            0x5B47E4 => {
                fl_a = eax & 0x2000; fl_b = 0;
                if fl_a != 0 { pc = 0x5B47F1; continue; }
                pc = 0x5B47EB;
                continue;
            }
            0x5B47EB => {
                self.m.w8(esi.wrapping_add(0xD), ((ebx & 0xFF)) as u8);
                self.m.w8(ebp.wrapping_add(0xD), ((ebx & 0xFF)) as u8);
                pc = 0x5B47F1;
                continue;
            }
            0x5B47F1 => {
                fl_a = eax & 0x4000; fl_b = 0;
                if fl_a != 0 { pc = 0x5B47FE; continue; }
                pc = 0x5B47F8;
                continue;
            }
            0x5B47F8 => {
                self.m.w8(esi.wrapping_add(0xE), ((ebx & 0xFF)) as u8);
                self.m.w8(ebp.wrapping_add(0xE), ((ebx & 0xFF)) as u8);
                pc = 0x5B47FE;
                continue;
            }
            0x5B47FE => {
                fl_a = eax & 0x8000; fl_b = 0;
                if fl_a != 0 { pc = 0x5B480B; continue; }
                pc = 0x5B4805;
                continue;
            }
            0x5B4805 => {
                self.m.w8(esi.wrapping_add(0xF), ((ebx & 0xFF)) as u8);
                self.m.w8(ebp.wrapping_add(0xF), ((ebx & 0xFF)) as u8);
                pc = 0x5B480B;
                continue;
            }
            0x5B480B => {
                fl_a = eax & 0x10000; fl_b = 0;
                if fl_a != 0 { pc = 0x5B4818; continue; }
                pc = 0x5B4812;
                continue;
            }
            0x5B4812 => {
                self.m.w8(esi.wrapping_add(0x10), ((ebx & 0xFF)) as u8);
                self.m.w8(ebp.wrapping_add(0x10), ((ebx & 0xFF)) as u8);
                pc = 0x5B4818;
                continue;
            }
            0x5B4818 => {
                fl_a = eax & 0x20000; fl_b = 0;
                if fl_a != 0 { pc = 0x5B4825; continue; }
                pc = 0x5B481F;
                continue;
            }
            0x5B481F => {
                self.m.w8(esi.wrapping_add(0x11), ((ebx & 0xFF)) as u8);
                self.m.w8(ebp.wrapping_add(0x11), ((ebx & 0xFF)) as u8);
                pc = 0x5B4825;
                continue;
            }
            0x5B4825 => {
                fl_a = eax & 0x40000; fl_b = 0;
                if fl_a != 0 { pc = 0x5B4832; continue; }
                pc = 0x5B482C;
                continue;
            }
            0x5B482C => {
                self.m.w8(esi.wrapping_add(0x12), ((ebx & 0xFF)) as u8);
                self.m.w8(ebp.wrapping_add(0x12), ((ebx & 0xFF)) as u8);
                pc = 0x5B4832;
                continue;
            }
            0x5B4832 => {
                fl_a = eax & 0x80000; fl_b = 0;
                if fl_a != 0 { pc = 0x5B483F; continue; }
                pc = 0x5B4839;
                continue;
            }
            0x5B4839 => {
                self.m.w8(esi.wrapping_add(0x13), ((ebx & 0xFF)) as u8);
                self.m.w8(ebp.wrapping_add(0x13), ((ebx & 0xFF)) as u8);
                pc = 0x5B483F;
                continue;
            }
            0x5B483F => {
                fl_a = eax & 0x100000; fl_b = 0;
                if fl_a != 0 { pc = 0x5B484C; continue; }
                pc = 0x5B4846;
                continue;
            }
            0x5B4846 => {
                self.m.w8(esi.wrapping_add(0x14), ((ebx & 0xFF)) as u8);
                self.m.w8(ebp.wrapping_add(0x14), ((ebx & 0xFF)) as u8);
                pc = 0x5B484C;
                continue;
            }
            0x5B484C => {
                fl_a = eax & 0x200000; fl_b = 0;
                if fl_a != 0 { pc = 0x5B4859; continue; }
                pc = 0x5B4853;
                continue;
            }
            0x5B4853 => {
                self.m.w8(esi.wrapping_add(0x15), ((ebx & 0xFF)) as u8);
                self.m.w8(ebp.wrapping_add(0x15), ((ebx & 0xFF)) as u8);
                pc = 0x5B4859;
                continue;
            }
            0x5B4859 => {
                fl_a = eax & 0x400000; fl_b = 0;
                if fl_a != 0 { pc = 0x5B4866; continue; }
                pc = 0x5B4860;
                continue;
            }
            0x5B4860 => {
                self.m.w8(esi.wrapping_add(0x16), ((ebx & 0xFF)) as u8);
                self.m.w8(ebp.wrapping_add(0x16), ((ebx & 0xFF)) as u8);
                pc = 0x5B4866;
                continue;
            }
            0x5B4866 => {
                fl_a = eax & 0x800000; fl_b = 0;
                if fl_a != 0 { pc = 0x5B4873; continue; }
                pc = 0x5B486D;
                continue;
            }
            0x5B486D => {
                self.m.w8(esi.wrapping_add(0x17), ((ebx & 0xFF)) as u8);
                self.m.w8(ebp.wrapping_add(0x17), ((ebx & 0xFF)) as u8);
                pc = 0x5B4873;
                continue;
            }
            0x5B4873 => {
                fl_a = eax & 0x1000000; fl_b = 0;
                if fl_a != 0 { pc = 0x5B4880; continue; }
                pc = 0x5B487A;
                continue;
            }
            0x5B487A => {
                self.m.w8(esi.wrapping_add(0x18), ((ebx & 0xFF)) as u8);
                self.m.w8(ebp.wrapping_add(0x18), ((ebx & 0xFF)) as u8);
                pc = 0x5B4880;
                continue;
            }
            0x5B4880 => {
                fl_a = eax & 0x2000000; fl_b = 0;
                if fl_a != 0 { pc = 0x5B488D; continue; }
                pc = 0x5B4887;
                continue;
            }
            0x5B4887 => {
                self.m.w8(esi.wrapping_add(0x19), ((ebx & 0xFF)) as u8);
                self.m.w8(ebp.wrapping_add(0x19), ((ebx & 0xFF)) as u8);
                pc = 0x5B488D;
                continue;
            }
            0x5B488D => {
                fl_a = eax & 0x4000000; fl_b = 0;
                if fl_a != 0 { pc = 0x5B489A; continue; }
                pc = 0x5B4894;
                continue;
            }
            0x5B4894 => {
                self.m.w8(esi.wrapping_add(0x1A), ((ebx & 0xFF)) as u8);
                self.m.w8(ebp.wrapping_add(0x1A), ((ebx & 0xFF)) as u8);
                pc = 0x5B489A;
                continue;
            }
            0x5B489A => {
                fl_a = eax & 0x8000000; fl_b = 0;
                if fl_a != 0 { pc = 0x5B48A7; continue; }
                pc = 0x5B48A1;
                continue;
            }
            0x5B48A1 => {
                self.m.w8(esi.wrapping_add(0x1B), ((ebx & 0xFF)) as u8);
                self.m.w8(ebp.wrapping_add(0x1B), ((ebx & 0xFF)) as u8);
                pc = 0x5B48A7;
                continue;
            }
            0x5B48A7 => {
                fl_a = eax & 0x10000000; fl_b = 0;
                if fl_a != 0 { pc = 0x5B48B4; continue; }
                pc = 0x5B48AE;
                continue;
            }
            0x5B48AE => {
                self.m.w8(esi.wrapping_add(0x1C), ((ebx & 0xFF)) as u8);
                self.m.w8(ebp.wrapping_add(0x1C), ((ebx & 0xFF)) as u8);
                pc = 0x5B48B4;
                continue;
            }
            0x5B48B4 => {
                fl_a = eax & 0x20000000; fl_b = 0;
                if fl_a != 0 { pc = 0x5B48C1; continue; }
                pc = 0x5B48BB;
                continue;
            }
            0x5B48BB => {
                self.m.w8(esi.wrapping_add(0x1D), ((ebx & 0xFF)) as u8);
                self.m.w8(ebp.wrapping_add(0x1D), ((ebx & 0xFF)) as u8);
                pc = 0x5B48C1;
                continue;
            }
            0x5B48C1 => {
                fl_a = eax & 0x40000000; fl_b = 0;
                if fl_a != 0 { pc = 0x5B48CE; continue; }
                pc = 0x5B48C8;
                continue;
            }
            0x5B48C8 => {
                self.m.w8(esi.wrapping_add(0x1E), ((ebx & 0xFF)) as u8);
                self.m.w8(ebp.wrapping_add(0x1E), ((ebx & 0xFF)) as u8);
                pc = 0x5B48CE;
                continue;
            }
            0x5B48CE => {
                fl_a = eax & 0x80000000; fl_b = 0;
                if fl_a != 0 { pc = 0x5B48DB; continue; }
                pc = 0x5B48D5;
                continue;
            }
            0x5B48D5 => {
                self.m.w8(esi.wrapping_add(0x1F), ((ebx & 0xFF)) as u8);
                self.m.w8(ebp.wrapping_add(0x1F), ((ebx & 0xFF)) as u8);
                pc = 0x5B48DB;
                continue;
            }
            0x5B48DB => {
                { let v = (self.m.r32(edx) & eax); self.m.w32(edx, v); }
                fl_a = self.m.r32(edx); fl_b = 0;
                pc = 0x5B4910;
                continue;
            }
            0x5B48DF => {
                self.m.w32(esi, (ebx));
                self.m.w32(esi.wrapping_add(4), (ebx));
                self.m.w32(esi.wrapping_add(8), (ebx));
                self.m.w32(esi.wrapping_add(0xC), (ebx));
                self.m.w32(esi.wrapping_add(0x10), (ebx));
                self.m.w32(esi.wrapping_add(0x14), (ebx));
                self.m.w32(esi.wrapping_add(0x18), (ebx));
                self.m.w32(esi.wrapping_add(0x1C), (ebx));
                self.m.w32(ebp, (ebx));
                self.m.w32(ebp.wrapping_add(4), (ebx));
                self.m.w32(ebp.wrapping_add(8), (ebx));
                self.m.w32(ebp.wrapping_add(0xC), (ebx));
                self.m.w32(ebp.wrapping_add(0x10), (ebx));
                self.m.w32(ebp.wrapping_add(0x14), (ebx));
                self.m.w32(ebp.wrapping_add(0x18), (ebx));
                self.m.w32(ebp.wrapping_add(0x1C), (ebx));
                self.m.w32(edx, (ebx));
                pc = 0x5B4910;
                continue;
            }
            0x5B4910 => {
                let addo = 4;
                edi = edi.wrapping_add(4);
                fl_a = edi; fl_b = addo;
                let addo = 0x20;
                esi = esi.wrapping_add(0x20);
                fl_a = esi; fl_b = addo;
                let addo = 0x20;
                ebp = ebp.wrapping_add(0x20);
                fl_a = ebp; fl_b = addo;
                let addo = 4;
                edx = edx.wrapping_add(4);
                fl_a = edx; fl_b = addo;
                ecx = ecx.wrapping_sub(1);
                fl_a = ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x5B472A; continue; }
                pc = 0x5B4923;
                continue;
            }
            0x5B4923 => {
                for k in 0..8 { let v = self.m.r32(esp); esp = esp.wrapping_add(4); match k { 0 => edi = v, 1 => esi = v, 2 => ebp = v, 4 => ebx = v, 5 => edx = v, 6 => ecx = v, 7 => eax = v, _ => {} } }
                eax = 1;
                esp = esp.wrapping_add(0x30);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5b6083 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5b6083(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5B6083, 0);
        let mut pc = 0x5B6083u32;
        loop {
            match pc {
            0x5B6083 => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

}
