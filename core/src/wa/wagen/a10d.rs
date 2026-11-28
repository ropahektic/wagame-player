//! Part of wagen.rs (generated: do not edit).

use crate::wa::call::Regs;
use crate::wa::{Gap, Wa};

impl Wa {
    /// WA 0x437500 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_437500(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x437500, 0);
        let mut pc = 0x437500u32;
        loop {
            match pc {
            0x437500 => {
                let addo = 0x15B0B205;
                eax = eax.wrapping_add(0x15B0B205);
                fl_a = eax; fl_b = addo;
                eax = eax.wrapping_mul(0xADB0E519);
                fl_a = eax; fl_b = 0x78D87C6F;
                if fl_a > fl_b { pc = 0x437676; continue; }
                pc = 0x437516;
                continue;
            }
            0x437516 => {
                if fl_a == fl_b { pc = 0x437670; continue; }
                pc = 0x43751C;
                continue;
            }
            0x43751C => {
                fl_a = eax; fl_b = 0x32C15FE4;
                if fl_a > fl_b { pc = 0x4375D8; continue; }
                pc = 0x437527;
                continue;
            }
            0x437527 => {
                if fl_a == fl_b { pc = 0x4375D2; continue; }
                pc = 0x43752D;
                continue;
            }
            0x43752D => {
                fl_a = eax; fl_b = 0x28EED670;
                if fl_a > fl_b { pc = 0x437587; continue; }
                pc = 0x437534;
                continue;
            }
            0x437534 => {
                if fl_a == fl_b { pc = 0x437581; continue; }
                pc = 0x437536;
                continue;
            }
            0x437536 => {
                fl_a = eax; fl_b = 0x50CECB7;
                if fl_a > fl_b { pc = 0x437563; continue; }
                pc = 0x43753D;
                continue;
            }
            0x43753D => {
                if fl_a == fl_b { pc = 0x43755D; continue; }
                pc = 0x43753F;
                continue;
            }
            0x43753F => {
                fl_a = eax; fl_b = 0xF8EA59;
                if fl_a == fl_b { pc = 0x437557; continue; }
                pc = 0x437546;
                continue;
            }
            0x437546 => {
                fl_a = eax; fl_b = 0x1A006F5;
                if fl_a != fl_b { pc = 0x4377D5; continue; }
                pc = 0x437551;
                continue;
            }
            0x437551 => {
                eax = 0x9DD3F852;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x437557 => {
                eax = 0xD240F;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x43755D => {
                eax = 0x239A44A2;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x437563 => {
                fl_a = eax; fl_b = 0x1208D7FF;
                if fl_a == fl_b { pc = 0x43757B; continue; }
                pc = 0x43756A;
                continue;
            }
            0x43756A => {
                fl_a = eax; fl_b = 0x1F753354;
                if fl_a != fl_b { pc = 0x4377D5; continue; }
                pc = 0x437575;
                continue;
            }
            0x437575 => {
                eax = 0x5FFE223B;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x43757B => {
                eax = 0xCAB89E84;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x437581 => {
                eax = 0x2C13DC76;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x437587 => {
                fl_a = eax; fl_b = 0x30D88972;
                if fl_a > fl_b { pc = 0x4375B4; continue; }
                pc = 0x43758E;
                continue;
            }
            0x43758E => {
                if fl_a == fl_b { pc = 0x4375AE; continue; }
                pc = 0x437590;
                continue;
            }
            0x437590 => {
                fl_a = eax; fl_b = 0x2CA7BA55;
                if fl_a == fl_b { pc = 0x4375A8; continue; }
                pc = 0x437597;
                continue;
            }
            0x437597 => {
                fl_a = eax; fl_b = 0x2D98B57C;
                if fl_a != fl_b { pc = 0x4377D5; continue; }
                pc = 0x4375A2;
                continue;
            }
            0x4375A2 => {
                eax = 0xD6E6EBB1;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4375A8 => {
                eax = 0xB77865BD;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4375AE => {
                eax = 0xF1CF41EA;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4375B4 => {
                fl_a = eax; fl_b = 0x310CB4BA;
                if fl_a == fl_b { pc = 0x4375CC; continue; }
                pc = 0x4375BB;
                continue;
            }
            0x4375BB => {
                fl_a = eax; fl_b = 0x323A6D31;
                if fl_a != fl_b { pc = 0x4377D5; continue; }
                pc = 0x4375C6;
                continue;
            }
            0x4375C6 => {
                eax = 0xDAD5B652;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4375CC => {
                eax = 0x60721D9D;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4375D2 => {
                eax = 0x2808BD2C;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4375D8 => {
                fl_a = eax; fl_b = 0x53A0DE24;
                if fl_a > fl_b { pc = 0x437632; continue; }
                pc = 0x4375DF;
                continue;
            }
            0x4375DF => {
                if fl_a == fl_b { pc = 0x43762C; continue; }
                pc = 0x4375E1;
                continue;
            }
            0x4375E1 => {
                fl_a = eax; fl_b = 0x3F81A628;
                if fl_a > fl_b { pc = 0x43760E; continue; }
                pc = 0x4375E8;
                continue;
            }
            0x4375E8 => {
                if fl_a == fl_b { pc = 0x437608; continue; }
                pc = 0x4375EA;
                continue;
            }
            0x4375EA => {
                fl_a = eax; fl_b = 0x39DD2AD6;
                if fl_a == fl_b { pc = 0x437602; continue; }
                pc = 0x4375F1;
                continue;
            }
            0x4375F1 => {
                fl_a = eax; fl_b = 0x3C90A01E;
                if fl_a != fl_b { pc = 0x4377D5; continue; }
                pc = 0x4375FC;
                continue;
            }
            0x4375FC => {
                eax = 0xF5145E42;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x437602 => {
                eax = 0x80935894;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x437608 => {
                eax = 0x4DDFF729;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x43760E => {
                fl_a = eax; fl_b = 0x421CD7FC;
                if fl_a == fl_b { pc = 0x437626; continue; }
                pc = 0x437615;
                continue;
            }
            0x437615 => {
                fl_a = eax; fl_b = 0x503276BC;
                if fl_a != fl_b { pc = 0x4377D5; continue; }
                pc = 0x437620;
                continue;
            }
            0x437620 => {
                eax = 0x3795D18E;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x437626 => {
                eax = 0x3769BE39;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x43762C => {
                eax = 0x546B1E06;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x437632 => {
                fl_a = eax; fl_b = 0x6EC8D483;
                if fl_a > fl_b { pc = 0x43765F; continue; }
                pc = 0x437639;
                continue;
            }
            0x437639 => {
                if fl_a == fl_b { pc = 0x437659; continue; }
                pc = 0x43763B;
                continue;
            }
            0x43763B => {
                fl_a = eax; fl_b = 0x6A5FD71D;
                if fl_a == fl_b { pc = 0x437653; continue; }
                pc = 0x437642;
                continue;
            }
            0x437642 => {
                fl_a = eax; fl_b = 0x6B6C6DCD;
                if fl_a != fl_b { pc = 0x4377D5; continue; }
                pc = 0x43764D;
                continue;
            }
            0x43764D => {
                eax = 0x2A821C29;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x437653 => {
                eax = 0x1A37C9AA;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x437659 => {
                eax = 0xD7C55695;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x43765F => {
                fl_a = eax; fl_b = 0x76864490;
                if fl_a != fl_b { pc = 0x4377D5; continue; }
                pc = 0x43766A;
                continue;
            }
            0x43766A => {
                eax = 0x9541BBE1;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x437670 => {
                eax = 0x4B489BAF;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x437676 => {
                fl_a = eax; fl_b = 0xBADB71E5;
                if fl_a > fl_b { pc = 0x43773F; continue; }
                pc = 0x437681;
                continue;
            }
            0x437681 => {
                if fl_a == fl_b { pc = 0x437739; continue; }
                pc = 0x437687;
                continue;
            }
            0x437687 => {
                fl_a = eax; fl_b = 0xA1CE4CD6;
                if fl_a > fl_b { pc = 0x4376EE; continue; }
                pc = 0x43768E;
                continue;
            }
            0x43768E => {
                if fl_a == fl_b { pc = 0x4376E8; continue; }
                pc = 0x437690;
                continue;
            }
            0x437690 => {
                fl_a = eax; fl_b = 0x86B43217;
                if fl_a > fl_b { pc = 0x4376CA; continue; }
                pc = 0x437697;
                continue;
            }
            0x437697 => {
                if fl_a == fl_b { pc = 0x4376C4; continue; }
                pc = 0x437699;
                continue;
            }
            0x437699 => {
                fl_a = eax; fl_b = 0x7C19018D;
                if fl_a == fl_b { pc = 0x4376BE; continue; }
                pc = 0x4376A0;
                continue;
            }
            0x4376A0 => {
                fl_a = eax; fl_b = 0x84A64435;
                if fl_a == fl_b { pc = 0x4376B8; continue; }
                pc = 0x4376A7;
                continue;
            }
            0x4376A7 => {
                fl_a = eax; fl_b = 0x86257F96;
                if fl_a != fl_b { pc = 0x4377D5; continue; }
                pc = 0x4376B2;
                continue;
            }
            0x4376B2 => {
                eax = 0x5C8BCEEC;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4376B8 => {
                eax = 0x9EE826C7;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4376BE => {
                eax = 0xE41CEDD;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4376C4 => {
                eax = 0x9D77248F;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4376CA => {
                fl_a = eax; fl_b = 0x99BFC8CA;
                if fl_a == fl_b { pc = 0x4376E2; continue; }
                pc = 0x4376D1;
                continue;
            }
            0x4376D1 => {
                fl_a = eax; fl_b = 0x9EB845C4;
                if fl_a != fl_b { pc = 0x4377D5; continue; }
                pc = 0x4376DC;
                continue;
            }
            0x4376DC => {
                eax = 0xF755706E;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4376E2 => {
                eax = 0xE533A2CC;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4376E8 => {
                eax = 0xDAFCE725;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4376EE => {
                fl_a = eax; fl_b = 0xB5CF8FC7;
                if fl_a > fl_b { pc = 0x43771B; continue; }
                pc = 0x4376F5;
                continue;
            }
            0x4376F5 => {
                if fl_a == fl_b { pc = 0x437715; continue; }
                pc = 0x4376F7;
                continue;
            }
            0x4376F7 => {
                fl_a = eax; fl_b = 0xA983D36D;
                if fl_a == fl_b { pc = 0x43770F; continue; }
                pc = 0x4376FE;
                continue;
            }
            0x4376FE => {
                fl_a = eax; fl_b = 0xB08553B3;
                if fl_a != fl_b { pc = 0x4377D5; continue; }
                pc = 0x437709;
                continue;
            }
            0x437709 => {
                eax = 0x7E740540;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x43770F => {
                eax = 0xF7E79AC9;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x437715 => {
                eax = 0xEC39C6F0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x43771B => {
                fl_a = eax; fl_b = 0xB5D368D6;
                if fl_a == fl_b { pc = 0x437733; continue; }
                pc = 0x437722;
                continue;
            }
            0x437722 => {
                fl_a = eax; fl_b = 0xB7ACDD46;
                if fl_a != fl_b { pc = 0x4377D5; continue; }
                pc = 0x43772D;
                continue;
            }
            0x43772D => {
                eax = 0x3EB113B1;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x437733 => {
                eax = 0x34E1375;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x437739 => {
                eax = 0x6D499AA6;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x43773F => {
                fl_a = eax; fl_b = 0xE1510C39;
                if fl_a > fl_b { pc = 0x43779E; continue; }
                pc = 0x437746;
                continue;
            }
            0x437746 => {
                if fl_a == fl_b { pc = 0x437798; continue; }
                pc = 0x437748;
                continue;
            }
            0x437748 => {
                fl_a = eax; fl_b = 0xC6FDB326;
                if fl_a > fl_b { pc = 0x43777E; continue; }
                pc = 0x43774F;
                continue;
            }
            0x43774F => {
                if fl_a == fl_b { pc = 0x437778; continue; }
                pc = 0x437751;
                continue;
            }
            0x437751 => {
                fl_a = eax; fl_b = 0xBAF8B2C5;
                if fl_a == fl_b { pc = 0x437772; continue; }
                pc = 0x437758;
                continue;
            }
            0x437758 => {
                fl_a = eax; fl_b = 0xBE5D9493;
                if fl_a == fl_b { pc = 0x43776C; continue; }
                pc = 0x43775F;
                continue;
            }
            0x43775F => {
                fl_a = eax; fl_b = 0xC48F3A23;
                if fl_a != fl_b { pc = 0x4377D5; continue; }
                pc = 0x437766;
                continue;
            }
            0x437766 => {
                eax = 0xD81FC84F;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x43776C => {
                eax = 0xC73640EC;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x437772 => {
                eax = 0x3B582981;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x437778 => {
                eax = 0x73FDFC14;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x43777E => {
                fl_a = eax; fl_b = 0xD4D18FCF;
                if fl_a == fl_b { pc = 0x437792; continue; }
                pc = 0x437785;
                continue;
            }
            0x437785 => {
                fl_a = eax; fl_b = 0xD8F649A9;
                if fl_a != fl_b { pc = 0x4377D5; continue; }
                pc = 0x43778C;
                continue;
            }
            0x43778C => {
                eax = 0xB7C4381F;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x437792 => {
                eax = 0xD16AA175;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x437798 => {
                eax = 0xACF9F6C1;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x43779E => {
                fl_a = eax; fl_b = 0xEA5FD77D;
                if fl_a > fl_b { pc = 0x4377C7; continue; }
                pc = 0x4377A5;
                continue;
            }
            0x4377A5 => {
                if fl_a == fl_b { pc = 0x4377C1; continue; }
                pc = 0x4377A7;
                continue;
            }
            0x4377A7 => {
                fl_a = eax; fl_b = 0xE25557F3;
                if fl_a == fl_b { pc = 0x4377BB; continue; }
                pc = 0x4377AE;
                continue;
            }
            0x4377AE => {
                fl_a = eax; fl_b = 0xE543DD7C;
                if fl_a != fl_b { pc = 0x4377D5; continue; }
                pc = 0x4377B5;
                continue;
            }
            0x4377B5 => {
                eax = 0x730FC9D8;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4377BB => {
                eax = 0x7BE7A45B;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4377C1 => {
                eax = 0x4D0068E1;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4377C7 => {
                fl_a = eax; fl_b = 0xF104526C;
                if fl_a == fl_b { pc = 0x4377DF; continue; }
                pc = 0x4377CE;
                continue;
            }
            0x4377CE => {
                fl_a = eax; fl_b = 0xFB3C50DE;
                if fl_a == fl_b { pc = 0x4377D9; continue; }
                pc = 0x4377D5;
                continue;
            }
            0x4377D5 => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4377D9 => {
                eax = 0xAE8E013;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4377DF => {
                eax = 0x278032FE;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4377f0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4377f0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4377F0, 0);
        let mut pc = 0x4377F0u32;
        loop {
            match pc {
            0x4377F0 => {
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x437810; continue; }
                pc = 0x4377F4;
                continue;
            }
            0x4377F4 => {
                edx = self.m.r32(ecx.wrapping_add(0xC4));
                fl_a = edx & edx; fl_b = 0;
                if fl_a != 0 { pc = 0x437802; continue; }
                pc = 0x4377FE;
                continue;
            }
            0x4377FE => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x43780D;
                continue;
            }
            0x437802 => {
                eax = self.m.r32(ecx.wrapping_add(0xC8));
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (2 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (2 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                pc = 0x43780D;
                continue;
            }
            0x43780D => {
                edx = eax.wrapping_sub(1);
                pc = 0x437810;
                continue;
            }
            0x437810 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ecx.wrapping_add(0xC4));
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x43781F; continue; }
                pc = 0x43781B;
                continue;
            }
            0x43781B => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x43782A;
                continue;
            }
            0x43781F => {
                eax = self.m.r32(ecx.wrapping_add(0xC8));
                fl_a = eax; fl_b = esi;
                eax = eax.wrapping_sub(esi);
                fl_c = (((eax as i32) >> (2 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (2 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                pc = 0x43782A;
                continue;
            }
            0x43782A => {
                fl_a = edx; fl_b = eax;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if (fl_a as i32) < (fl_b as i32) { pc = 0x437831; continue; }
                pc = 0x43782F;
                continue;
            }
            0x43782F => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x437831;
                continue;
            }
            0x437831 => {
                self.m.w32(ecx.wrapping_add(0xD0), (edx));
                self.m.w32(ecx.wrapping_add(0xE0), (0));
                self.m.w32(ecx.wrapping_add(0x148), (edx));
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

}
