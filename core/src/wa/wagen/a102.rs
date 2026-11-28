//! Part of wagen.rs (generated: do not edit).

use crate::wa::call::Regs;
use crate::wa::{Gap, Wa};

impl Wa {
    /// WA 0x409b80 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_409b80(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x409B80, 0);
        let mut pc = 0x409B80u32;
        loop {
            match pc {
            0x409B80 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esi.wrapping_add(8));
                fl_a = self.m.r32(esi.wrapping_add(4)); fl_b = ebx;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a <= fl_b { pc = 0x409B98; continue; }
                pc = 0x409B93;
                continue;
            }
            0x409B93 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x409B98);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x409B98); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x409B80, 0x409B98);
                pc = 0x409B98;
                continue;
            }
            0x409B98 => {
                edi = self.m.r32(esi.wrapping_add(4));
                fl_a = edi; fl_b = self.m.r32(esi.wrapping_add(8));
                if fl_a <= fl_b { pc = 0x409BA5; continue; }
                pc = 0x409BA0;
                continue;
            }
            0x409BA0 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x409BA5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x409BA5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x409B80, 0x409BA5);
                pc = 0x409BA5;
                continue;
            }
            0x409BA5 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x18);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x409BB4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_409bc0(&mut r) { self.gen_bt.push(0x409BB4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x409B80, 0x409BB4);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x409bc0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_409bc0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x409BC0, 0);
        let mut pc = 0x409BC0u32;
        loop {
            match pc {
            0x409BC0 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(8));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x10));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0x1C));
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x409BDA; continue; }
                pc = 0x409BD4;
                continue;
            }
            0x409BD4 => {
                fl_a = edi; fl_b = self.m.r32(esp.wrapping_add(0x24));
                if fl_a == fl_b { pc = 0x409BDF; continue; }
                pc = 0x409BDA;
                continue;
            }
            0x409BDA => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x409BDF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x409BDF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x409BC0, 0x409BDF);
                pc = 0x409BDF;
                continue;
            }
            0x409BDF => {
                esi = self.m.r32(esp.wrapping_add(0x20));
                edx = self.m.r32(esp.wrapping_add(0x28));
                fl_a = esi; fl_b = edx;
                if fl_a == fl_b { pc = 0x409C14; continue; }
                pc = 0x409BEB;
                continue;
            }
            0x409BEB => {
                eax = self.m.r32(ebx.wrapping_add(8));
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (2 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (2 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                ecx = eax.wrapping_mul(4);
                edi = ecx.wrapping_add(esi.wrapping_mul(1));
                if (fl_a as i32) <= 0 { pc = 0x409C0D; continue; }
                pc = 0x409C01;
                continue;
            }
            0x409C01 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x409C0A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d11ff(&mut r) { self.gen_bt.push(0x409C0A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x409BC0, 0x409C0A);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                pc = 0x409C0D;
                continue;
            }
            0x409C0D => {
                self.m.w32(ebx.wrapping_add(8), (edi));
                edi = self.m.r32(esp.wrapping_add(0x1C));
                pc = 0x409C14;
                continue;
            }
            0x409C14 => {
                self.m.w32(ebp, (edi));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ebp.wrapping_add(4), (esi));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = ebp;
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

    /// WA 0x409c30 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_409c30(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x409C30, 0);
        let mut pc = 0x409C30u32;
        loop {
            match pc {
            0x409C30 => {
                ecx = self.m.r32(esp.wrapping_add(8));
                eax = esp.wrapping_add(0xC);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0xC));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x409C43);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_409c50(&mut r) { self.gen_bt.push(0x409C43); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x409C30, 0x409C43);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x409c50 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_409c50(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x409C50, 0);
        let mut pc = 0x409C50u32;
        loop {
            match pc {
            0x409C50 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(8));
                fl_a = ebx & ebx; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                if fl_a != 0 { pc = 0x409C66; continue; }
                pc = 0x409C5C;
                continue;
            }
            0x409C5C => {
                { let v = 0x80070057; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x409C66);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_401090(&mut r) { self.gen_bt.push(0x409C66); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x409C50, 0x409C66);
                pc = 0x409C66;
                continue;
            }
            0x409C66 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x14));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x409C73);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d17eb(&mut r) { self.gen_bt.push(0x409C73); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x409C50, 0x409C73);
                esi = eax;
                eax = self.m.r32(edi);
                edx = self.m.r32(eax.wrapping_sub(8));
                fl_a = eax; fl_b = 0x10;
                eax = eax.wrapping_sub(0x10);
                ecx = 1;
                fl_a = ecx; fl_b = self.m.r32(eax.wrapping_add(0xC));
                ecx = ecx.wrapping_sub(self.m.r32(eax.wrapping_add(0xC)));
                fl_a = edx; fl_b = esi;
                edx = edx.wrapping_sub(esi);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                ecx = ecx | edx;
                fl_a = ecx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x409C96; continue; }
                pc = 0x409C8E;
                continue;
            }
            0x409C8E => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x409C96);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_401f40(&mut r) { self.gen_bt.push(0x409C96); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x409C50, 0x409C96);
                pc = 0x409C96;
                continue;
            }
            0x409C96 => {
                ecx = self.m.r32(edi);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi.wrapping_add(1);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x409CA4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1676(&mut r) { self.gen_bt.push(0x409CA4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x409C50, 0x409CA4);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                fl_a = esi & esi; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x409CC2; continue; }
                pc = 0x409CAB;
                continue;
            }
            0x409CAB => {
                eax = self.m.r32(edi);
                fl_a = esi; fl_b = self.m.r32(eax.wrapping_sub(8));
                if (fl_a as i32) > (fl_b as i32) { pc = 0x409CC2; continue; }
                pc = 0x409CB2;
                continue;
            }
            0x409CB2 => {
                self.m.w32(eax.wrapping_sub(0xC), (esi));
                edx = self.m.r32(edi);
                self.m.w8(esi.wrapping_add(edx.wrapping_mul(1)), (0) as u8);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x409CC2 => {
                { let v = 0x80070057; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x409CCC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_401090(&mut r) { self.gen_bt.push(0x409CCC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x409C50, 0x409CCC);
                return Err(Gap::Insn(0x409CCC));
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x40b480 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_40b480(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x40B480, 0);
        let mut pc = 0x40B480u32;
        loop {
            match pc {
            0x40B480 => {
                edx = self.m.r32(esp.wrapping_add(4));
                fl_a = edx & edx; fl_b = 0;
                if fl_a != 0 { pc = 0x40B492; continue; }
                pc = 0x40B488;
                continue;
            }
            0x40B488 => {
                { let v = 0x80004005; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40B492);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_401090(&mut r) { self.gen_bt.push(0x40B492); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40B480, 0x40B492);
                pc = 0x40B492;
                continue;
            }
            0x40B492 => {
                eax = self.m.r32(ecx);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40B49B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1bce(&mut r) { self.gen_bt.push(0x40B49B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40B480, 0x40B49B);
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

    /// WA 0x40bae0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_40bae0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x40BAE0, 0);
        let mut pc = 0x40BAE0u32;
        loop {
            match pc {
            0x40BAE0 => {
                eax = self.m.r32(esp.wrapping_add(4));
                eax = self.m.r32(eax);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = eax; fl_b = 0x10;
                eax = eax.wrapping_sub(0x10);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40BAF2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_401f90(&mut r) { self.gen_bt.push(0x40BAF2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40BAE0, 0x40BAF2);
                let addo = 0x10;
                eax = eax.wrapping_add(0x10);
                fl_a = eax; fl_b = addo;
                self.m.w32(esi, (eax));
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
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

    /// WA 0x40bb60 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_40bb60(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x40BB60, 0);
        let mut pc = 0x40BB60u32;
        loop {
            match pc {
            0x40BB60 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(ebp.wrapping_add(8));
                eax = self.m.r32(ebx.wrapping_add(0xA0));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(eax);
                edx = self.m.r32(esi.wrapping_add(4));
                let addo = 0x9C;
                ebx = ebx.wrapping_add(0x9C);
                fl_a = ebx; fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp.wrapping_add(0xC);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40BB89);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_404750(&mut r) { self.gen_bt.push(0x40BB89); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40BB60, 0x40BB89);
                ecx = ebx;
                edi = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40BB92);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_404790(&mut r) { self.gen_bt.push(0x40BB92); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40BB60, 0x40BB92);
                self.m.w32(esi.wrapping_add(4), (edi));
                eax = self.m.r32(edi.wrapping_add(4));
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
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x40bbb0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_40bbb0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x40BBB0, 0);
        let mut pc = 0x40BBB0u32;
        loop {
            match pc {
            0x40BBB0 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                fl_a = esp; fl_b = 0x14;
                esp = esp.wrapping_sub(0x14);
                fl_a = (((self.m.r8(ebp.wrapping_add(0x14)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(ebp.wrapping_add(0xC));
                esi = ecx;
                if fl_a != fl_b { pc = 0x40BC45; continue; }
                pc = 0x40BBC7;
                continue;
            }
            0x40BBC7 => {
                eax = self.m.r32(esi.wrapping_add(0xA8));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x40BC45; continue; }
                pc = 0x40BBD1;
                continue;
            }
            0x40BBD1 => {
                fl_a = esi; fl_b = self.m.r32(eax.wrapping_add(0x10C));
                if fl_a != fl_b { pc = 0x40BC45; continue; }
                pc = 0x40BBD9;
                continue;
            }
            0x40BBD9 => {
                ebx = self.m.r32(ebp.wrapping_add(8));
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x40BBE4; continue; }
                pc = 0x40BBE0;
                continue;
            }
            0x40BBE0 => {
                eax = ebx;
                pc = 0x40BC09;
                continue;
            }
            0x40BBE4 => {
                eax = self.m.r32(edi);
                ecx = self.m.r32(edi.wrapping_add(4));
                self.m.w32(esp.wrapping_add(0x10), (eax));
                eax = self.m.r32(esi.wrapping_add(8));
                edx = esp.wrapping_add(0x10);
                self.m.w32(esp.wrapping_add(0x14), (ecx));
                ecx = self.m.r32(eax.wrapping_add(0x20));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A60C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40BC03);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40BC03); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40BBB0, 0x40BC03);
                ebx = esp.wrapping_add(0x10);
                eax = ebx;
                pc = 0x40BC09;
                continue;
            }
            0x40BC09 => {
                edx = self.m.r32(ebp.wrapping_add(0x10));
                ecx = self.m.r32(esi.wrapping_add(0xA8));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x54;
                ecx = ecx.wrapping_add(0x54);
                fl_a = ecx; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40BC20);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_40bbb0(&mut r) { self.gen_bt.push(0x40BC20); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40BBB0, 0x40BC20);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x40BC48; continue; }
                pc = 0x40BC24;
                continue;
            }
            0x40BC24 => {
                esi = self.m.r32(esi.wrapping_add(0xA8));
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x40BC3A; continue; }
                pc = 0x40BC2E;
                continue;
            }
            0x40BC2E => {
                eax = esi.wrapping_add(0x54);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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
            0x40BC3A => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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
            0x40BC45 => {
                ebx = self.m.r32(ebp.wrapping_add(8));
                pc = 0x40BC48;
                continue;
            }
            0x40BC48 => {
                fl_a = edi & edi; fl_b = 0;
                if fl_a != 0 { pc = 0x40BC6F; continue; }
                pc = 0x40BC4C;
                continue;
            }
            0x40BC4C => {
                eax = self.m.r32(ebx);
                ecx = self.m.r32(ebx.wrapping_add(4));
                self.m.w32(esp.wrapping_add(0x18), (eax));
                eax = self.m.r32(esi.wrapping_add(8));
                edx = esp.wrapping_add(0x18);
                self.m.w32(esp.wrapping_add(0x1C), (ecx));
                ecx = self.m.r32(eax.wrapping_add(0x20));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A694);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40BC6B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40BC6B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40BBB0, 0x40BC6B);
                edi = esp.wrapping_add(0x18);
                pc = 0x40BC6F;
                continue;
            }
            0x40BC6F => {
                edx = self.m.r32(edi.wrapping_add(4));
                eax = self.m.r32(edi);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi.wrapping_add(0x5C);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A610);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40BC80);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40BC80); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40BBB0, 0x40BC80);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x40BC3A; continue; }
                pc = 0x40BC84;
                continue;
            }
            0x40BC84 => {
                fl_a = (((self.m.r8(ebp.wrapping_add(0x10)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x40BCDC; continue; }
                pc = 0x40BC8A;
                continue;
            }
            0x40BC8A => {
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x40BC92; continue; }
                pc = 0x40BC8E;
                continue;
            }
            0x40BC8E => {
                eax = ebx;
                pc = 0x40BCB5;
                continue;
            }
            0x40BC92 => {
                edx = self.m.r32(edi);
                eax = self.m.r32(edi.wrapping_add(4));
                self.m.w32(esp.wrapping_add(0x10), (edx));
                edx = self.m.r32(esi.wrapping_add(8));
                ecx = esp.wrapping_add(0x10);
                self.m.w32(esp.wrapping_add(0x14), (eax));
                eax = self.m.r32(edx.wrapping_add(0x20));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A60C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40BCB1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40BCB1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40BBB0, 0x40BCB1);
                eax = esp.wrapping_add(0x10);
                pc = 0x40BCB5;
                continue;
            }
            0x40BCB5 => {
                ecx = self.m.r32(eax.wrapping_add(4));
                edx = self.m.r32(eax);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A604);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40BCC2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40BCC2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40BBB0, 0x40BCC2);
                ecx = self.m.r32(esi.wrapping_add(8));
                ecx = self.m.r32(ecx.wrapping_add(0x20));
                fl_a = eax; fl_b = ecx;
                if fl_a == fl_b { pc = 0x40BCDC; continue; }
                pc = 0x40BCCC;
                continue;
            }
            0x40BCCC => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A600);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40BCD4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40BCD4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40BBB0, 0x40BCD4);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x40BC3A; continue; }
                pc = 0x40BCDC;
                continue;
            }
            0x40BCDC => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = esi;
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

    /// WA 0x40bd30 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_40bd30(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x40BD30, 0);
        let mut pc = 0x40BD30u32;
        loop {
            match pc {
            0x40BD30 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60CF2B; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x18));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esi, (0x645460));
                self.m.w32(esi.wrapping_add(0x70), (edi));
                self.m.w32(esi.wrapping_add(0x74), (edi));
                self.m.w32(esi.wrapping_add(0x78), (edi));
                self.m.w32(esp.wrapping_add(0x14), (edi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40BD66);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_40cca0(&mut r) { self.gen_bt.push(0x40BD66); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40BD30, 0x40BD66);
                ecx = self.m.r32(esp.wrapping_add(0xC));
                self.m.w32(esi.wrapping_add(0xA0), (eax));
                self.m.w32(esi.wrapping_add(0xA4), (edi));
                self.m.w32(esi.wrapping_add(8), (edi));
                self.m.w32(esi.wrapping_add(0x7C), (edi));
                self.m.w32(esi.wrapping_add(0x80), (edi));
                self.m.w32(esi.wrapping_add(0x94), (edi));
                self.m.w32(esi.wrapping_add(0x84), (edi));
                self.m.w32(esi.wrapping_add(0x8C), (edi));
                self.m.w32(esi.wrapping_add(0x90), (edi));
                self.m.w32(esi.wrapping_add(0xA8), (edi));
                self.m.w32(esi.wrapping_add(4), (edi));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

    /// WA 0x40bde0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_40bde0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x40BDE0, 0);
        let mut pc = 0x40BDE0u32;
        loop {
            match pc {
            0x40BDE0 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60A8E8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                self.m.w32(esp.wrapping_add(0xC), (edi));
                self.m.w32(edi, (0x645460));
                self.m.w32(esp.wrapping_add(0x18), (1));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40BE12);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_40be60(&mut r) { self.gen_bt.push(0x40BE12); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40BDE0, 0x40BE12);
                esi = edi.wrapping_add(0x9C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40BE1D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_40ccc0(&mut r) { self.gen_bt.push(0x40BE1D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40BDE0, 0x40BE1D);
                eax = self.m.r32(esi.wrapping_add(4));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40BE26);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x40BE26); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40BDE0, 0x40BE26);
                ebx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esi.wrapping_add(4), (ebx));
                eax = self.m.r32(edi.wrapping_add(0x70));
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                fl_a = eax; fl_b = ebx;
                if fl_a == fl_b { pc = 0x40BE3E; continue; }
                pc = 0x40BE35;
                continue;
            }
            0x40BE35 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40BE3B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x40BE3B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40BDE0, 0x40BE3B);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x40BE3E;
                continue;
            }
            0x40BE3E => {
                ecx = self.m.r32(esp.wrapping_add(0x10));
                self.m.w32(edi.wrapping_add(0x70), (ebx));
                self.m.w32(edi.wrapping_add(0x74), (ebx));
                self.m.w32(edi.wrapping_add(0x78), (ebx));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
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

    /// WA 0x40be60 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_40be60(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x40BE60, 0);
        let mut pc = 0x40BE60u32;
        loop {
            match pc {
            0x40BE60 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = ecx.wrapping_add(0x6C);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ebp.wrapping_add(4));
                fl_a = esi; fl_b = self.m.r32(ebp.wrapping_add(8));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a <= fl_b { pc = 0x40BE7D; continue; }
                pc = 0x40BE78;
                continue;
            }
            0x40BE78 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40BE7D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x40BE7D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40BE60, 0x40BE7D);
                pc = 0x40BE7D;
                continue;
            }
            0x40BE7D => {
                ebx = ebp;
                pc = 0x40BE80;
                continue;
            }
            0x40BE80 => {
                edi = self.m.r32(ebp.wrapping_add(8));
                fl_a = self.m.r32(ebp.wrapping_add(4)); fl_b = edi;
                if fl_a <= fl_b { pc = 0x40BE8D; continue; }
                pc = 0x40BE88;
                continue;
            }
            0x40BE88 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40BE8D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x40BE8D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40BE60, 0x40BE8D);
                pc = 0x40BE8D;
                continue;
            }
            0x40BE8D => {
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x40BE95; continue; }
                pc = 0x40BE91;
                continue;
            }
            0x40BE91 => {
                fl_a = ebx; fl_b = ebp;
                if fl_a == fl_b { pc = 0x40BE9A; continue; }
                pc = 0x40BE95;
                continue;
            }
            0x40BE95 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40BE9A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x40BE9A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40BE60, 0x40BE9A);
                pc = 0x40BE9A;
                continue;
            }
            0x40BE9A => {
                fl_a = esi; fl_b = edi;
                if fl_a == fl_b { pc = 0x40BF0B; continue; }
                pc = 0x40BE9E;
                continue;
            }
            0x40BE9E => {
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a != 0 { pc = 0x40BEA7; continue; }
                pc = 0x40BEA2;
                continue;
            }
            0x40BEA2 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40BEA7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x40BEA7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40BE60, 0x40BEA7);
                pc = 0x40BEA7;
                continue;
            }
            0x40BEA7 => {
                fl_a = esi; fl_b = self.m.r32(ebx.wrapping_add(8));
                if fl_a < fl_b { pc = 0x40BEB1; continue; }
                pc = 0x40BEAC;
                continue;
            }
            0x40BEAC => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40BEB1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x40BEB1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40BE60, 0x40BEB1);
                pc = 0x40BEB1;
                continue;
            }
            0x40BEB1 => {
                fl_a = self.m.r32(esi); fl_b = 0;
                if fl_a == fl_b { pc = 0x40BEF9; continue; }
                pc = 0x40BEB6;
                continue;
            }
            0x40BEB6 => {
                fl_a = esi; fl_b = self.m.r32(ebx.wrapping_add(8));
                if fl_a < fl_b { pc = 0x40BEC0; continue; }
                pc = 0x40BEBB;
                continue;
            }
            0x40BEBB => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40BEC0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x40BEC0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40BE60, 0x40BEC0);
                pc = 0x40BEC0;
                continue;
            }
            0x40BEC0 => {
                eax = self.m.r32(esi);
                fl_a = self.m.r32(eax.wrapping_add(4)); fl_b = 0;
                if fl_a != fl_b { pc = 0x40BED3; continue; }
                pc = 0x40BEC8;
                continue;
            }
            0x40BEC8 => {
                eax = self.m.r32(0x7A0F1C);
                self.m.w32(esp.wrapping_add(0x14), (eax));
                pc = 0x40BEE1;
                continue;
            }
            0x40BED3 => {
                ecx = self.m.r32(eax.wrapping_add(4));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x18));
                edx = esp.wrapping_add(0x14);
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40BEE1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40BEE1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40BE60, 0x40BEE1);
                pc = 0x40BEE1;
                continue;
            }
            0x40BEE1 => {
                fl_a = esi; fl_b = self.m.r32(ebx.wrapping_add(8));
                if fl_a < fl_b { pc = 0x40BEEB; continue; }
                pc = 0x40BEE6;
                continue;
            }
            0x40BEE6 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40BEEB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x40BEEB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40BE60, 0x40BEEB);
                pc = 0x40BEEB;
                continue;
            }
            0x40BEEB => {
                ecx = self.m.r32(esi);
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x40BEF9; continue; }
                pc = 0x40BEF1;
                continue;
            }
            0x40BEF1 => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40BEF9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40BEF9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40BE60, 0x40BEF9);
                pc = 0x40BEF9;
                continue;
            }
            0x40BEF9 => {
                fl_a = esi; fl_b = self.m.r32(ebx.wrapping_add(8));
                if fl_a < fl_b { pc = 0x40BF03; continue; }
                pc = 0x40BEFE;
                continue;
            }
            0x40BEFE => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40BF03);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x40BF03); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40BE60, 0x40BF03);
                pc = 0x40BF03;
                continue;
            }
            0x40BF03 => {
                let addo = 4;
                esi = esi.wrapping_add(4);
                fl_a = esi; fl_b = addo;
                pc = 0x40BE80;
                continue;
            }
            0x40BF0B => {
                edi = self.m.r32(ebp.wrapping_add(8));
                fl_a = self.m.r32(ebp.wrapping_add(4)); fl_b = edi;
                if fl_a <= fl_b { pc = 0x40BF18; continue; }
                pc = 0x40BF13;
                continue;
            }
            0x40BF13 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40BF18);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x40BF18); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40BE60, 0x40BF18);
                pc = 0x40BF18;
                continue;
            }
            0x40BF18 => {
                esi = self.m.r32(ebp.wrapping_add(4));
                fl_a = esi; fl_b = self.m.r32(ebp.wrapping_add(8));
                if fl_a <= fl_b { pc = 0x40BF25; continue; }
                pc = 0x40BF20;
                continue;
            }
            0x40BF20 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40BF25);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x40BF25); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40BE60, 0x40BF25);
                pc = 0x40BF25;
                continue;
            }
            0x40BF25 => {
                fl_a = esi; fl_b = edi;
                if fl_a == fl_b { pc = 0x40BF4E; continue; }
                pc = 0x40BF29;
                continue;
            }
            0x40BF29 => {
                eax = self.m.r32(ebp.wrapping_add(8));
                fl_a = eax; fl_b = edi;
                eax = eax.wrapping_sub(edi);
                fl_c = (((eax as i32) >> (2 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (2 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                ecx = eax.wrapping_mul(4);
                ebx = ecx.wrapping_add(esi.wrapping_mul(1));
                if (fl_a as i32) <= 0 { pc = 0x40BF4B; continue; }
                pc = 0x40BF3F;
                continue;
            }
            0x40BF3F => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40BF48);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d11ff(&mut r) { self.gen_bt.push(0x40BF48); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40BE60, 0x40BF48);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                pc = 0x40BF4B;
                continue;
            }
            0x40BF4B => {
                self.m.w32(ebp.wrapping_add(8), (ebx));
                pc = 0x40BF4E;
                continue;
            }
            0x40BF4E => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x40bf60 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_40bf60(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x40BF60, 0);
        let mut pc = 0x40BF60u32;
        loop {
            match pc {
            0x40BF60 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                eax = self.m.r32(esi.wrapping_add(8));
                fl_a = eax & eax; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == 0 { pc = 0x40BF74; continue; }
                pc = 0x40BF71;
                continue;
            }
            0x40BF71 => {
                eax = self.m.r32(eax.wrapping_add(0x20));
                pc = 0x40BF74;
                continue;
            }
            0x40BF74 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A658);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40BF7B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40BF7B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40BF60, 0x40BF7B);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x40BFB8; continue; }
                pc = 0x40BF7F;
                continue;
            }
            0x40BF7F => {
                eax = self.m.r32(esi.wrapping_add(0x8C));
                fl_a = eax & eax; fl_b = 0;
                edi = self.m.r32(ebp.wrapping_add(8));
                self.m.w32(esi.wrapping_add(0x88), (eax));
                if fl_a != 0 { pc = 0x40BF9C; continue; }
                pc = 0x40BF92;
                continue;
            }
            0x40BF92 => {
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0xC));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40BF9C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40BF9C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40BF60, 0x40BF9C);
                pc = 0x40BF9C;
                continue;
            }
            0x40BF9C => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40BFA2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_40c1c0(&mut r) { self.gen_bt.push(0x40BFA2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40BF60, 0x40BFA2);
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(8));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40BFAC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x40BFAC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x40BF60, 0x40BFAC);
                eax = self.m.r32(esi.wrapping_add(0x88));
                self.m.w32(esi.wrapping_add(0x8C), (eax));
                pc = 0x40BFB8;
                continue;
            }
            0x40BFB8 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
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

}
