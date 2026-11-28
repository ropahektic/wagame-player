//! Part of wagen.rs (generated: do not edit).

use crate::wa::call::Regs;
use crate::wa::{Gap, Wa};

impl Wa {
    /// WA 0x4eb8b0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4eb8b0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4EB8B0, 0);
        let mut pc = 0x4EB8B0u32;
        loop {
            match pc {
            0x4EB8B0 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = self.m.r32(0x7C0520); fl_b = 0;
                if fl_a == fl_b { pc = 0x4EB8F4; continue; }
                pc = 0x4EB8BA;
                continue;
            }
            0x4EB8BA => {
                fl_a = (((self.m.r8(0x7C0A16) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x4EB8F4; continue; }
                pc = 0x4EB8C3;
                continue;
            }
            0x4EB8C3 => {
                eax = self.m.r32(0x88E47C);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x4EB8DE; continue; }
                pc = 0x4EB8CC;
                continue;
            }
            0x4EB8CC => {
                ecx = self.m.r32(0x79D6D4);
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x58));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4EB8D9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4EB8D9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EB8B0, 0x4EB8D9);
                self.m.w32(0x88E47C, (eax));
                pc = 0x4EB8DE;
                continue;
            }
            0x4EB8DE => {
                ecx = self.m.r32(0x79D6D4);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ecx);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x60));
                edx = esp.wrapping_add(0xC);
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4EB8F3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4EB8F3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EB8B0, 0x4EB8F3);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x4EB8F4;
                continue;
            }
            0x4EB8F4 => {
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

}
