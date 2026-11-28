//! Part of wagen.rs (generated: do not edit).

use crate::wa::call::Regs;
use crate::wa::{Gap, Wa};

impl Wa {
    /// 0x491530 (EAX theme word, ECX &index; &variant): the theme split
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_491530(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x491530, 0);
        let mut pc = 0x491530u32;
        loop {
            match pc {
            0x491530 => {
                edx = (eax & 0xFFFF);
                self.m.w32(ecx, (edx));
                edx = self.m.r32(esp.wrapping_add(4));
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = 0xFFFFFFFF;
                self.m.w32(edx, (eax));
                if fl_a != fl_b { pc = 0x49154D; continue; }
                pc = 0x491543;
                continue;
            }
            0x491543 => {
                eax = self.m.r32(ecx);
                fl_a = eax; fl_b = 0x1A;
                if fl_a == fl_b { pc = 0x491558; continue; }
                pc = 0x49154A;
                continue;
            }
            0x49154A => {
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x49154D => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x49155D; continue; }
                pc = 0x491551;
                continue;
            }
            0x491551 => {
                eax = self.m.r32(ecx);
                fl_a = eax; fl_b = 0x1A;
                if fl_a < fl_b { pc = 0x49155D; continue; }
                pc = 0x491558;
                continue;
            }
            0x491558 => {
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                self.m.w32(ecx, (eax));
                pc = 0x49155D;
                continue;
            }
            0x49155D => {
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

}
