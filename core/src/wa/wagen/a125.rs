//! Part of wagen.rs (generated: do not edit).

use crate::wa::call::Regs;
use crate::wa::{Gap, Wa};

impl Wa {
    /// WA 0x4943d0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4943d0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4943D0, 0);
        let mut pc = 0x4943D0u32;
        loop {
            match pc {
            0x4943D0 => {
                eax = self.m.r32(esp.wrapping_add(4));
                fl_a = eax; fl_b = 0xFFFFFFFF;
                if fl_a != fl_b { pc = 0x4943EF; continue; }
                pc = 0x4943D9;
                continue;
            }
            0x4943D9 => {
                eax = self.m.r32(ecx);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x4943F3; continue; }
                pc = 0x4943DF;
                continue;
            }
            0x4943DF => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax.wrapping_add(1);
                pc = 0x4943E3;
                continue;
            }
            0x4943E3 => {
                edx = (edx & !0xFF) | (((self.m.r8(eax) as u32)) & 0xFF);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = (((edx & 0xFF) & (edx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x4943E3; continue; }
                pc = 0x4943EC;
                continue;
            }
            0x4943EC => {
                fl_a = eax; fl_b = esi;
                eax = eax.wrapping_sub(esi);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x4943EF;
                continue;
            }
            0x4943EF => {
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x494406; continue; }
                pc = 0x4943F3;
                continue;
            }
            0x4943F3 => {
                edx = self.m.r32(ecx);
                fl_a = eax; fl_b = self.m.r32(edx.wrapping_sub(8));
                if (fl_a as i32) > (fl_b as i32) { pc = 0x494406; continue; }
                pc = 0x4943FA;
                continue;
            }
            0x4943FA => {
                self.m.w32(edx.wrapping_sub(0xC), (eax));
                ecx = self.m.r32(ecx);
                self.m.w8(eax.wrapping_add(ecx.wrapping_mul(1)), (0) as u8);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x494406 => {
                { let v = 0x80070057; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x494410);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_401090(&mut r) { self.gen_bt.push(0x494410); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4943D0, 0x494410);
                return Err(Gap::Insn(0x494410));
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

}
