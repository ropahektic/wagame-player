//! Part of wagen.rs (generated: do not edit).

use crate::wa::call::Regs;
use crate::wa::{Gap, Wa};

impl Wa {
    /// WA 0x44fa30 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_44fa30(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x44FA30, 0);
        let mut pc = 0x44FA30u32;
        loop {
            match pc {
            0x44FA30 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60AC18; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esp; fl_b = 0x48;
                esp = esp.wrapping_sub(0x48);
                { let v = 0x12; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x6441FC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0xC);
                self.m.w32(esp.wrapping_add(0x24), (0xF));
                self.m.w32(esp.wrapping_add(0x20), (0));
                self.m.w8(esp.wrapping_add(0x10), (0) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x44FA6D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4035a0(&mut r) { self.gen_bt.push(0x44FA6D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x44FA30, 0x44FA6D);
                eax = esp.wrapping_add(4);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x24);
                self.m.w32(esp.wrapping_add(0x54), (0));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x44FA83);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_402180(&mut r) { self.gen_bt.push(0x44FA83); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x44FA30, 0x44FA83);
                { let v = 0x681D70; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x24);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x28), (0x622BDC));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x44FA9A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d8c87(&mut r) { self.gen_bt.push(0x44FA9A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x44FA30, 0x44FA9A);
                return Err(Gap::Insn(0x44FA9A));
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

}
