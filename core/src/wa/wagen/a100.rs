//! Part of wagen.rs (generated: do not edit).

use crate::wa::call::Regs;
use crate::wa::{Gap, Wa};

impl Wa {
    /// WA 0x401090 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_401090(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x401090, 0);
        let mut pc = 0x401090u32;
        loop {
            match pc {
            0x401090 => {
                eax = self.m.r32(esp.wrapping_add(4));
                fl_a = eax; fl_b = 0x8007000E;
                if fl_a != fl_b { pc = 0x4010A0; continue; }
                pc = 0x40109B;
                continue;
            }
            0x40109B => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4010A0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0bad(&mut r) { self.gen_bt.push(0x4010A0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x401090, 0x4010A0);
                pc = 0x4010A0;
                continue;
            }
            0x4010A0 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4010A6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0e18(&mut r) { self.gen_bt.push(0x4010A6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x401090, 0x4010A6);
                return Err(Gap::Insn(0x4010A6));
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4012d0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4012d0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4012D0, 0);
        let mut pc = 0x4012D0u32;
        loop {
            match pc {
            0x401000 => {
                fl_a = eax; fl_b = 0x50;
                if fl_a > fl_b { pc = 0x401018; continue; }
                pc = 0x401005;
                continue;
            }
            0x401005 => {
                ecx = (self.m.r8(eax.wrapping_add(0x401030)) as u32);
                pc = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x401020));
                continue;
            }
            0x401013 => {
                pc = 0x5C0BAD;
                continue;
            }
            0x401018 => {
                pc = 0x5C0BE1;
                continue;
            }
            0x40101D => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4012D0 => {
                eax = self.m.r32(esp.wrapping_add(0x10));
                ecx = self.m.r32(esp.wrapping_add(0xC));
                edx = self.m.r32(esp.wrapping_add(8));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(8));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4012E9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1184(&mut r) { self.gen_bt.push(0x4012E9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4012D0, 0x4012E9);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                pc = 0x401000;
                continue;
            }
            0x5C0BAD => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x680018; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(4);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_sub(4), (0x695180));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C0BC6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d8c87(&mut r) { self.gen_bt.push(0x5C0BC6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4012D0, 0x5C0BC6);
                return Err(Gap::Insn(0x5C0BC6));
            }
            0x5C0BE1 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x6800F4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(4);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_sub(4), (0x6952B0));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C0BFA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d8c87(&mut r) { self.gen_bt.push(0x5C0BFA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4012D0, 0x5C0BFA);
                return Err(Gap::Insn(0x5C0BFA));
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x401300 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_401300(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x401300, 0);
        let mut pc = 0x401300u32;
        loop {
            match pc {
            0x401300 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0xC));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0xC));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                let tgt = self.m.r32(0x61A3B8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x401315);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x401315); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x401300, 0x401315);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x40131F; continue; }
                pc = 0x401319;
                continue;
            }
            0x401319 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x40131F => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A3C0);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x401327);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x401327); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x401300, 0x401327);
                esi = eax;
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x401354; continue; }
                pc = 0x40132D;
                continue;
            }
            0x40132D => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A3BC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x401335);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x401335); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x401300, 0x401335);
                let addo = esi;
                eax = eax.wrapping_add(esi);
                fl_a = eax; fl_b = addo;
                edi = edi & 0xF;
                fl_a = edi; fl_b = 0;
                if fl_a == 0 { pc = 0x401350; continue; }
                pc = 0x40133C;
                continue;
            }
            0x40133C => {
                pc = 0x401340;
                continue;
            }
            0x401340 => {
                fl_a = esi; fl_b = eax;
                if fl_a >= fl_b { pc = 0x401354; continue; }
                pc = 0x401344;
                continue;
            }
            0x401344 => {
                fl_a = edi; fl_b = 1;
                edi = edi.wrapping_sub(1);
                ecx = (self.m.r16(esi) as u32);
                esi = esi.wrapping_add(ecx.wrapping_mul(2)).wrapping_add(2);
                if fl_a != fl_b { pc = 0x401340; continue; }
                pc = 0x401350;
                continue;
            }
            0x401350 => {
                fl_a = esi; fl_b = eax;
                if fl_a < fl_b { pc = 0x40135D; continue; }
                pc = 0x401354;
                continue;
            }
            0x401354 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x40135D => {
                eax = (eax & !0xFFFF) | (((self.m.r16(esi) as u32)) & 0xFFFF);
                fl_a = 0; fl_b = (((eax & 0xFFFF)) & 0xFFFF);
                eax = (eax & !0xFFFF) | ((0u32.wrapping_sub((eax & 0xFFFF))) & 0xFFFF);
                eax = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                eax = eax & esi;
                fl_a = eax; fl_b = 0;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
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

    /// WA 0x401370 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_401370(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x401370, 0);
        let mut pc = 0x401370u32;
        loop {
            match pc {
            0x401370 => {
                eax = ecx.wrapping_add(0xC);
                edx = edx | 0xFFFFFFFF;
                fl_a = edx; fl_b = 0;
                { let t = self.m.r32(eax); let n = t.wrapping_add(edx);
                self.m.w32(eax, (n));
                edx = t;
                fl_a = n; fl_b = 0; }
                edx = edx.wrapping_sub(1);
                fl_a = edx; fl_b = 0;
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) > 0 { pc = 0x40138B; continue; }
                pc = 0x40137F;
                continue;
            }
            0x40137F => {
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                eax = self.m.r32(edx.wrapping_add(4));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40138B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40138B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x401370, 0x40138B);
                pc = 0x40138B;
                continue;
            }
            0x40138B => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4013d0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4013d0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4013D0, 0);
        let mut pc = 0x4013D0u32;
        loop {
            match pc {
            0x4013D0 => {
                eax = self.m.r32(ecx.wrapping_add(0x20));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A660);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4013DC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4013DC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4013D0, 0x4013DC);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4013e0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4013e0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4013E0, 0);
        let mut pc = 0x4013E0u32;
        loop {
            match pc {
            0x4013E0 => {
                eax = self.m.r32(ecx.wrapping_add(0x20));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A660);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4013EC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4013EC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4013E0, 0x4013EC);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x401560 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_401560(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x401560, 0);
        let mut pc = 0x401560u32;
        loop {
            match pc {
            0x401560 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                eax = self.m.r32(esi.wrapping_add(0x70));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x40159A; continue; }
                pc = 0x40156B;
                continue;
            }
            0x40156B => {
                ecx = self.m.r32(esi.wrapping_add(0x74));
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                fl_c = (((ecx as i32) >> (2 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (2 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x40159A; continue; }
                pc = 0x401575;
                continue;
            }
            0x401575 => {
                ecx = eax;
                fl_a = ecx & ecx; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esi.wrapping_add(0x7C));
                if fl_a == 0 { pc = 0x40158B; continue; }
                pc = 0x40157F;
                continue;
            }
            0x40157F => {
                eax = self.m.r32(esi.wrapping_add(0x74));
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                fl_c = (((eax as i32) >> (2 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (2 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = edi; fl_b = eax;
                if fl_a < fl_b { pc = 0x401590; continue; }
                pc = 0x40158B;
                continue;
            }
            0x40158B => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x401590);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x401590); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x401560, 0x401590);
                pc = 0x401590;
                continue;
            }
            0x401590 => {
                edx = self.m.r32(esi.wrapping_add(0x70));
                eax = self.m.r32(edx.wrapping_add(edi.wrapping_mul(4)));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x40159A => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

    /// WA 0x4015a0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4015a0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4015A0, 0);
        let mut pc = 0x4015A0u32;
        loop {
            match pc {
            0x4015A0 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                eax = self.m.r32(esi.wrapping_add(0x70));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x4015DD; continue; }
                pc = 0x4015AB;
                continue;
            }
            0x4015AB => {
                ecx = self.m.r32(esi.wrapping_add(0x74));
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                fl_c = (((ecx as i32) >> (2 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (2 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x4015DD; continue; }
                pc = 0x4015B5;
                continue;
            }
            0x4015B5 => {
                ecx = eax;
                fl_a = ecx & ecx; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0x10));
                if fl_a == 0 { pc = 0x4015CC; continue; }
                pc = 0x4015C0;
                continue;
            }
            0x4015C0 => {
                eax = self.m.r32(esi.wrapping_add(0x74));
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                fl_c = (((eax as i32) >> (2 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (2 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = edi; fl_b = eax;
                if fl_a < fl_b { pc = 0x4015D1; continue; }
                pc = 0x4015CC;
                continue;
            }
            0x4015CC => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4015D1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x4015D1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4015A0, 0x4015D1);
                pc = 0x4015D1;
                continue;
            }
            0x4015D1 => {
                edx = self.m.r32(esi.wrapping_add(0x70));
                eax = self.m.r32(edx.wrapping_add(edi.wrapping_mul(4)));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4015DD => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4015f0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4015f0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4015F0, 0);
        let mut pc = 0x4015F0u32;
        loop {
            match pc {
            0x4015F0 => {
                eax = self.m.r32(ecx.wrapping_add(0x7C));
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4019c0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4019c0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4019C0, 0);
        let mut pc = 0x4019C0u32;
        loop {
            match pc {
            0x4019C0 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4019C8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c73d1(&mut r) { self.gen_bt.push(0x4019C8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4019C0, 0x4019C8);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x4019D6; continue; }
                pc = 0x4019CC;
                continue;
            }
            0x4019CC => {
                { let v = 0x80004005; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4019D6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_401090(&mut r) { self.gen_bt.push(0x4019D6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4019C0, 0x4019D6);
                pc = 0x4019D6;
                continue;
            }
            0x4019D6 => {
                edx = self.m.r32(eax);
                ecx = eax;
                eax = self.m.r32(edx.wrapping_add(0xC));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4019DF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4019DF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4019C0, 0x4019DF);
                let addo = 0x10;
                eax = eax.wrapping_add(0x10);
                fl_a = eax; fl_b = addo;
                self.m.w32(esi, (eax));
                eax = esi;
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

    /// WA 0x4019f0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4019f0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4019F0, 0);
        let mut pc = 0x4019F0u32;
        loop {
            match pc {
            0x4019F0 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60B4C8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                self.m.w32(esp.wrapping_add(4), (edi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x401A12);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c73d1(&mut r) { self.gen_bt.push(0x401A12); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4019F0, 0x401A12);
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                ecx = (ecx & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x401A27; continue; }
                pc = 0x401A1D;
                continue;
            }
            0x401A1D => {
                { let v = 0x80004005; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x401A27);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_401090(&mut r) { self.gen_bt.push(0x401A27); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4019F0, 0x401A27);
                pc = 0x401A27;
                continue;
            }
            0x401A27 => {
                edx = self.m.r32(eax);
                ecx = eax;
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x401A31);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x401A31); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4019F0, 0x401A31);
                let addo = 0x10;
                eax = eax.wrapping_add(0x10);
                fl_a = eax; fl_b = addo;
                self.m.w32(edi, (eax));
                edx = self.m.r32(esp.wrapping_add(0x1C));
                fl_a = edx & edx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (0));
                if fl_a == 0 { pc = 0x401A79; continue; }
                pc = 0x401A46;
                continue;
            }
            0x401A46 => {
                fl_a = edx & 0xFFFF0000; fl_b = 0;
                if fl_a != 0 { pc = 0x401A7D; continue; }
                pc = 0x401A4E;
                continue;
            }
            0x401A4E => {
                esi = (edx & 0xFFFF);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x401A57);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c65b5(&mut r) { self.gen_bt.push(0x401A57); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4019F0, 0x401A57);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x401A96; continue; }
                pc = 0x401A5B;
                continue;
            }
            0x401A5B => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x401A64);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_401be0(&mut r) { self.gen_bt.push(0x401A64); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4019F0, 0x401A64);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = edi;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp.wrapping_add(4));
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x401A79 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x401A8D;
                continue;
            }
            0x401A7D => {
                eax = edx;
                esi = eax.wrapping_add(1);
                pc = 0x401A82;
                continue;
            }
            0x401A82 => {
                ecx = (ecx & !0xFF) | (((self.m.r8(eax) as u32)) & 0xFF);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = (((ecx & 0xFF) & (ecx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x401A82; continue; }
                pc = 0x401A8B;
                continue;
            }
            0x401A8B => {
                fl_a = eax; fl_b = esi;
                eax = eax.wrapping_sub(esi);
                pc = 0x401A8D;
                continue;
            }
            0x401A8D => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x401A96);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_401ea0(&mut r) { self.gen_bt.push(0x401A96); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4019F0, 0x401A96);
                pc = 0x401A96;
                continue;
            }
            0x401A96 => {
                ecx = self.m.r32(esp.wrapping_add(0xC));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = edi;
                edi = self.m.r32(esp);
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

    /// WA 0x401ab0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_401ab0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x401AB0, 0);
        let mut pc = 0x401AB0u32;
        loop {
            match pc {
            0x401AB0 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0xC));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x401ABE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c65b5(&mut r) { self.gen_bt.push(0x401ABE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x401AB0, 0x401ABE);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x401AC7; continue; }
                pc = 0x401AC2;
                continue;
            }
            0x401AC2 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x401AC7 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x401AD0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_401be0(&mut r) { self.gen_bt.push(0x401AD0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x401AB0, 0x401AD0);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

    /// WA 0x401be0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_401be0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x401BE0, 0);
        let mut pc = 0x401BE0u32;
        loop {
            match pc {
            0x401BE0 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x10));
                eax = esi;
                fl_c = (eax >> (4 - 1)) & 1;
                eax = (eax >> (4 & 31));
                fl_a = eax; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0x10));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                ebx = ecx;
                ecx = (eax & 0xFFFF);
                { let v = 6; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A3B4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x401C02);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x401C02); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x401BE0, 0x401C02);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x401C15; continue; }
                pc = 0x401C06;
                continue;
            }
            0x401C06 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x401C0F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_401300(&mut r) { self.gen_bt.push(0x401C0F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x401BE0, 0x401C0F);
                edi = eax;
                fl_a = edi & edi; fl_b = 0;
                if fl_a != 0 { pc = 0x401C1D; continue; }
                pc = 0x401C15;
                continue;
            }
            0x401C15 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x401C1D => {
                esi = (self.m.r16(edi) as u32);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x697634);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x401C27);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x401C27); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x401BE0, 0x401C27);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = edi.wrapping_add(2);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A3D8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x401C3D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x401C3D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x401BE0, 0x401C3D);
                esi = eax;
                eax = self.m.r32(ebx);
                fl_a = eax; fl_b = 0x10;
                eax = eax.wrapping_sub(0x10);
                edx = 1;
                fl_a = edx; fl_b = self.m.r32(eax.wrapping_add(0xC));
                edx = edx.wrapping_sub(self.m.r32(eax.wrapping_add(0xC)));
                eax = self.m.r32(eax.wrapping_add(8));
                fl_a = eax; fl_b = esi;
                eax = eax.wrapping_sub(esi);
                edx = edx | eax;
                fl_a = edx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x401C5D; continue; }
                pc = 0x401C55;
                continue;
            }
            0x401C55 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x401C5D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_401f40(&mut r) { self.gen_bt.push(0x401C5D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x401BE0, 0x401C5D);
                pc = 0x401C5D;
                continue;
            }
            0x401C5D => {
                eax = self.m.r32(ebx);
                ecx = (self.m.r16(edi) as u32);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x697634);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x401C72);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x401C72); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x401BE0, 0x401C72);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A3D8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x401C79);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x401C79); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x401BE0, 0x401C79);
                fl_a = esi & esi; fl_b = 0;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if (fl_a as i32) < 0 { pc = 0x401C99; continue; }
                pc = 0x401C7E;
                continue;
            }
            0x401C7E => {
                eax = self.m.r32(ebx);
                fl_a = esi; fl_b = self.m.r32(eax.wrapping_sub(8));
                if (fl_a as i32) > (fl_b as i32) { pc = 0x401C99; continue; }
                pc = 0x401C85;
                continue;
            }
            0x401C85 => {
                self.m.w32(eax.wrapping_sub(0xC), (esi));
                ecx = self.m.r32(ebx);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w8(esi.wrapping_add(ecx.wrapping_mul(1)), (0) as u8);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x401C99 => {
                { let v = 0x80070057; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x401CA3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_401090(&mut r) { self.gen_bt.push(0x401CA3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x401BE0, 0x401CA3);
                return Err(Gap::Insn(0x401CA3));
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x401cf0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_401cf0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x401CF0, 0);
        let mut pc = 0x401CF0u32;
        loop {
            match pc {
            0x401CF0 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                ecx = self.m.r32(esp.wrapping_add(8));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x401D05; continue; }
                pc = 0x401CFB;
                continue;
            }
            0x401CFB => {
                { let v = 0x80004005; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x401D05);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_401090(&mut r) { self.gen_bt.push(0x401D05); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x401CF0, 0x401D05);
                pc = 0x401D05;
                continue;
            }
            0x401D05 => {
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0xC));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x401D0C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x401D0C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x401CF0, 0x401D0C);
                let addo = 0x10;
                eax = eax.wrapping_add(0x10);
                fl_a = eax; fl_b = addo;
                self.m.w32(esi, (eax));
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

    /// WA 0x401d20 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_401d20(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x401D20, 0);
        let mut pc = 0x401D20u32;
        loop {
            match pc {
            0x401D20 => {
                eax = self.m.r32(esp.wrapping_add(4));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                ecx = self.m.r32(eax);
                esi = self.m.r32(edi);
                eax = ecx.wrapping_sub(0x10);
                fl_a = esi; fl_b = 0x10;
                esi = esi.wrapping_sub(0x10);
                fl_a = eax; fl_b = esi;
                if fl_a == fl_b { pc = 0x401D8A; continue; }
                pc = 0x401D36;
                continue;
            }
            0x401D36 => {
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = esi.wrapping_add(0xC);
                if (fl_a as i32) < (fl_b as i32) { pc = 0x401D76; continue; }
                pc = 0x401D40;
                continue;
            }
            0x401D40 => {
                edx = self.m.r32(eax);
                fl_a = edx; fl_b = self.m.r32(esi);
                if fl_a != fl_b { pc = 0x401D76; continue; }
                pc = 0x401D46;
                continue;
            }
            0x401D46 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x401D4D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_401f90(&mut r) { self.gen_bt.push(0x401D4D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x401D20, 0x401D4D);
                ebp = eax;
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                { let t = self.m.r32(ebx); let n = t.wrapping_add(eax);
                self.m.w32(ebx, (n));
                eax = t;
                fl_a = n; fl_b = 0; }
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) > 0 { pc = 0x401D68; continue; }
                pc = 0x401D5E;
                continue;
            }
            0x401D5E => {
                ecx = self.m.r32(esi);
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(4));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x401D68);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x401D68); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x401D20, 0x401D68);
                pc = 0x401D68;
                continue;
            }
            0x401D68 => {
                let addo = 0x10;
                ebp = ebp.wrapping_add(0x10);
                fl_a = ebp; fl_b = addo;
                self.m.w32(edi, (ebp));
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = edi;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x401D76 => {
                edx = self.m.r32(ecx.wrapping_sub(0xC));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x401D82);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_401ea0(&mut r) { self.gen_bt.push(0x401D82); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x401D20, 0x401D82);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = edi;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x401D8A => {
                eax = edi;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

    /// WA 0x401da0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_401da0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x401DA0, 0);
        let mut pc = 0x401DA0u32;
        loop {
            match pc {
            0x401DA0 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_sub(8));
                fl_a = eax; fl_b = 0x10;
                eax = eax.wrapping_sub(0x10);
                ecx = 1;
                fl_a = ecx; fl_b = self.m.r32(eax.wrapping_add(0xC));
                ecx = ecx.wrapping_sub(self.m.r32(eax.wrapping_add(0xC)));
                eax = self.m.r32(esp.wrapping_add(8));
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                ecx = ecx | edx;
                fl_a = ecx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x401DC5; continue; }
                pc = 0x401DBD;
                continue;
            }
            0x401DBD => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x401DC5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_401f40(&mut r) { self.gen_bt.push(0x401DC5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x401DA0, 0x401DC5);
                pc = 0x401DC5;
                continue;
            }
            0x401DC5 => {
                eax = self.m.r32(esi);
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

    /// WA 0x401e00 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_401e00(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x401E00, 0);
        let mut pc = 0x401E00u32;
        loop {
            match pc {
            0x401E00 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                ecx = self.m.r32(esi);
                fl_a = self.m.r32(ecx.wrapping_sub(0xC)); fl_b = 0;
                eax = ecx.wrapping_sub(0x10);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(eax);
                if fl_a == fl_b { pc = 0x401E5D; continue; }
                pc = 0x401E11;
                continue;
            }
            0x401E11 => {
                fl_a = self.m.r32(eax.wrapping_add(0xC)); fl_b = 0;
                edx = eax.wrapping_add(0xC);
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x401E39; continue; }
                pc = 0x401E1A;
                continue;
            }
            0x401E1A => {
                fl_a = self.m.r32(ecx.wrapping_sub(8)); fl_b = 0;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x401E2A; continue; }
                pc = 0x401E20;
                continue;
            }
            0x401E20 => {
                { let v = 0x80070057; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x401E2A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_401090(&mut r) { self.gen_bt.push(0x401E2A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x401E00, 0x401E2A);
                pc = 0x401E2A;
                continue;
            }
            0x401E2A => {
                self.m.w32(ecx.wrapping_sub(0xC), (0));
                eax = self.m.r32(esi);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w8(eax, (0) as u8);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x401E39 => {
                ecx = ecx | 0xFFFFFFFF;
                fl_a = ecx; fl_b = 0;
                { let t = self.m.r32(edx); let n = t.wrapping_add(ecx);
                self.m.w32(edx, (n));
                ecx = t;
                fl_a = n; fl_b = 0; }
                ecx = ecx.wrapping_sub(1);
                fl_a = ecx; fl_b = 0;
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) > 0 { pc = 0x401E4F; continue; }
                pc = 0x401E45;
                continue;
            }
            0x401E45 => {
                ecx = self.m.r32(eax);
                edx = self.m.r32(ecx);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(4));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x401E4F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x401E4F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x401E00, 0x401E4F);
                pc = 0x401E4F;
                continue;
            }
            0x401E4F => {
                edx = self.m.r32(edi);
                eax = self.m.r32(edx.wrapping_add(0xC));
                ecx = edi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x401E58);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x401E58); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x401E00, 0x401E58);
                let addo = 0x10;
                eax = eax.wrapping_add(0x10);
                fl_a = eax; fl_b = addo;
                self.m.w32(esi, (eax));
                pc = 0x401E5D;
                continue;
            }
            0x401E5D => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

    /// WA 0x401ea0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_401ea0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x401EA0, 0);
        let mut pc = 0x401EA0u32;
        loop {
            match pc {
            0x401EA0 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x10));
                fl_a = esi & esi; fl_b = 0;
                ebx = ecx;
                if fl_a != 0 { pc = 0x401EB6; continue; }
                pc = 0x401EAC;
                continue;
            }
            0x401EAC => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x401EB1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_401e00(&mut r) { self.gen_bt.push(0x401EB1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x401EA0, 0x401EB1);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x401EB6 => {
                ecx = self.m.r32(esp.wrapping_add(0xC));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x401EC8; continue; }
                pc = 0x401EBE;
                continue;
            }
            0x401EBE => {
                { let v = 0x80070057; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x401EC8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_401090(&mut r) { self.gen_bt.push(0x401EC8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x401EA0, 0x401EC8);
                pc = 0x401EC8;
                continue;
            }
            0x401EC8 => {
                eax = self.m.r32(ebx);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(eax.wrapping_sub(0xC));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                fl_a = edi; fl_b = eax;
                edi = edi.wrapping_sub(eax);
                edx = 1;
                fl_a = edx; fl_b = self.m.r32(eax.wrapping_sub(4));
                edx = edx.wrapping_sub(self.m.r32(eax.wrapping_sub(4)));
                eax = self.m.r32(eax.wrapping_sub(8));
                fl_a = eax; fl_b = esi;
                eax = eax.wrapping_sub(esi);
                edx = edx | eax;
                fl_a = edx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x401EF0; continue; }
                pc = 0x401EE4;
                continue;
            }
            0x401EE4 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x401EEC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_401f40(&mut r) { self.gen_bt.push(0x401EEC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x401EA0, 0x401EEC);
                ecx = self.m.r32(esp.wrapping_add(0x14));
                pc = 0x401EF0;
                continue;
            }
            0x401EF0 => {
                fl_a = edi; fl_b = ebp;
                eax = self.m.r32(ebx);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a > fl_b { pc = 0x401F04; continue; }
                pc = 0x401EF7;
                continue;
            }
            0x401EF7 => {
                ecx = eax.wrapping_add(edi.wrapping_mul(1));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x401F02);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d11ff(&mut r) { self.gen_bt.push(0x401F02); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x401EA0, 0x401F02);
                pc = 0x401F0C;
                continue;
            }
            0x401F04 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x401F0C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1184(&mut r) { self.gen_bt.push(0x401F0C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x401EA0, 0x401F0C);
                pc = 0x401F0C;
                continue;
            }
            0x401F0C => {
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                fl_a = esi & esi; fl_b = 0;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if (fl_a as i32) < 0 { pc = 0x401EBE; continue; }
                pc = 0x401F15;
                continue;
            }
            0x401F15 => {
                eax = self.m.r32(ebx);
                fl_a = esi; fl_b = self.m.r32(eax.wrapping_sub(8));
                if (fl_a as i32) > (fl_b as i32) { pc = 0x401EBE; continue; }
                pc = 0x401F1C;
                continue;
            }
            0x401F1C => {
                self.m.w32(eax.wrapping_sub(0xC), (esi));
                edx = self.m.r32(ebx);
                self.m.w8(esi.wrapping_add(edx.wrapping_mul(1)), (0) as u8);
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

    /// WA 0x401f30 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_401f30(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x401F30, 0);
        let mut pc = 0x401F30u32;
        loop {
            match pc {
            0x401F30 => {
                { let v = 0x8007000E; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x401F3A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_401090(&mut r) { self.gen_bt.push(0x401F3A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x401F30, 0x401F3A);
                return Err(Gap::Insn(0x401F3A));
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x401f40 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_401f40(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x401F40, 0);
        let mut pc = 0x401F40u32;
        loop {
            match pc {
            0x401F40 => {
                eax = self.m.r32(ecx);
                edx = self.m.r32(esp.wrapping_add(4));
                fl_a = eax; fl_b = 0x10;
                eax = eax.wrapping_sub(0x10);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(eax.wrapping_add(4));
                fl_a = esi; fl_b = edx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x401F53; continue; }
                pc = 0x401F51;
                continue;
            }
            0x401F51 => {
                edx = esi;
                pc = 0x401F53;
                continue;
            }
            0x401F53 => {
                fl_a = self.m.r32(eax.wrapping_add(0xC)); fl_b = 1;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x401F63; continue; }
                pc = 0x401F5A;
                continue;
            }
            0x401F5A => {
                self.m.w32(esp.wrapping_add(4), (edx));
                pc = 0x402060;
                continue;
            }
            0x401F63 => {
                eax = self.m.r32(eax.wrapping_add(8));
                fl_a = eax; fl_b = edx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x401F89; continue; }
                pc = 0x401F6A;
                continue;
            }
            0x401F6A => {
                fl_a = eax; fl_b = 0x400;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x401F78; continue; }
                pc = 0x401F71;
                continue;
            }
            0x401F71 => {
                let addo = 0x400;
                eax = eax.wrapping_add(0x400);
                fl_a = eax; fl_b = addo;
                pc = 0x401F7A;
                continue;
            }
            0x401F78 => {
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                pc = 0x401F7A;
                continue;
            }
            0x401F7A => {
                fl_a = eax; fl_b = edx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x401F80; continue; }
                pc = 0x401F7E;
                continue;
            }
            0x401F7E => {
                eax = edx;
                pc = 0x401F80;
                continue;
            }
            0x401F80 => {
                self.m.w32(esp.wrapping_add(4), (eax));
                pc = 0x4020E0;
                continue;
            }
            0x401F89 => {
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x402060 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ecx);
                ebx = self.m.r32(esi.wrapping_sub(0xC));
                fl_a = esi; fl_b = 0x10;
                esi = esi.wrapping_sub(0x10);
                self.m.w32(esp.wrapping_add(0xC), (ecx));
                ecx = self.m.r32(esi);
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x10));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40207A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40207A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x401F40, 0x40207A);
                edx = self.m.r32(eax);
                ebp = self.m.r32(esp.wrapping_add(0x18));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                eax = self.m.r32(edx);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x402089);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x402089); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x401F40, 0x402089);
                edi = eax;
                fl_a = edi & edi; fl_b = 0;
                if fl_a != 0 { pc = 0x402094; continue; }
                pc = 0x40208F;
                continue;
            }
            0x40208F => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x402094);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_401f30(&mut r) { self.gen_bt.push(0x402094); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x401F40, 0x402094);
                pc = 0x402094;
                continue;
            }
            0x402094 => {
                fl_a = ebx; fl_b = ebp;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x40209A; continue; }
                pc = 0x402098;
                continue;
            }
            0x402098 => {
                ebp = ebx;
                pc = 0x40209A;
                continue;
            }
            0x40209A => {
                eax = ebp.wrapping_add(1);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi.wrapping_add(0x10);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = edi.wrapping_add(0x10);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4020AC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1184(&mut r) { self.gen_bt.push(0x4020AC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x401F40, 0x4020AC);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                self.m.w32(edi.wrapping_add(4), (ebx));
                edx = esi.wrapping_add(0xC);
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                { let t = self.m.r32(edx); let n = t.wrapping_add(eax);
                self.m.w32(edx, (n));
                eax = t;
                fl_a = n; fl_b = 0; }
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) > 0 { pc = 0x4020CB; continue; }
                pc = 0x4020C1;
                continue;
            }
            0x4020C1 => {
                ecx = self.m.r32(esi);
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(4));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4020CB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4020CB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x401F40, 0x4020CB);
                pc = 0x4020CB;
                continue;
            }
            0x4020CB => {
                ecx = self.m.r32(esp.wrapping_add(0x10));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ecx, (ebp));
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4020E0 => {
                edx = self.m.r32(esp.wrapping_add(4));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                eax = self.m.r32(esi);
                ecx = self.m.r32(eax.wrapping_sub(0x10));
                fl_a = eax; fl_b = 0x10;
                eax = eax.wrapping_sub(0x10);
                fl_a = self.m.r32(eax.wrapping_add(8)); fl_b = edx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x402109; continue; }
                pc = 0x4020F4;
                continue;
            }
            0x4020F4 => {
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x402109; continue; }
                pc = 0x4020F8;
                continue;
            }
            0x4020F8 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(ecx);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edi.wrapping_add(8));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x402104);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x402104); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x401F40, 0x402104);
                fl_a = eax & eax; fl_b = 0;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a != 0 { pc = 0x40210E; continue; }
                pc = 0x402109;
                continue;
            }
            0x402109 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40210E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_401f30(&mut r) { self.gen_bt.push(0x40210E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x401F40, 0x40210E);
                pc = 0x40210E;
                continue;
            }
            0x40210E => {
                let addo = 0x10;
                eax = eax.wrapping_add(0x10);
                fl_a = eax; fl_b = addo;
                self.m.w32(esi, (eax));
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

    /// WA 0x401f90 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_401f90(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x401F90, 0);
        let mut pc = 0x401F90u32;
        loop {
            match pc {
            0x401F30 => {
                { let v = 0x8007000E; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x401F3A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_401090(&mut r) { self.gen_bt.push(0x401F3A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x401F90, 0x401F3A);
                return Err(Gap::Insn(0x401F3A));
            }
            0x401F90 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(8));
                ecx = self.m.r32(esi);
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x10));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x401F9F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x401F9F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x401F90, 0x401F9F);
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = 0;
                ecx = esi.wrapping_add(0xC);
                if (fl_a as i32) < (fl_b as i32) { pc = 0x401FBC; continue; }
                pc = 0x401FA8;
                continue;
            }
            0x401FA8 => {
                fl_a = eax; fl_b = self.m.r32(esi);
                if fl_a != fl_b { pc = 0x401FBC; continue; }
                pc = 0x401FAC;
                continue;
            }
            0x401FAC => {
                edi = esi;
                eax = 1;
                { let t = self.m.r32(ecx); let n = t.wrapping_add(eax);
                self.m.w32(ecx, (n));
                eax = t;
                fl_a = n; fl_b = 0; }
                eax = edi;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x401FBC => {
                ecx = self.m.r32(esi.wrapping_add(4));
                edx = self.m.r32(eax);
                edx = self.m.r32(edx);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x401FCA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x401FCA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x401F90, 0x401FCA);
                edi = eax;
                fl_a = edi & edi; fl_b = 0;
                if fl_a != 0 { pc = 0x401FD5; continue; }
                pc = 0x401FD0;
                continue;
            }
            0x401FD0 => {
                pc = 0x401F30;
                continue;
            }
            0x401FD5 => {
                eax = self.m.r32(esi.wrapping_add(4));
                self.m.w32(edi.wrapping_add(4), (eax));
                eax = self.m.r32(esi.wrapping_add(4));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x10;
                esi = esi.wrapping_add(0x10);
                fl_a = esi; fl_b = addo;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi.wrapping_add(0x10);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x401FF0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1184(&mut r) { self.gen_bt.push(0x401FF0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x401F90, 0x401FF0);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                eax = edi;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

    /// WA 0x402180 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_402180(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x402180, 0);
        let mut pc = 0x402180u32;
        loop {
            match pc {
            0x402180 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60A3C8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                self.m.w32(esp.wrapping_add(4), (esi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4021A2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1310(&mut r) { self.gen_bt.push(0x4021A2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x402180, 0x4021A2);
                eax = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x10), (eax));
                ecx = esi.wrapping_add(0xC);
                self.m.w32(esi, (0x622BD0));
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ecx.wrapping_add(0x14), (eax));
                self.m.w32(ecx.wrapping_add(0x18), (0xF));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w8(ecx.wrapping_add(4), ((eax & 0xFF)) as u8);
                eax = self.m.r32(esp.wrapping_add(0x20));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4021CB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_402f00(&mut r) { self.gen_bt.push(0x4021CB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x402180, 0x4021CB);
                ecx = self.m.r32(esp.wrapping_add(8));
                eax = esi;
                esi = self.m.r32(esp);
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

    /// WA 0x402330 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_402330(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x402330, 0);
        let mut pc = 0x402330u32;
        loop {
            match pc {
            0x402330 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                fl_a = esp; fl_b = 0x224;
                esp = esp.wrapping_sub(0x224);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(ebp.wrapping_add(8));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ebx.wrapping_add(0x54);
                esi = eax;
                eax = self.m.r32(edi);
                edx = self.m.r32(eax.wrapping_add(4));
                ecx = edi;
                self.m.w32(esp.wrapping_add(0x10), (edi));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x402354);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x402354); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x402330, 0x402354);
                eax = self.m.r32(ebp.wrapping_add(0x10));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx.wrapping_add(0x157);
                { let v = 0x100; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x402369);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d147c(&mut r) { self.gen_bt.push(0x402369); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x402330, 0x402369);
                edx = self.m.r32(ebp.wrapping_add(0x14));
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx.wrapping_add(0x257);
                { let v = 0x20; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40237E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d147c(&mut r) { self.gen_bt.push(0x40237E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x402330, 0x40237E);
                ecx = self.m.r32(ebp.wrapping_add(0x18));
                edx = self.m.r32(ebp.wrapping_add(0x1C));
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(ebx.wrapping_add(0x284), (0));
                self.m.w32(ebx.wrapping_add(0x278), (ecx));
                self.m.w32(ebx.wrapping_add(0x27C), (esi));
                self.m.w32(ebx.wrapping_add(0x280), (edx));
                self.m.w32(esp.wrapping_add(0x18), (esi));
                if fl_a == 0 { pc = 0x4024FA; continue; }
                pc = 0x4023AF;
                continue;
            }
            0x4023AF => {
                edx = esp.wrapping_add(0x28);
                fl_a = edx; fl_b = self.m.r32(ebp.wrapping_add(0x10));
                edx = edx.wrapping_sub(self.m.r32(ebp.wrapping_add(0x10)));
                esi = esp.wrapping_add(0x28);
                fl_a = esi; fl_b = 1;
                esi = esi.wrapping_sub(1);
                self.m.w32(esp.wrapping_add(0x20), (edx));
                self.m.w32(esp.wrapping_add(0x1C), (esi));
                pc = 0x4023D8;
                continue;
            }
            0x4023D0 => {
                edx = self.m.r32(esp.wrapping_add(0x20));
                esi = self.m.r32(esp.wrapping_add(0x1C));
                pc = 0x4023D8;
                continue;
            }
            0x4023D8 => {
                eax = self.m.r32(ebp.wrapping_add(0x10));
                pc = 0x4023E0;
                continue;
            }
            0x4023E0 => {
                ecx = (ecx & !0xFF) | (((self.m.r8(eax) as u32)) & 0xFF);
                self.m.w8(edx.wrapping_add(eax.wrapping_mul(1)), ((ecx & 0xFF)) as u8);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = (((ecx & 0xFF) & (ecx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x4023E0; continue; }
                pc = 0x4023EC;
                continue;
            }
            0x4023EC => {
                eax = self.m.r32(ebp.wrapping_add(0x18));
                ecx = self.m.r32(ebp.wrapping_add(0x14));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x138);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x402401);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d125a(&mut r) { self.gen_bt.push(0x402401); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x402330, 0x402401);
                eax = esp.wrapping_add(0x34);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                edx = eax.wrapping_add(1);
                pc = 0x402410;
                continue;
            }
            0x402410 => {
                ecx = (ecx & !0xFF) | (((self.m.r8(eax) as u32)) & 0xFF);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = (((ecx & 0xFF) & (ecx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x402410; continue; }
                pc = 0x402419;
                continue;
            }
            0x402419 => {
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = (((self.m.r8(esi.wrapping_add(eax.wrapping_mul(1))) as u32)) & 0xFF); fl_b = ((0x5C) & 0xFF);
                if fl_a == fl_b { pc = 0x40243B; continue; }
                pc = 0x402421;
                continue;
            }
            0x402421 => {
                edi = esp.wrapping_add(0x28);
                let addo = 0xFFFFFFFF;
                edi = edi.wrapping_add(0xFFFFFFFF);
                fl_a = edi; fl_b = addo;
                pc = 0x402428;
                continue;
            }
            0x402428 => {
                eax = (eax & !0xFF) | (((self.m.r8(edi.wrapping_add(1)) as u32)) & 0xFF);
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x402428; continue; }
                pc = 0x402432;
                continue;
            }
            0x402432 => {
                eax = (eax & !0xFFFF) | (((self.m.r16(0x6441F8) as u32)) & 0xFFFF);
                self.m.w16(edi, ((eax & 0xFFFF)) as u16);
                pc = 0x40243B;
                continue;
            }
            0x40243B => {
                eax = esp.wrapping_add(0x130);
                edx = eax;
                pc = 0x402444;
                continue;
            }
            0x402444 => {
                ecx = (ecx & !0xFF) | (((self.m.r8(eax) as u32)) & 0xFF);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = (((ecx & 0xFF) & (ecx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x402444; continue; }
                pc = 0x40244D;
                continue;
            }
            0x40244D => {
                edi = esp.wrapping_add(0x28);
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                let addo = 0xFFFFFFFF;
                edi = edi.wrapping_add(0xFFFFFFFF);
                fl_a = edi; fl_b = addo;
                pc = 0x402456;
                continue;
            }
            0x402456 => {
                ecx = (ecx & !0xFF) | (((self.m.r8(edi.wrapping_add(1)) as u32)) & 0xFF);
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = (((ecx & 0xFF) & (ecx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x402456; continue; }
                pc = 0x402460;
                continue;
            }
            0x402460 => {
                ecx = eax;
                fl_c = (ecx >> (2 - 1)) & 1;
                ecx = (ecx >> (2 & 31));
                fl_a = ecx; fl_b = 0;
                esi = edx;
                { let n = ecx.wrapping_mul(4); if edi != esi && edi.wrapping_sub(esi) < n { while ecx != 0 { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); ecx -= 1; } } else { self.m.copy(edi, esi, n); esi = esi.wrapping_add(n); edi = edi.wrapping_add(n); ecx = 0; } }
                ecx = eax;
                ecx = ecx & 3;
                fl_a = ecx; fl_b = 0;
                { let v = 0xC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let n = ecx; if edi != esi && edi.wrapping_sub(esi) < n { while ecx != 0 { let v = self.m.r8(esi); self.m.w8(edi, v); esi = esi.wrapping_add(1); edi = edi.wrapping_add(1); ecx -= 1; } } else { self.m.copy(edi, esi, n); esi = esi.wrapping_add(n); edi = edi.wrapping_add(n); ecx = 0; } }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x402477);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ab8(&mut r) { self.gen_bt.push(0x402477); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x402330, 0x402477);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x40248F; continue; }
                pc = 0x40247E;
                continue;
            }
            0x40247E => {
                self.m.w32(eax, (0x643F64));
                self.m.w32(eax.wrapping_add(4), (0));
                esi = eax;
                pc = 0x402491;
                continue;
            }
            0x40248F => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x402491;
                continue;
            }
            0x402491 => {
                fl_a = self.m.r32(esi.wrapping_add(4)); fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (esi));
                if fl_a != fl_b { pc = 0x4024AB; continue; }
                pc = 0x40249B;
                continue;
            }
            0x40249B => {
                ecx = self.m.r32(0x79D6D4);
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x58));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4024A8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4024A8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x402330, 0x4024A8);
                self.m.w32(esi.wrapping_add(4), (eax));
                pc = 0x4024AB;
                continue;
            }
            0x4024AB => {
                ecx = self.m.r32(ebp.wrapping_add(0x1C));
                eax = self.m.r32(esi.wrapping_add(4));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x30);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = esp.wrapping_add(0x34);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4024C3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a1ad0(&mut r) { self.gen_bt.push(0x4024C3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x402330, 0x4024C3);
                edi = self.m.r32(esp.wrapping_add(0x24));
                fl_a = edi; fl_b = self.m.r32(0x7A0F20);
                if fl_a != fl_b { pc = 0x402525; continue; }
                pc = 0x4024CF;
                continue;
            }
            0x4024CF => {
                ecx = esp.wrapping_add(0x14);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ebx.wrapping_add(0xC0);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4024DF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_402e90(&mut r) { self.gen_bt.push(0x4024DF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x402330, 0x4024DF);
                eax = self.m.r32(esp.wrapping_add(0x18));
                let addo = 1;
                { let v = (self.m.r32(ebp.wrapping_add(0x18)).wrapping_add(1)); self.m.w32(ebp.wrapping_add(0x18), v); }
                fl_a = self.m.r32(ebp.wrapping_add(0x18)); fl_b = addo;
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x18), (eax));
                if fl_a != 0 { pc = 0x4023D0; continue; }
                pc = 0x4024F6;
                continue;
            }
            0x4024F6 => {
                edi = self.m.r32(esp.wrapping_add(0x10));
                pc = 0x4024FA;
                continue;
            }
            0x4024FA => {
                eax = self.m.r32(edi.wrapping_add(0x70));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x402548; continue; }
                pc = 0x402501;
                continue;
            }
            0x402501 => {
                ecx = self.m.r32(edi.wrapping_add(0x74));
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                fl_c = (((ecx as i32) >> (2 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (2 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x402548; continue; }
                pc = 0x40250B;
                continue;
            }
            0x40250B => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x402519; continue; }
                pc = 0x40250F;
                continue;
            }
            0x40250F => {
                edx = self.m.r32(edi.wrapping_add(0x74));
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                fl_c = (((edx as i32) >> (2 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (2 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                if fl_a != 0 { pc = 0x40251E; continue; }
                pc = 0x402519;
                continue;
            }
            0x402519 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40251E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x40251E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x402330, 0x40251E);
                pc = 0x40251E;
                continue;
            }
            0x40251E => {
                eax = self.m.r32(edi.wrapping_add(0x70));
                esi = self.m.r32(eax);
                pc = 0x40254A;
                continue;
            }
            0x402525 => {
                edx = self.m.r32(esi);
                eax = self.m.r32(edx);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40252F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40252F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x402330, 0x40252F);
                ecx = self.m.r32(esp.wrapping_add(0x10));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(4));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40253A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40253A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x402330, 0x40253A);
                eax = self.m.r32(ebp.wrapping_add(0xC));
                self.m.w32(eax, (edi));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x1C);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x402548 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x40254A;
                continue;
            }
            0x40254A => {
                fl_a = self.m.r32(esi.wrapping_add(4)); fl_b = 0;
                if fl_a != fl_b { pc = 0x402560; continue; }
                pc = 0x402550;
                continue;
            }
            0x402550 => {
                ecx = self.m.r32(0x79D6D4);
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x58));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40255D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40255D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x402330, 0x40255D);
                self.m.w32(esi.wrapping_add(4), (eax));
                pc = 0x402560;
                continue;
            }
            0x402560 => {
                ecx = self.m.r32(esi.wrapping_add(4));
                edi = self.m.r32(ecx.wrapping_add(8));
                ecx = self.m.r32(esp.wrapping_add(0x10));
                eax = self.m.r32(ecx.wrapping_add(0x70));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x402599; continue; }
                pc = 0x402571;
                continue;
            }
            0x402571 => {
                edx = self.m.r32(ecx.wrapping_add(0x74));
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                fl_c = (((edx as i32) >> (2 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (2 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                if fl_a == 0 { pc = 0x402599; continue; }
                pc = 0x40257B;
                continue;
            }
            0x40257B => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x402589; continue; }
                pc = 0x40257F;
                continue;
            }
            0x40257F => {
                edx = self.m.r32(ecx.wrapping_add(0x74));
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                fl_c = (((edx as i32) >> (2 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (2 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                if fl_a != 0 { pc = 0x402592; continue; }
                pc = 0x402589;
                continue;
            }
            0x402589 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40258E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x40258E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x402330, 0x40258E);
                ecx = self.m.r32(esp.wrapping_add(0x10));
                pc = 0x402592;
                continue;
            }
            0x402592 => {
                eax = self.m.r32(ecx.wrapping_add(0x70));
                esi = self.m.r32(eax);
                pc = 0x40259B;
                continue;
            }
            0x402599 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x40259B;
                continue;
            }
            0x40259B => {
                fl_a = self.m.r32(esi.wrapping_add(4)); fl_b = 0;
                if fl_a != fl_b { pc = 0x4025B1; continue; }
                pc = 0x4025A1;
                continue;
            }
            0x4025A1 => {
                ecx = self.m.r32(0x79D6D4);
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x58));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4025AE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4025AE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x402330, 0x4025AE);
                self.m.w32(esi.wrapping_add(4), (eax));
                pc = 0x4025B1;
                continue;
            }
            0x4025B1 => {
                ecx = self.m.r32(esi.wrapping_add(4));
                edx = self.m.r32(ecx.wrapping_add(4));
                { let v = 0xE; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4025C8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c64e1(&mut r) { self.gen_bt.push(0x4025C8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x402330, 0x4025C8);
                ecx = self.m.r32(esp.wrapping_add(0x10));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x20));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4025D3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4025D3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x402330, 0x4025D3);
                ecx = self.m.r32(0x7A0F20);
                eax = self.m.r32(ebp.wrapping_add(0xC));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(eax, (ecx));
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x1C);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4025f0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4025f0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4025F0, 0);
        let mut pc = 0x4025F0u32;
        loop {
            match pc {
            0x4025F0 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                fl_a = esp; fl_b = 0x114;
                esp = esp.wrapping_sub(0x114);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ebp.wrapping_add(8));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = esi.wrapping_add(0x54);
                edi = eax;
                eax = self.m.r32(ebx);
                edx = self.m.r32(eax.wrapping_add(4));
                ecx = ebx;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x402610);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x402610); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4025F0, 0x402610);
                eax = self.m.r32(ebp.wrapping_add(0x10));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi.wrapping_add(0x157);
                { let v = 0x100; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x402625);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d147c(&mut r) { self.gen_bt.push(0x402625); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4025F0, 0x402625);
                edx = self.m.r32(ebp.wrapping_add(0x14));
                eax = self.m.r32(ebp.wrapping_add(0x18));
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esi.wrapping_add(0x284), (1));
                self.m.w32(esi.wrapping_add(0x278), (edi));
                self.m.w32(esi.wrapping_add(0x27C), (edx));
                self.m.w32(esi.wrapping_add(0x280), (eax));
                self.m.w32(esp.wrapping_add(0x10), (edi));
                pc = 0x402650;
                continue;
            }
            0x402650 => {
                ecx = self.m.r32(esp.wrapping_add(0x10));
                edx = self.m.r32(ebp.wrapping_add(0x10));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x20);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x402663);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d125a(&mut r) { self.gen_bt.push(0x402663); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4025F0, 0x402663);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                { let v = 0xC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40266D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ab8(&mut r) { self.gen_bt.push(0x40266D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4025F0, 0x40266D);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x402685; continue; }
                pc = 0x402674;
                continue;
            }
            0x402674 => {
                self.m.w32(eax, (0x643F64));
                self.m.w32(eax.wrapping_add(4), (0));
                esi = eax;
                pc = 0x402687;
                continue;
            }
            0x402685 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x402687;
                continue;
            }
            0x402687 => {
                fl_a = self.m.r32(esi.wrapping_add(4)); fl_b = 0;
                self.m.w32(esp.wrapping_add(0xC), (esi));
                if fl_a != fl_b { pc = 0x4026A1; continue; }
                pc = 0x402691;
                continue;
            }
            0x402691 => {
                ecx = self.m.r32(0x79D6D4);
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x58));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40269E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40269E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4025F0, 0x40269E);
                self.m.w32(esi.wrapping_add(4), (eax));
                pc = 0x4026A1;
                continue;
            }
            0x4026A1 => {
                ecx = self.m.r32(ebp.wrapping_add(0x18));
                eax = self.m.r32(esi.wrapping_add(4));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x20);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = esp.wrapping_add(0x24);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4026B9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a1ad0(&mut r) { self.gen_bt.push(0x4026B9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4025F0, 0x4026B9);
                edi = self.m.r32(esp.wrapping_add(0x14));
                fl_a = edi; fl_b = self.m.r32(0x7A0F20);
                if fl_a != fl_b { pc = 0x4026EA; continue; }
                pc = 0x4026C5;
                continue;
            }
            0x4026C5 => {
                esi = self.m.r32(ebp.wrapping_add(8));
                ecx = esp.wrapping_add(0xC);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0xC0;
                esi = esi.wrapping_add(0xC0);
                fl_a = esi; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4026D8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_402e90(&mut r) { self.gen_bt.push(0x4026D8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4025F0, 0x4026D8);
                eax = self.m.r32(ebp.wrapping_add(0x14));
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = eax;
                if fl_a == fl_b { pc = 0x40270B; continue; }
                pc = 0x4026E1;
                continue;
            }
            0x4026E1 => {
                self.m.w32(esp.wrapping_add(0x10), (eax));
                pc = 0x402650;
                continue;
            }
            0x4026EA => {
                edx = self.m.r32(esi);
                eax = self.m.r32(edx);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4026F4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4026F4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4025F0, 0x4026F4);
                edx = self.m.r32(ebx);
                eax = self.m.r32(edx.wrapping_add(4));
                ecx = ebx;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4026FD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4026FD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4025F0, 0x4026FD);
                eax = self.m.r32(ebp.wrapping_add(0xC));
                self.m.w32(eax, (edi));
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
            0x40270B => {
                eax = self.m.r32(ebx.wrapping_add(0x70));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x402736; continue; }
                pc = 0x402712;
                continue;
            }
            0x402712 => {
                ecx = self.m.r32(ebx.wrapping_add(0x74));
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                fl_c = (((ecx as i32) >> (2 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (2 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x402736; continue; }
                pc = 0x40271C;
                continue;
            }
            0x40271C => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x40272A; continue; }
                pc = 0x402720;
                continue;
            }
            0x402720 => {
                edx = self.m.r32(ebx.wrapping_add(0x74));
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                fl_c = (((edx as i32) >> (2 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (2 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                if fl_a != 0 { pc = 0x40272F; continue; }
                pc = 0x40272A;
                continue;
            }
            0x40272A => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40272F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x40272F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4025F0, 0x40272F);
                pc = 0x40272F;
                continue;
            }
            0x40272F => {
                eax = self.m.r32(ebx.wrapping_add(0x70));
                esi = self.m.r32(eax);
                pc = 0x402738;
                continue;
            }
            0x402736 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x402738;
                continue;
            }
            0x402738 => {
                fl_a = self.m.r32(esi.wrapping_add(4)); fl_b = 0;
                if fl_a != fl_b { pc = 0x40274E; continue; }
                pc = 0x40273E;
                continue;
            }
            0x40273E => {
                ecx = self.m.r32(0x79D6D4);
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x58));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40274B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40274B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4025F0, 0x40274B);
                self.m.w32(esi.wrapping_add(4), (eax));
                pc = 0x40274E;
                continue;
            }
            0x40274E => {
                eax = self.m.r32(ebx.wrapping_add(0x70));
                fl_a = eax & eax; fl_b = 0;
                ecx = self.m.r32(esi.wrapping_add(4));
                edi = self.m.r32(ecx.wrapping_add(8));
                if fl_a == 0 { pc = 0x40277F; continue; }
                pc = 0x40275B;
                continue;
            }
            0x40275B => {
                edx = self.m.r32(ebx.wrapping_add(0x74));
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                fl_c = (((edx as i32) >> (2 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (2 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                if fl_a == 0 { pc = 0x40277F; continue; }
                pc = 0x402765;
                continue;
            }
            0x402765 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x402773; continue; }
                pc = 0x402769;
                continue;
            }
            0x402769 => {
                ecx = self.m.r32(ebx.wrapping_add(0x74));
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                fl_c = (((ecx as i32) >> (2 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (2 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x402778; continue; }
                pc = 0x402773;
                continue;
            }
            0x402773 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x402778);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x402778); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4025F0, 0x402778);
                pc = 0x402778;
                continue;
            }
            0x402778 => {
                edx = self.m.r32(ebx.wrapping_add(0x70));
                esi = self.m.r32(edx);
                pc = 0x402781;
                continue;
            }
            0x40277F => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x402781;
                continue;
            }
            0x402781 => {
                fl_a = self.m.r32(esi.wrapping_add(4)); fl_b = 0;
                if fl_a != fl_b { pc = 0x402797; continue; }
                pc = 0x402787;
                continue;
            }
            0x402787 => {
                ecx = self.m.r32(0x79D6D4);
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x58));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x402794);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x402794); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4025F0, 0x402794);
                self.m.w32(esi.wrapping_add(4), (eax));
                pc = 0x402797;
                continue;
            }
            0x402797 => {
                eax = self.m.r32(esi.wrapping_add(4));
                ecx = self.m.r32(eax.wrapping_add(4));
                { let v = 0xE; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(ebp.wrapping_add(8));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4027AF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c64e1(&mut r) { self.gen_bt.push(0x4027AF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4025F0, 0x4027AF);
                edx = self.m.r32(ebx);
                eax = self.m.r32(edx.wrapping_add(0x20));
                ecx = ebx;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4027B8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4027B8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4025F0, 0x4027B8);
                ecx = self.m.r32(0x7A0F20);
                eax = self.m.r32(ebp.wrapping_add(0xC));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(eax, (ecx));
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

    /// WA 0x402e90 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_402e90(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x402E90, 0);
        let mut pc = 0x402E90u32;
        loop {
            match pc {
            0x402E90 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                ecx = self.m.r32(esi.wrapping_add(4));
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                fl_a = ecx & ecx; fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(ebp.wrapping_add(8));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a != 0 { pc = 0x402EA9; continue; }
                pc = 0x402EA5;
                continue;
            }
            0x402EA5 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x402EB1;
                continue;
            }
            0x402EA9 => {
                edx = self.m.r32(esi.wrapping_add(8));
                fl_a = edx; fl_b = ecx;
                edx = edx.wrapping_sub(ecx);
                fl_c = (((edx as i32) >> (2 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (2 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                pc = 0x402EB1;
                continue;
            }
            0x402EB1 => {
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x402ED6; continue; }
                pc = 0x402EB5;
                continue;
            }
            0x402EB5 => {
                eax = self.m.r32(esi.wrapping_add(0xC));
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                fl_c = (((eax as i32) >> (2 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (2 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = edx; fl_b = eax;
                if fl_a >= fl_b { pc = 0x402ED6; continue; }
                pc = 0x402EC1;
                continue;
            }
            0x402EC1 => {
                eax = self.m.r32(esi.wrapping_add(8));
                ecx = self.m.r32(ebx);
                self.m.w32(eax, (ecx));
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                self.m.w32(esi.wrapping_add(8), (eax));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x402ED6 => {
                edi = self.m.r32(esi.wrapping_add(8));
                fl_a = ecx; fl_b = edi;
                if fl_a <= fl_b { pc = 0x402EE2; continue; }
                pc = 0x402EDD;
                continue;
            }
            0x402EDD => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x402EE2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x402EE2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x402E90, 0x402EE2);
                pc = 0x402EE2;
                continue;
            }
            0x402EE2 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x14);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x402EF1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_403030(&mut r) { self.gen_bt.push(0x402EF1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x402E90, 0x402EF1);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x402f00 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_402f00(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x402F00, 0);
        let mut pc = 0x402F00u32;
        loop {
            match pc {
            0x402F00 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(8));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x10));
                fl_a = self.m.r32(ebx.wrapping_add(0x14)); fl_b = ebp;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                if fl_a >= fl_b { pc = 0x402F18; continue; }
                pc = 0x402F13;
                continue;
            }
            0x402F13 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x402F18);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5f01aa(&mut r) { self.gen_bt.push(0x402F18); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x402F00, 0x402F18);
                pc = 0x402F18;
                continue;
            }
            0x402F18 => {
                edi = self.m.r32(ebx.wrapping_add(0x14));
                eax = self.m.r32(esp.wrapping_add(0x1C));
                fl_a = edi; fl_b = ebp;
                edi = edi.wrapping_sub(ebp);
                fl_a = eax; fl_b = edi;
                if fl_a >= fl_b { pc = 0x402F27; continue; }
                pc = 0x402F25;
                continue;
            }
            0x402F25 => {
                edi = eax;
                pc = 0x402F27;
                continue;
            }
            0x402F27 => {
                fl_a = esi; fl_b = ebx;
                if fl_a != fl_b { pc = 0x402F4A; continue; }
                pc = 0x402F2B;
                continue;
            }
            0x402F2B => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = ebp;
                edi = edi.wrapping_add(ebp);
                fl_a = edi; fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x402F37);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4030c0(&mut r) { self.gen_bt.push(0x402F37); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x402F00, 0x402F37);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x402F41);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4030c0(&mut r) { self.gen_bt.push(0x402F41); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x402F00, 0x402F41);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = esi;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x402F4A => {
                fl_a = edi; fl_b = 0xFFFFFFFE;
                if fl_a <= fl_b { pc = 0x402F54; continue; }
                pc = 0x402F4F;
                continue;
            }
            0x402F4F => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x402F54);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5f016b(&mut r) { self.gen_bt.push(0x402F54); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x402F00, 0x402F54);
                pc = 0x402F54;
                continue;
            }
            0x402F54 => {
                eax = self.m.r32(esi.wrapping_add(0x18));
                fl_a = eax; fl_b = edi;
                if fl_a >= fl_b { pc = 0x402F76; continue; }
                pc = 0x402F5B;
                continue;
            }
            0x402F5B => {
                eax = self.m.r32(esi.wrapping_add(0x14));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x402F67);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_403440(&mut r) { self.gen_bt.push(0x402F67); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x402F00, 0x402F67);
                fl_a = edi & edi; fl_b = 0;
                pc = 0x402F69;
                continue;
            }
            0x402F69 => {
                if fl_a == 0 { pc = 0x402FD1; continue; }
                pc = 0x402F6B;
                continue;
            }
            0x402F6B => {
                fl_a = self.m.r32(ebx.wrapping_add(0x18)); fl_b = 0x10;
                if fl_a < fl_b { pc = 0x402FA0; continue; }
                pc = 0x402F71;
                continue;
            }
            0x402F71 => {
                edx = self.m.r32(ebx.wrapping_add(4));
                pc = 0x402FA3;
                continue;
            }
            0x402F76 => {
                fl_a = edi & edi; fl_b = 0;
                if fl_a != 0 { pc = 0x402F69; continue; }
                pc = 0x402F7A;
                continue;
            }
            0x402F7A => {
                fl_a = eax; fl_b = 0x10;
                self.m.w32(esi.wrapping_add(0x14), (edi));
                if fl_a < fl_b { pc = 0x402F91; continue; }
                pc = 0x402F82;
                continue;
            }
            0x402F82 => {
                eax = self.m.r32(esi.wrapping_add(4));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w8(eax, (0) as u8);
                eax = esi;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x402F91 => {
                eax = esi.wrapping_add(4);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w8(eax, (0) as u8);
                eax = esi;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x402FA0 => {
                edx = ebx.wrapping_add(4);
                pc = 0x402FA3;
                continue;
            }
            0x402FA3 => {
                ecx = self.m.r32(esi.wrapping_add(0x18));
                fl_a = ecx; fl_b = 0x10;
                ebx = esi.wrapping_add(4);
                if fl_a < fl_b { pc = 0x402FB2; continue; }
                pc = 0x402FAE;
                continue;
            }
            0x402FAE => {
                eax = self.m.r32(ebx);
                pc = 0x402FB4;
                continue;
            }
            0x402FB2 => {
                eax = ebx;
                pc = 0x402FB4;
                continue;
            }
            0x402FB4 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = ebp;
                edx = edx.wrapping_add(ebp);
                fl_a = edx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x402FBF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1184(&mut r) { self.gen_bt.push(0x402FBF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x402F00, 0x402FBF);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                fl_a = self.m.r32(esi.wrapping_add(0x18)); fl_b = 0x10;
                self.m.w32(esi.wrapping_add(0x14), (edi));
                if fl_a < fl_b { pc = 0x402FCD; continue; }
                pc = 0x402FCB;
                continue;
            }
            0x402FCB => {
                ebx = self.m.r32(ebx);
                pc = 0x402FCD;
                continue;
            }
            0x402FCD => {
                self.m.w8(ebx.wrapping_add(edi.wrapping_mul(1)), (0) as u8);
                pc = 0x402FD1;
                continue;
            }
            0x402FD1 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = esi;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

    /// WA 0x403030 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_403030(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x403030, 0);
        let mut pc = 0x403030u32;
        loop {
            match pc {
            0x403030 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x18));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esi.wrapping_add(4));
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x40304E; continue; }
                pc = 0x403042;
                continue;
            }
            0x403042 => {
                eax = self.m.r32(esi.wrapping_add(8));
                ecx = eax;
                fl_a = ecx; fl_b = edi;
                ecx = ecx.wrapping_sub(edi);
                fl_c = (((ecx as i32) >> (2 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (2 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x403052; continue; }
                pc = 0x40304E;
                continue;
            }
            0x40304E => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x403071;
                continue;
            }
            0x403052 => {
                fl_a = edi; fl_b = eax;
                if fl_a <= fl_b { pc = 0x40305B; continue; }
                pc = 0x403056;
                continue;
            }
            0x403056 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40305B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x40305B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x403030, 0x40305B);
                pc = 0x40305B;
                continue;
            }
            0x40305B => {
                fl_a = ebp & ebp; fl_b = 0;
                if fl_a == 0 { pc = 0x403063; continue; }
                pc = 0x40305F;
                continue;
            }
            0x40305F => {
                fl_a = ebp; fl_b = esi;
                if fl_a == fl_b { pc = 0x403068; continue; }
                pc = 0x403063;
                continue;
            }
            0x403063 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x403068);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x403068); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x403030, 0x403068);
                pc = 0x403068;
                continue;
            }
            0x403068 => {
                ebx = self.m.r32(esp.wrapping_add(0x24));
                fl_a = ebx; fl_b = edi;
                ebx = ebx.wrapping_sub(edi);
                fl_c = (((ebx as i32) >> (2 - 1)) as u32) & 1;
                ebx = (((ebx as i32) >> (2 & 31)) as u32);
                fl_a = ebx; fl_b = 0;
                pc = 0x403071;
                continue;
            }
            0x403071 => {
                edx = self.m.r32(esp.wrapping_add(0x24));
                eax = self.m.r32(esp.wrapping_add(0x1C));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x403081);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_403150(&mut r) { self.gen_bt.push(0x403081); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x403030, 0x403081);
                edi = self.m.r32(esi.wrapping_add(4));
                fl_a = edi; fl_b = self.m.r32(esi.wrapping_add(8));
                if fl_a <= fl_b { pc = 0x40308E; continue; }
                pc = 0x403089;
                continue;
            }
            0x403089 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40308E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x40308E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x403030, 0x40308E);
                pc = 0x40308E;
                continue;
            }
            0x40308E => {
                self.m.w32(esp.wrapping_add(0x24), (edi));
                edi = edi.wrapping_add(ebx.wrapping_mul(4));
                fl_a = edi; fl_b = self.m.r32(esi.wrapping_add(8));
                if fl_a > fl_b { pc = 0x40309F; continue; }
                pc = 0x40309A;
                continue;
            }
            0x40309A => {
                fl_a = edi; fl_b = self.m.r32(esi.wrapping_add(4));
                if fl_a >= fl_b { pc = 0x4030A4; continue; }
                pc = 0x40309F;
                continue;
            }
            0x40309F => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4030A4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x4030A4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x403030, 0x4030A4);
                pc = 0x4030A4;
                continue;
            }
            0x4030A4 => {
                eax = self.m.r32(esp.wrapping_add(0x18));
                self.m.w32(eax.wrapping_add(4), (edi));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(eax, (esi));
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

    /// WA 0x4030c0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4030c0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4030C0, 0);
        let mut pc = 0x4030C0u32;
        loop {
            match pc {
            0x4030C0 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(8));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                fl_a = self.m.r32(esi.wrapping_add(0x14)); fl_b = ebx;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a >= fl_b { pc = 0x4030D3; continue; }
                pc = 0x4030CE;
                continue;
            }
            0x4030CE => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4030D3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5f01aa(&mut r) { self.gen_bt.push(0x4030D3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4030C0, 0x4030D3);
                pc = 0x4030D3;
                continue;
            }
            0x4030D3 => {
                eax = self.m.r32(esi.wrapping_add(0x14));
                edi = self.m.r32(esp.wrapping_add(0x14));
                fl_a = eax; fl_b = ebx;
                eax = eax.wrapping_sub(ebx);
                fl_a = eax; fl_b = edi;
                if fl_a >= fl_b { pc = 0x4030E2; continue; }
                pc = 0x4030E0;
                continue;
            }
            0x4030E0 => {
                edi = eax;
                pc = 0x4030E2;
                continue;
            }
            0x4030E2 => {
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x40313B; continue; }
                pc = 0x4030E6;
                continue;
            }
            0x4030E6 => {
                ecx = self.m.r32(esi.wrapping_add(0x18));
                fl_a = ecx; fl_b = 0x10;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esi.wrapping_add(4);
                if fl_a < fl_b { pc = 0x4030FB; continue; }
                pc = 0x4030F2;
                continue;
            }
            0x4030F2 => {
                edx = self.m.r32(ebp);
                self.m.w32(esp.wrapping_add(0x14), (edx));
                pc = 0x4030FF;
                continue;
            }
            0x4030FB => {
                self.m.w32(esp.wrapping_add(0x14), (ebp));
                pc = 0x4030FF;
                continue;
            }
            0x4030FF => {
                fl_a = ecx; fl_b = 0x10;
                if fl_a < fl_b { pc = 0x403109; continue; }
                pc = 0x403104;
                continue;
            }
            0x403104 => {
                edx = self.m.r32(ebp);
                pc = 0x40310B;
                continue;
            }
            0x403109 => {
                edx = ebp;
                pc = 0x40310B;
                continue;
            }
            0x40310B => {
                fl_a = eax; fl_b = edi;
                eax = eax.wrapping_sub(edi);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x18));
                let addo = ebx;
                eax = eax.wrapping_add(ebx);
                fl_a = eax; fl_b = addo;
                let addo = edi;
                eax = eax.wrapping_add(edi);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = ecx; fl_b = ebx;
                ecx = ecx.wrapping_sub(ebx);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = ebx;
                edx = edx.wrapping_add(ebx);
                fl_a = edx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x403122);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d11ff(&mut r) { self.gen_bt.push(0x403122); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4030C0, 0x403122);
                eax = self.m.r32(esi.wrapping_add(0x14));
                fl_a = eax; fl_b = edi;
                eax = eax.wrapping_sub(edi);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                fl_a = self.m.r32(esi.wrapping_add(0x18)); fl_b = 0x10;
                self.m.w32(esi.wrapping_add(0x14), (eax));
                if fl_a < fl_b { pc = 0x403136; continue; }
                pc = 0x403133;
                continue;
            }
            0x403133 => {
                ebp = self.m.r32(ebp);
                pc = 0x403136;
                continue;
            }
            0x403136 => {
                self.m.w8(eax.wrapping_add(ebp.wrapping_mul(1)), (0) as u8);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x40313B;
                continue;
            }
            0x40313B => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = esi;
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

    /// WA 0x403150 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_403150(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x403150, 0);
        let mut pc = 0x403150u32;
        loop {
            match pc {
            0x403150 => {
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                ecx = self.m.r32(eax);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x10));
                eax = self.m.r32(ebx.wrapping_add(4));
                fl_a = eax & eax; fl_b = 0;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x10), (ecx));
                if fl_a != 0 { pc = 0x40316C; continue; }
                pc = 0x403168;
                continue;
            }
            0x403168 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x403176;
                continue;
            }
            0x40316C => {
                ecx = self.m.r32(ebx.wrapping_add(0xC));
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                fl_c = (((ecx as i32) >> (2 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (2 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                edx = ecx;
                pc = 0x403176;
                continue;
            }
            0x403176 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x40317E; continue; }
                pc = 0x40317A;
                continue;
            }
            0x40317A => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x403186;
                continue;
            }
            0x40317E => {
                ecx = self.m.r32(ebx.wrapping_add(8));
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                fl_c = (((ecx as i32) >> (2 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (2 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                pc = 0x403186;
                continue;
            }
            0x403186 => {
                esi = 0x3FFFFFFF;
                fl_a = esi; fl_b = ecx;
                esi = esi.wrapping_sub(ecx);
                fl_a = esi; fl_b = 1;
                if fl_a >= fl_b { pc = 0x403197; continue; }
                pc = 0x403192;
                continue;
            }
            0x403192 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x403197);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5967b0(&mut r) { self.gen_bt.push(0x403197); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x403150, 0x403197);
                pc = 0x403197;
                continue;
            }
            0x403197 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x40319F; continue; }
                pc = 0x40319B;
                continue;
            }
            0x40319B => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x4031A7;
                continue;
            }
            0x40319F => {
                ecx = self.m.r32(ebx.wrapping_add(8));
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                fl_c = (((ecx as i32) >> (2 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (2 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                pc = 0x4031A7;
                continue;
            }
            0x4031A7 => {
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = edx; fl_b = ecx;
                if fl_a >= fl_b { pc = 0x4032B8; continue; }
                pc = 0x4031B2;
                continue;
            }
            0x4031B2 => {
                ecx = edx;
                fl_c = (ecx >> (1 - 1)) & 1;
                ecx = (ecx >> (1 & 31));
                fl_a = ecx; fl_b = 0;
                esi = 0x3FFFFFFF;
                fl_a = esi; fl_b = ecx;
                esi = esi.wrapping_sub(ecx);
                fl_a = esi; fl_b = edx;
                if fl_a >= fl_b { pc = 0x4031CF; continue; }
                pc = 0x4031C1;
                continue;
            }
            0x4031C1 => {
                self.m.w32(esp.wrapping_add(0x1C), (0));
                edx = self.m.r32(esp.wrapping_add(0x1C));
                pc = 0x4031D5;
                continue;
            }
            0x4031CF => {
                let addo = ecx;
                edx = edx.wrapping_add(ecx);
                fl_a = edx; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x1C), (edx));
                pc = 0x4031D5;
                continue;
            }
            0x4031D5 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x4031DD; continue; }
                pc = 0x4031D9;
                continue;
            }
            0x4031D9 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x4031E5;
                continue;
            }
            0x4031DD => {
                ecx = self.m.r32(ebx.wrapping_add(8));
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                fl_c = (((ecx as i32) >> (2 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (2 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                pc = 0x4031E5;
                continue;
            }
            0x4031E5 => {
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = edx; fl_b = ecx;
                if fl_a >= fl_b { pc = 0x403205; continue; }
                pc = 0x4031EC;
                continue;
            }
            0x4031EC => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x4031F4; continue; }
                pc = 0x4031F0;
                continue;
            }
            0x4031F0 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x4031FC;
                continue;
            }
            0x4031F4 => {
                ecx = self.m.r32(ebx.wrapping_add(8));
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                fl_c = (((ecx as i32) >> (2 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (2 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                pc = 0x4031FC;
                continue;
            }
            0x4031FC => {
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x1C), (ecx));
                edx = ecx;
                pc = 0x403205;
                continue;
            }
            0x403205 => {
                fl_a = edx & edx; fl_b = 0;
                if fl_a != 0 { pc = 0x40321B; continue; }
                pc = 0x403209;
                continue;
            }
            0x403209 => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x403210);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ab8(&mut r) { self.gen_bt.push(0x403210); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x403150, 0x403210);
                edx = eax;
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x14), (edx));
                pc = 0x403228;
                continue;
            }
            0x40321B => {
                ecx = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x403222);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5902e0(&mut r) { self.gen_bt.push(0x403222); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x403150, 0x403222);
                self.m.w32(esp.wrapping_add(0x14), (eax));
                edx = eax;
                pc = 0x403228;
                continue;
            }
            0x403228 => {
                ebp = self.m.r32(esp.wrapping_add(0x24));
                ecx = self.m.r32(ebx.wrapping_add(4));
                eax = ebp;
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                fl_c = (((eax as i32) >> (2 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (2 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_mul(4);
                edi = eax.wrapping_add(edx.wrapping_mul(1));
                if fl_a == 0 { pc = 0x40324E; continue; }
                pc = 0x403242;
                continue;
            }
            0x403242 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40324B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d11ff(&mut r) { self.gen_bt.push(0x40324B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x403150, 0x40324B);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                pc = 0x40324E;
                continue;
            }
            0x40324E => {
                edx = esp.wrapping_add(0x10);
                esi = 1;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40325C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_507cb0(&mut r) { self.gen_bt.push(0x40325C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x403150, 0x40325C);
                ecx = self.m.r32(ebx.wrapping_add(8));
                fl_a = ecx; fl_b = ebp;
                ecx = ecx.wrapping_sub(ebp);
                fl_c = (((ecx as i32) >> (2 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (2 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x403276; continue; }
                pc = 0x403266;
                continue;
            }
            0x403266 => {
                let addo = ecx;
                ecx = ecx.wrapping_add(ecx);
                fl_a = ecx; fl_b = addo;
                let addo = ecx;
                ecx = ecx.wrapping_add(ecx);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x403273);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d11ff(&mut r) { self.gen_bt.push(0x403273); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x403150, 0x403273);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                pc = 0x403276;
                continue;
            }
            0x403276 => {
                eax = self.m.r32(ebx.wrapping_add(4));
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x403281; continue; }
                pc = 0x40327D;
                continue;
            }
            0x40327D => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x403289;
                continue;
            }
            0x403281 => {
                esi = self.m.r32(ebx.wrapping_add(8));
                fl_a = esi; fl_b = eax;
                esi = esi.wrapping_sub(eax);
                fl_c = (((esi as i32) >> (2 - 1)) as u32) & 1;
                esi = (((esi as i32) >> (2 & 31)) as u32);
                fl_a = esi; fl_b = 0;
                pc = 0x403289;
                continue;
            }
            0x403289 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x403296; continue; }
                pc = 0x40328D;
                continue;
            }
            0x40328D => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x403293);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x403293); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x403150, 0x403293);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x403296;
                continue;
            }
            0x403296 => {
                eax = self.m.r32(esp.wrapping_add(0x14));
                edx = self.m.r32(esp.wrapping_add(0x1C));
                ecx = eax.wrapping_add(edx.wrapping_mul(4));
                edx = eax.wrapping_add(esi.wrapping_mul(4)).wrapping_add(4);
                self.m.w32(ebx.wrapping_add(0xC), (ecx));
                self.m.w32(ebx.wrapping_add(8), (edx));
                self.m.w32(ebx.wrapping_add(4), (eax));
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
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4032B8 => {
                esi = self.m.r32(ebx.wrapping_add(8));
                ebp = self.m.r32(esp.wrapping_add(0x24));
                eax = esi;
                fl_a = eax; fl_b = ebp;
                eax = eax.wrapping_sub(ebp);
                fl_c = (((eax as i32) >> (2 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (2 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = 1;
                eax = esi;
                if fl_a >= fl_b { pc = 0x403317; continue; }
                pc = 0x4032CD;
                continue;
            }
            0x4032CD => {
                ecx = ebp.wrapping_add(4);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4032D6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_597b50(&mut r) { self.gen_bt.push(0x4032D6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x403150, 0x4032D6);
                edi = self.m.r32(ebx.wrapping_add(8));
                ecx = edi;
                fl_a = ecx; fl_b = ebp;
                ecx = ecx.wrapping_sub(ebp);
                fl_c = (((ecx as i32) >> (2 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (2 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                esi = 1;
                fl_a = esi; fl_b = ecx;
                esi = esi.wrapping_sub(ecx);
                edx = esp.wrapping_add(0x10);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4032F0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_507cb0(&mut r) { self.gen_bt.push(0x4032F0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x403150, 0x4032F0);
                let addo = 4;
                { let v = (self.m.r32(ebx.wrapping_add(8)).wrapping_add(4)); self.m.w32(ebx.wrapping_add(8), v); }
                fl_a = self.m.r32(ebx.wrapping_add(8)); fl_b = addo;
                ebx = self.m.r32(ebx.wrapping_add(8));
                ecx = ebx.wrapping_sub(4);
                fl_a = ebp; fl_b = ecx;
                eax = ebp;
                if fl_a == fl_b { pc = 0x40335E; continue; }
                pc = 0x403300;
                continue;
            }
            0x403300 => {
                edx = self.m.r32(esp.wrapping_add(0x10));
                self.m.w32(eax, (edx));
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = ecx;
                if fl_a != fl_b { pc = 0x403300; continue; }
                pc = 0x40330D;
                continue;
            }
            0x40330D => {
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
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x403317 => {
                edi = esi.wrapping_sub(4);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x403322);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_597b50(&mut r) { self.gen_bt.push(0x403322); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x403150, 0x403322);
                fl_a = edi; fl_b = ebp;
                edi = edi.wrapping_sub(ebp);
                fl_c = (((edi as i32) >> (2 - 1)) as u32) & 1;
                edi = (((edi as i32) >> (2 & 31)) as u32);
                fl_a = edi; fl_b = 0;
                fl_a = edi & edi; fl_b = 0;
                self.m.w32(ebx.wrapping_add(8), (eax));
                if (fl_a as i32) <= 0 { pc = 0x403343; continue; }
                pc = 0x40332E;
                continue;
            }
            0x40332E => {
                eax = edi.wrapping_mul(4);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esi; fl_b = eax;
                esi = esi.wrapping_sub(eax);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x403340);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d11ff(&mut r) { self.gen_bt.push(0x403340); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x403150, 0x403340);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                pc = 0x403343;
                continue;
            }
            0x403343 => {
                eax = ebp.wrapping_add(4);
                fl_a = ebp; fl_b = eax;
                if fl_a == fl_b { pc = 0x40335E; continue; }
                pc = 0x40334A;
                continue;
            }
            0x40334A => {
                pc = 0x403350;
                continue;
            }
            0x403350 => {
                ecx = self.m.r32(esp.wrapping_add(0x10));
                self.m.w32(ebp, (ecx));
                let addo = 4;
                ebp = ebp.wrapping_add(4);
                fl_a = ebp; fl_b = addo;
                fl_a = ebp; fl_b = eax;
                if fl_a != fl_b { pc = 0x403350; continue; }
                pc = 0x40335E;
                continue;
            }
            0x40335E => {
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
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x403400 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_403400(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x403400, 0);
        let mut pc = 0x403400u32;
        loop {
            match pc {
            0x403400 => {
                edx = self.m.r32(esp.wrapping_add(4));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                eax = edx;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x18), (0xF));
                self.m.w32(esi.wrapping_add(0x14), (0));
                self.m.w8(esi.wrapping_add(4), (0) as u8);
                edi = eax.wrapping_add(1);
                pc = 0x403420;
                continue;
            }
            0x403420 => {
                ecx = (ecx & !0xFF) | (((self.m.r8(eax) as u32)) & 0xFF);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = (((ecx & 0xFF) & (ecx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x403420; continue; }
                pc = 0x403429;
                continue;
            }
            0x403429 => {
                fl_a = eax; fl_b = edi;
                eax = eax.wrapping_sub(edi);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x403434);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4035a0(&mut r) { self.gen_bt.push(0x403434); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x403400, 0x403434);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

    /// WA 0x403440 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_403440(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x403440, 0);
        let mut pc = 0x403440u32;
        loop {
            match pc {
            0x403440 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60A3B0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esp; fl_b = 0xC;
                esp = esp.wrapping_sub(0xC);
                eax = self.m.r32(ebp.wrapping_add(8));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = esi | 0xF;
                fl_a = esi; fl_b = 0;
                fl_a = esi; fl_b = 0xFFFFFFFE;
                edi = ecx;
                self.m.w32(ebp.wrapping_sub(0x10), (esp));
                self.m.w32(ebp.wrapping_sub(0x14), (edi));
                if fl_a <= fl_b { pc = 0x403477; continue; }
                pc = 0x403473;
                continue;
            }
            0x403473 => {
                esi = eax;
                pc = 0x403499;
                continue;
            }
            0x403477 => {
                ebx = self.m.r32(edi.wrapping_add(0x18));
                eax = 0xAAAAAAAB;
                { let p = (eax as u64) * (esi as u64); eax = p as u32; edx = (p >> 32) as u32; fl_a = (edx != 0) as u32; fl_b = 0; }
                ecx = ebx;
                fl_c = (ecx >> (1 - 1)) & 1;
                ecx = (ecx >> (1 & 31));
                fl_a = ecx; fl_b = 0;
                fl_c = (edx >> (1 - 1)) & 1;
                edx = (edx >> (1 & 31));
                fl_a = edx; fl_b = 0;
                fl_a = edx; fl_b = ecx;
                if fl_a >= fl_b { pc = 0x403499; continue; }
                pc = 0x40348B;
                continue;
            }
            0x40348B => {
                eax = 0xFFFFFFFE;
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                fl_a = ebx; fl_b = eax;
                if fl_a > fl_b { pc = 0x403499; continue; }
                pc = 0x403496;
                continue;
            }
            0x403496 => {
                esi = ecx.wrapping_add(ebx.wrapping_mul(1));
                pc = 0x403499;
                continue;
            }
            0x403499 => {
                ecx = esi.wrapping_add(1);
                self.m.w32(ebp.wrapping_sub(4), (0));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4034A8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_403670(&mut r) { self.gen_bt.push(0x4034A8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x403440, 0x4034A8);
                self.m.w32(ebp.wrapping_add(8), (eax));
                pc = 0x4034D1;
                continue;
            }
            0x4034D1 => {
                ebx = self.m.r32(ebp.wrapping_add(0xC));
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x4034F8; continue; }
                pc = 0x4034D8;
                continue;
            }
            0x4034D8 => {
                fl_a = self.m.r32(edi.wrapping_add(0x18)); fl_b = 0x10;
                if fl_a < fl_b { pc = 0x4034E3; continue; }
                pc = 0x4034DE;
                continue;
            }
            0x4034DE => {
                eax = self.m.r32(edi.wrapping_add(4));
                pc = 0x4034E6;
                continue;
            }
            0x4034E3 => {
                eax = edi.wrapping_add(4);
                pc = 0x4034E6;
                continue;
            }
            0x4034E6 => {
                edx = self.m.r32(ebp.wrapping_add(8));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi.wrapping_add(1);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4034F5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1184(&mut r) { self.gen_bt.push(0x4034F5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x403440, 0x4034F5);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                pc = 0x4034F8;
                continue;
            }
            0x4034F8 => {
                fl_a = self.m.r32(edi.wrapping_add(0x18)); fl_b = 0x10;
                if fl_a < fl_b { pc = 0x40350A; continue; }
                pc = 0x4034FE;
                continue;
            }
            0x4034FE => {
                eax = self.m.r32(edi.wrapping_add(4));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x403507);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x403507); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x403440, 0x403507);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x40350A;
                continue;
            }
            0x40350A => {
                fl_a = esi; fl_b = 0x10;
                ecx = self.m.r32(ebp.wrapping_add(8));
                eax = edi.wrapping_add(4);
                self.m.w8(eax, (0) as u8);
                self.m.w32(eax, (ecx));
                self.m.w32(edi.wrapping_add(0x18), (esi));
                self.m.w32(edi.wrapping_add(0x14), (ebx));
                if fl_a < fl_b { pc = 0x403522; continue; }
                pc = 0x403520;
                continue;
            }
            0x403520 => {
                eax = ecx;
                pc = 0x403522;
                continue;
            }
            0x403522 => {
                ecx = self.m.r32(ebp.wrapping_sub(0xC));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w8(eax.wrapping_add(ebx.wrapping_mul(1)), (0) as u8);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4035a0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4035a0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4035A0, 0);
        let mut pc = 0x4035A0u32;
        loop {
            match pc {
            0x4035A0 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                ecx = self.m.r32(esi.wrapping_add(0x18));
                fl_a = ecx; fl_b = 0x10;
                ebx = esi.wrapping_add(4);
                if fl_a < fl_b { pc = 0x4035B4; continue; }
                pc = 0x4035B0;
                continue;
            }
            0x4035B0 => {
                eax = self.m.r32(ebx);
                pc = 0x4035B6;
                continue;
            }
            0x4035B4 => {
                eax = ebx;
                pc = 0x4035B6;
                continue;
            }
            0x4035B6 => {
                ebp = self.m.r32(esp.wrapping_add(0x10));
                fl_a = ebp; fl_b = eax;
                if fl_a < fl_b { pc = 0x4035EF; continue; }
                pc = 0x4035BE;
                continue;
            }
            0x4035BE => {
                fl_a = ecx; fl_b = 0x10;
                if fl_a < fl_b { pc = 0x4035C7; continue; }
                pc = 0x4035C3;
                continue;
            }
            0x4035C3 => {
                eax = self.m.r32(ebx);
                pc = 0x4035C9;
                continue;
            }
            0x4035C7 => {
                eax = ebx;
                pc = 0x4035C9;
                continue;
            }
            0x4035C9 => {
                edx = self.m.r32(esi.wrapping_add(0x14));
                let addo = eax;
                edx = edx.wrapping_add(eax);
                fl_a = edx; fl_b = addo;
                fl_a = edx; fl_b = ebp;
                if fl_a <= fl_b { pc = 0x4035EF; continue; }
                pc = 0x4035D2;
                continue;
            }
            0x4035D2 => {
                fl_a = ecx; fl_b = 0x10;
                if fl_a < fl_b { pc = 0x4035D9; continue; }
                pc = 0x4035D7;
                continue;
            }
            0x4035D7 => {
                ebx = self.m.r32(ebx);
                pc = 0x4035D9;
                continue;
            }
            0x4035D9 => {
                eax = self.m.r32(esp.wrapping_add(0x14));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = ebp; fl_b = ebx;
                ebp = ebp.wrapping_sub(ebx);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4035E9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_402f00(&mut r) { self.gen_bt.push(0x4035E9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4035A0, 0x4035E9);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4035EF => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0x18));
                fl_a = edi; fl_b = 0xFFFFFFFE;
                if fl_a <= fl_b { pc = 0x4035FE; continue; }
                pc = 0x4035F9;
                continue;
            }
            0x4035F9 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4035FE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5f016b(&mut r) { self.gen_bt.push(0x4035FE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4035A0, 0x4035FE);
                pc = 0x4035FE;
                continue;
            }
            0x4035FE => {
                eax = self.m.r32(esi.wrapping_add(0x18));
                fl_a = eax; fl_b = edi;
                if fl_a >= fl_b { pc = 0x403621; continue; }
                pc = 0x403605;
                continue;
            }
            0x403605 => {
                ecx = self.m.r32(esi.wrapping_add(0x14));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x403611);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_403440(&mut r) { self.gen_bt.push(0x403611); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4035A0, 0x403611);
                fl_a = edi & edi; fl_b = 0;
                pc = 0x403613;
                continue;
            }
            0x403613 => {
                if fl_a == 0 { pc = 0x403658; continue; }
                pc = 0x403615;
                continue;
            }
            0x403615 => {
                ecx = self.m.r32(esi.wrapping_add(0x18));
                fl_a = ecx; fl_b = 0x10;
                if fl_a < fl_b { pc = 0x40363B; continue; }
                pc = 0x40361D;
                continue;
            }
            0x40361D => {
                eax = self.m.r32(ebx);
                pc = 0x40363D;
                continue;
            }
            0x403621 => {
                fl_a = edi & edi; fl_b = 0;
                if fl_a != 0 { pc = 0x403613; continue; }
                pc = 0x403625;
                continue;
            }
            0x403625 => {
                fl_a = eax; fl_b = 0x10;
                self.m.w32(esi.wrapping_add(0x14), (edi));
                if fl_a < fl_b { pc = 0x40362F; continue; }
                pc = 0x40362D;
                continue;
            }
            0x40362D => {
                ebx = self.m.r32(ebx);
                pc = 0x40362F;
                continue;
            }
            0x40362F => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = esi;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w8(ebx, (0) as u8);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x40363B => {
                eax = ebx;
                pc = 0x40363D;
                continue;
            }
            0x40363D => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x403646);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1184(&mut r) { self.gen_bt.push(0x403646); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4035A0, 0x403646);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                fl_a = self.m.r32(esi.wrapping_add(0x18)); fl_b = 0x10;
                self.m.w32(esi.wrapping_add(0x14), (edi));
                if fl_a < fl_b { pc = 0x403654; continue; }
                pc = 0x403652;
                continue;
            }
            0x403652 => {
                ebx = self.m.r32(ebx);
                pc = 0x403654;
                continue;
            }
            0x403654 => {
                self.m.w8(ebx.wrapping_add(edi.wrapping_mul(1)), (0) as u8);
                pc = 0x403658;
                continue;
            }
            0x403658 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = esi;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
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

    /// WA 0x403670 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_403670(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x403670, 0);
        let mut pc = 0x403670u32;
        loop {
            match pc {
            0x403670 => {
                fl_a = esp; fl_b = 0x10;
                esp = esp.wrapping_sub(0x10);
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x403686; continue; }
                pc = 0x403677;
                continue;
            }
            0x403677 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x403679;
                continue;
            }
            0x403679 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40367F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ab8(&mut r) { self.gen_bt.push(0x40367F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x403670, 0x40367F);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x403686 => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                edx = 0;
                fl_a = 0; fl_b = 0;
                { let n = ((edx as u64) << 32) | eax as u64; let d = ecx as u64; if d == 0 { return Err(Gap::Insn(0x40368B)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                fl_a = eax; fl_b = 1;
                if fl_a >= fl_b { pc = 0x403679; continue; }
                pc = 0x403692;
                continue;
            }
            0x403692 => {
                eax = esp;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(8);
                self.m.w32(esp.wrapping_add(4), (0));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4036A7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1321(&mut r) { self.gen_bt.push(0x4036A7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x403670, 0x4036A7);
                { let v = 0x681DA8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(8);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0xC), (0x622BC4));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4036BE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d8c87(&mut r) { self.gen_bt.push(0x4036BE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x403670, 0x4036BE);
                return Err(Gap::Insn(0x4036BE));
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4038b0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4038b0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4038B0, 0);
        let mut pc = 0x4038B0u32;
        loop {
            match pc {
            0x4038B0 => {
                eax = self.m.r32(esp.wrapping_add(0x10));
                edx = self.m.r32(esp.wrapping_add(0xC));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0xC));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0xC));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A648);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4038CB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4038CB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4038B0, 0x4038CB);
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4038d0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4038d0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4038D0, 0);
        let mut pc = 0x4038D0u32;
        loop {
            match pc {
            0x4038D0 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4038D5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c8470(&mut r) { self.gen_bt.push(0x4038D5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4038D0, 0x4038D5);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x4038E2; continue; }
                pc = 0x4038D9;
                continue;
            }
            0x4038D9 => {
                edx = self.m.r32(eax);
                ecx = eax;
                eax = self.m.r32(edx.wrapping_add(0x74));
                pc = eax;
                continue;
            }
            0x4038E2 => {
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

    /// WA 0x403c60 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_403c60(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x403C60, 0);
        let mut pc = 0x403C60u32;
        loop {
            match pc {
            0x403C60 => {
                fl_a = self.m.r32(esi.wrapping_add(4)); fl_b = 0;
                if fl_a != fl_b { pc = 0x403C76; continue; }
                pc = 0x403C66;
                continue;
            }
            0x403C66 => {
                ecx = self.m.r32(0x79D6D4);
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x58));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x403C73);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x403C73); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x403C60, 0x403C73);
                self.m.w32(esi.wrapping_add(4), (eax));
                pc = 0x403C76;
                continue;
            }
            0x403C76 => {
                edx = self.m.r32(esp.wrapping_add(0x1C));
                ecx = self.m.r32(0x79D6D4);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x1C));
                eax = self.m.r32(ecx);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x1C));
                eax = self.m.r32(eax.wrapping_add(0x5C));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x1C));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x1C));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x1C));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x1C));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esi.wrapping_add(4));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x403CAC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x403CAC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x403C60, 0x403CAC);
                eax = edi;
                esp = esp.wrapping_add(0x20);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

}
