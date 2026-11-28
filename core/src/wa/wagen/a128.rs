//! Part of wagen.rs (generated: do not edit).

use crate::wa::call::Regs;
use crate::wa::{Gap, Wa};

impl Wa {
    /// WA 0x4a39f0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4a39f0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4A39F0, 0);
        let mut pc = 0x4A39F0u32;
        loop {
            match pc {
            0x4A39F0 => {
                ecx = self.m.r32(0x7A0EE0);
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x4A3A0D; continue; }
                pc = 0x4A39FA;
                continue;
            }
            0x4A39FA => {
                eax = self.m.r32(ecx.wrapping_add(8));
                fl_a = self.m.r32(eax.wrapping_add(edx.wrapping_mul(4))); fl_b = 0;
                eax = eax.wrapping_add(edx.wrapping_mul(4));
                if fl_a == fl_b { pc = 0x4A3A0D; continue; }
                pc = 0x4A3A06;
                continue;
            }
            0x4A3A06 => {
                ecx = self.m.r32(ecx.wrapping_add(4));
                let addo = self.m.r32(eax);
                ecx = ecx.wrapping_add(self.m.r32(eax));
                fl_a = ecx; fl_b = addo;
                pc = 0x4A3A31;
                continue;
            }
            0x4A3A0D => {
                ecx = self.m.r32(0x7A0EDC);
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x4A3A2A; continue; }
                pc = 0x4A3A17;
                continue;
            }
            0x4A3A17 => {
                eax = self.m.r32(ecx.wrapping_add(8));
                fl_a = self.m.r32(eax.wrapping_add(edx.wrapping_mul(4))); fl_b = 0;
                eax = eax.wrapping_add(edx.wrapping_mul(4));
                if fl_a == fl_b { pc = 0x4A3A2A; continue; }
                pc = 0x4A3A23;
                continue;
            }
            0x4A3A23 => {
                ecx = self.m.r32(ecx.wrapping_add(4));
                let addo = self.m.r32(eax);
                ecx = ecx.wrapping_add(self.m.r32(eax));
                fl_a = ecx; fl_b = addo;
                pc = 0x4A3A31;
                continue;
            }
            0x4A3A2A => {
                ecx = self.m.r32(edx.wrapping_mul(4).wrapping_add(0x697708));
                pc = 0x4A3A31;
                continue;
            }
            0x4A3A31 => {
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x4A3A4A; continue; }
                pc = 0x4A3A35;
                continue;
            }
            0x4A3A35 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0xC));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4A3A42);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_401ea0(&mut r) { self.gen_bt.push(0x4A3A42); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4A39F0, 0x4A3A42);
                eax = 1;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4A3A4A => {
                eax = ecx;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax.wrapping_add(1);
                pc = 0x4A3A50;
                continue;
            }
            0x4A3A50 => {
                edx = (edx & !0xFF) | (((self.m.r8(eax) as u32)) & 0xFF);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = (((edx & 0xFF) & (edx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x4A3A50; continue; }
                pc = 0x4A3A59;
                continue;
            }
            0x4A3A59 => {
                fl_a = eax; fl_b = esi;
                eax = eax.wrapping_sub(esi);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0xC));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4A3A67);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_401ea0(&mut r) { self.gen_bt.push(0x4A3A67); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4A39F0, 0x4A3A67);
                eax = 1;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

}
