//! Part of wagen.rs (generated: do not edit).

use crate::wa::call::Regs;
use crate::wa::{Gap, Wa};

impl Wa {
    /// WA 0x470680 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_470680(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x470680, 0);
        let mut pc = 0x470680u32;
        loop {
            match pc {
            0x470680 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(8));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                eax = self.m.r32(edi);
                edx = self.m.r32(eax.wrapping_sub(8));
                fl_a = eax; fl_b = 0x10;
                eax = eax.wrapping_sub(0x10);
                ecx = 1;
                fl_a = ecx; fl_b = self.m.r32(eax.wrapping_add(0xC));
                ecx = ecx.wrapping_sub(self.m.r32(eax.wrapping_add(0xC)));
                fl_a = edx; fl_b = esi;
                edx = edx.wrapping_sub(esi);
                ecx = ecx | edx;
                fl_a = ecx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x4706A6; continue; }
                pc = 0x47069E;
                continue;
            }
            0x47069E => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4706A6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_401f40(&mut r) { self.gen_bt.push(0x4706A6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x470680, 0x4706A6);
                pc = 0x4706A6;
                continue;
            }
            0x4706A6 => {
                fl_a = esi & esi; fl_b = 0;
                eax = self.m.r32(edi);
                if (fl_a as i32) < 0 { pc = 0x4706BF; continue; }
                pc = 0x4706AC;
                continue;
            }
            0x4706AC => {
                fl_a = esi; fl_b = self.m.r32(eax.wrapping_sub(8));
                if (fl_a as i32) > (fl_b as i32) { pc = 0x4706BF; continue; }
                pc = 0x4706B1;
                continue;
            }
            0x4706B1 => {
                self.m.w32(eax.wrapping_sub(0xC), (esi));
                ecx = self.m.r32(edi);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w8(esi.wrapping_add(ecx.wrapping_mul(1)), (0) as u8);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4706BF => {
                { let v = 0x80070057; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4706C9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_401090(&mut r) { self.gen_bt.push(0x4706C9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x470680, 0x4706C9);
                return Err(Gap::Insn(0x4706C9));
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x471fb0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_471fb0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x471FB0, 0);
        let mut pc = 0x471FB0u32;
        loop {
            match pc {
            0x471FB0 => {
                fl_a = self.m.r32(0x7C0520); fl_b = 0;
                if fl_a == fl_b { pc = 0x471FDB; continue; }
                pc = 0x471FB9;
                continue;
            }
            0x471FB9 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x471FBE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4eb8b0(&mut r) { self.gen_bt.push(0x471FBE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x471FB0, 0x471FBE);
                fl_a = (((self.m.r8(0x7C0A14) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x471FDB; continue; }
                pc = 0x471FC7;
                continue;
            }
            0x471FC7 => {
                eax = (self.m.r8(0x7C0A15) as u32);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = 0x872880;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x471FDA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_42a830(&mut r) { self.gen_bt.push(0x471FDA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x471FB0, 0x471FDA);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x471FDB;
                continue;
            }
            0x471FDB => {
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

}
