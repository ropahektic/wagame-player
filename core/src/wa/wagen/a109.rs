//! Part of wagen.rs (generated: do not edit).

use crate::wa::call::Regs;
use crate::wa::{Gap, Wa};

impl Wa {
    /// WA 0x425630 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_425630(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x425630, 0);
        let mut pc = 0x425630u32;
        loop {
            match pc {
            0x425630 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60F2D8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x18));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x425653);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c2205(&mut r) { self.gen_bt.push(0x425653); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x425630, 0x425653);
                self.m.w32(esi, (0x61CEFC));
                edi = esi.wrapping_add(0x54);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x18), (0));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x42566A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_40bd30(&mut r) { self.gen_bt.push(0x42566A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x425630, 0x42566A);
                self.m.w32(esi, (0x64C098));
                self.m.w32(edi, (0x64C1E4));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x42567B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c73d1(&mut r) { self.gen_bt.push(0x42567B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x425630, 0x42567B);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x425689; continue; }
                pc = 0x42567F;
                continue;
            }
            0x42567F => {
                { let v = 0x80004005; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x425689);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_401090(&mut r) { self.gen_bt.push(0x425689); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x425630, 0x425689);
                pc = 0x425689;
                continue;
            }
            0x425689 => {
                edx = self.m.r32(eax);
                ecx = eax;
                eax = self.m.r32(edx.wrapping_add(0xC));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x425692);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x425692); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x425630, 0x425692);
                ecx = self.m.r32(esp.wrapping_add(0xC));
                let addo = 0x10;
                eax = eax.wrapping_add(0x10);
                fl_a = eax; fl_b = addo;
                self.m.w32(esi.wrapping_add(0x100), (eax));
                self.m.w32(esi.wrapping_add(0x108), (0));
                self.m.w32(esi.wrapping_add(0x104), (0));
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

    /// WA 0x4256f0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4256f0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4256F0, 0);
        let mut pc = 0x4256F0u32;
        loop {
            match pc {
            0x4256F0 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60B1B8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = esi.wrapping_add(0x54);
                self.m.w32(esp.wrapping_add(0xC), (esi));
                self.m.w32(esi, (0x64C098));
                self.m.w32(edi, (0x64C1E4));
                self.m.w32(esp.wrapping_add(0x18), (0));
                eax = self.m.r32(esi.wrapping_add(0x100));
                fl_a = eax; fl_b = 0x10;
                eax = eax.wrapping_sub(0x10);
                ecx = eax.wrapping_add(0xC);
                edx = edx | 0xFFFFFFFF;
                fl_a = edx; fl_b = 0;
                { let t = self.m.r32(ecx); let n = t.wrapping_add(edx);
                self.m.w32(ecx, (n));
                edx = t;
                fl_a = n; fl_b = 0; }
                edx = edx.wrapping_sub(1);
                fl_a = edx; fl_b = 0;
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) > 0 { pc = 0x425749; continue; }
                pc = 0x42573F;
                continue;
            }
            0x42573F => {
                ecx = self.m.r32(eax);
                edx = self.m.r32(ecx);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(4));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x425749);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x425749); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4256F0, 0x425749);
                pc = 0x425749;
                continue;
            }
            0x425749 => {
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x425750);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_40bde0(&mut r) { self.gen_bt.push(0x425750); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4256F0, 0x425750);
                ecx = esi;
                self.m.w32(esp.wrapping_add(0x18), (0xFFFFFFFF));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x42575F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c7943(&mut r) { self.gen_bt.push(0x42575F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4256F0, 0x42575F);
                ecx = self.m.r32(esp.wrapping_add(0x10));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x425880 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_425880(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x425880, 0);
        let mut pc = 0x425880u32;
        loop {
            match pc {
            0x425880 => {
                eax = 0;
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60CB08; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x10));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x14);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4258A3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4019f0(&mut r) { self.gen_bt.push(0x4258A3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x425880, 0x4258A3);
                edx = esp.wrapping_add(0x10);
                ecx = esi.wrapping_add(0x100);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0xC), (0));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4258BB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_401d20(&mut r) { self.gen_bt.push(0x4258BB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x425880, 0x4258BB);
                self.m.w32(esp.wrapping_add(8), (0xFFFFFFFF));
                eax = self.m.r32(esp.wrapping_add(0x10));
                let addo = 0xFFFFFFF0;
                eax = eax.wrapping_add(0xFFFFFFF0);
                fl_a = eax; fl_b = addo;
                ecx = eax.wrapping_add(0xC);
                edx = edx | 0xFFFFFFFF;
                fl_a = edx; fl_b = 0;
                { let t = self.m.r32(ecx); let n = t.wrapping_add(edx);
                self.m.w32(ecx, (n));
                edx = t;
                fl_a = n; fl_b = 0; }
                edx = edx.wrapping_sub(1);
                fl_a = edx; fl_b = 0;
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) > 0 { pc = 0x4258E3; continue; }
                pc = 0x4258D9;
                continue;
            }
            0x4258D9 => {
                ecx = self.m.r32(eax);
                edx = self.m.r32(ecx);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(4));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4258E3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4258E3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x425880, 0x4258E3);
                pc = 0x4258E3;
                continue;
            }
            0x4258E3 => {
                ecx = self.m.r32(0x6B2DA8);
                fl_a = self.m.r32(ecx.wrapping_add(0x150)); fl_b = 0;
                if fl_a == fl_b { pc = 0x425906; continue; }
                pc = 0x4258F2;
                continue;
            }
            0x4258F2 => {
                self.m.w32(esi.wrapping_add(0xDC), (0));
                self.m.w32(esi.wrapping_add(0xE0), (0));
                pc = 0x425906;
                continue;
            }
            0x425906 => {
                ecx = self.m.r32(esp);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x425ff0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_425ff0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x425FF0, 0);
        let mut pc = 0x425FF0u32;
        loop {
            match pc {
            0x425FF0 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x613548; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x18));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x426013);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c2205(&mut r) { self.gen_bt.push(0x426013); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x425FF0, 0x426013);
                edi = esi.wrapping_add(0x54);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x18), (0));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x426024);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_40bd30(&mut r) { self.gen_bt.push(0x426024); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x425FF0, 0x426024);
                ecx = self.m.r32(esp.wrapping_add(0xC));
                self.m.w32(edi, (0x64C47C));
                self.m.w32(esi, (0x64C348));
                self.m.w32(esi.wrapping_add(0x100), (0));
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

    /// WA 0x426070 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_426070(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x426070, 0);
        let mut pc = 0x426070u32;
        loop {
            match pc {
            0x426070 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60B198; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                ecx = esi.wrapping_add(0x54);
                self.m.w32(esp.wrapping_add(4), (esi));
                self.m.w32(esi, (0x64C348));
                self.m.w32(ecx, (0x64C47C));
                self.m.w32(esp.wrapping_add(0x10), (0));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4260A9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_40bde0(&mut r) { self.gen_bt.push(0x4260A9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x426070, 0x4260A9);
                ecx = esi;
                self.m.w32(esp.wrapping_add(0x10), (0xFFFFFFFF));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4260B8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c3cd9(&mut r) { self.gen_bt.push(0x4260B8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x426070, 0x4260B8);
                ecx = self.m.r32(esp.wrapping_add(8));
                esi = self.m.r32(esp);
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

    /// WA 0x4260e0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4260e0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4260E0, 0);
        let mut pc = 0x4260E0u32;
        loop {
            match pc {
            0x4260E0 => {
                eax = 1;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x426290 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_426290(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x426290, 0);
        let mut pc = 0x426290u32;
        loop {
            match pc {
            0x426290 => {
                fl_a = esp; fl_b = 0x54;
                esp = esp.wrapping_sub(0x54);
                fl_a = self.m.r32(esp.wrapping_add(0x60)); fl_b = 0;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x5C));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == fl_b { pc = 0x4262C8; continue; }
                pc = 0x4262A1;
                continue;
            }
            0x4262A1 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4262A6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c83f1(&mut r) { self.gen_bt.push(0x4262A6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x426290, 0x4262A6);
                ecx = self.m.r32(esp.wrapping_add(0x68));
                eax = self.m.r32(eax.wrapping_add(8));
                { let v = 0x2000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A594);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4262C0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4262C0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x426290, 0x4262C0);
                edi = eax;
                self.m.w32(esp.wrapping_add(0x64), (edi));
                pc = 0x4262E9;
                continue;
            }
            0x4262C8 => {
                edx = self.m.r32(esp.wrapping_add(0x68));
                { let v = 0x2010; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x400000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A594);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4262E3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4262E3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x426290, 0x4262E3);
                self.m.w32(esp.wrapping_add(0x64), (eax));
                edi = eax;
                pc = 0x4262E9;
                continue;
            }
            0x4262E9 => {
                esi = self.m.r32(esp.wrapping_add(0x70));
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x4262F3; continue; }
                pc = 0x4262F1;
                continue;
            }
            0x4262F1 => {
                self.m.w32(esi, (edi));
                pc = 0x4262F3;
                continue;
            }
            0x4262F3 => {
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x42634E; continue; }
                pc = 0x4262F7;
                continue;
            }
            0x4262F7 => {
                eax = esp.wrapping_add(0xC);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x54; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A070);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x426305);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x426305); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x426290, 0x426305);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x42634E; continue; }
                pc = 0x426309;
                continue;
            }
            0x426309 => {
                fl_a = (((self.m.r16(esp.wrapping_add(0x1E)) as u32)) & 0xFFFF); fl_b = ((8) & 0xFFFF);
                if fl_a != fl_b { pc = 0x42634E; continue; }
                pc = 0x426311;
                continue;
            }
            0x426311 => {
                fl_a = self.m.r32(esp.wrapping_add(0x20)); fl_b = 0;
                if fl_a == fl_b { pc = 0x42634E; continue; }
                pc = 0x426318;
                continue;
            }
            0x426318 => {
                ecx = self.m.r32(esp.wrapping_add(0x10));
                eax = self.m.r32(esp.wrapping_add(0x14));
                self.m.w32(ebp.wrapping_add(0xC), (eax));
                eax = eax.wrapping_mul(ecx);
                edx = ecx.wrapping_add(3);
                edx = edx & 0xFFFFFFFC;
                fl_a = edx; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x1C), (edx));
                self.m.w32(ebp.wrapping_add(8), (ecx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x426339);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x426339); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x426290, 0x426339);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(ebp.wrapping_add(4), (eax));
                if fl_a != 0 { pc = 0x426359; continue; }
                pc = 0x426343;
                continue;
            }
            0x426343 => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x42634E; continue; }
                pc = 0x426347;
                continue;
            }
            0x426347 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A068);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x42634E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x42634E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x426290, 0x42634E);
                pc = 0x42634E;
                continue;
            }
            0x42634E => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = (eax & !0xFF) | ((0) & 0xFF);
                fl_a = 0; fl_b = 0;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x54;
                esp = esp.wrapping_add(0x54);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x426359 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = eax;
                eax = self.m.r32(esp.wrapping_add(0x18));
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x426370; continue; }
                pc = 0x426364;
                continue;
            }
            0x426364 => {
                esi = self.m.r32(esp.wrapping_add(0x24));
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                self.m.w32(esp.wrapping_add(0x18), (eax));
                pc = 0x426384;
                continue;
            }
            0x426370 => {
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                esi = eax.wrapping_sub(1);
                esi = esi.wrapping_mul(ecx);
                let addo = self.m.r32(esp.wrapping_add(0x24));
                esi = esi.wrapping_add(self.m.r32(esp.wrapping_add(0x24)));
                fl_a = esi; fl_b = addo;
                fl_a = 0; fl_b = ecx;
                ecx = 0u32.wrapping_sub(ecx);
                self.m.w32(esp.wrapping_add(0x1C), (ecx));
                pc = 0x426384;
                continue;
            }
            0x426384 => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x4263B4; continue; }
                pc = 0x426388;
                continue;
            }
            0x426388 => {
                fl_a = self.m.r32(esp.wrapping_add(0x74)); fl_b = esi;
                if fl_a != fl_b { pc = 0x426395; continue; }
                pc = 0x42638E;
                continue;
            }
            0x42638E => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A068);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x426395);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x426395); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x426290, 0x426395);
                pc = 0x426395;
                continue;
            }
            0x426395 => {
                eax = self.m.r32(ebp.wrapping_add(4));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x42639E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x42639E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x426290, 0x42639E);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ebp.wrapping_add(4), (0));
                eax = (eax & !0xFF) | ((0) & 0xFF);
                fl_a = 0; fl_b = 0;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x54;
                esp = esp.wrapping_add(0x54);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4263B4 => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x4263DD; continue; }
                pc = 0x4263BA;
                continue;
            }
            0x4263BA => {
                eax = self.m.r32(ebp.wrapping_add(8));
                pc = 0x4263C0;
                continue;
            }
            0x4263C0 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4263C8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x4263C8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x426290, 0x4263C8);
                eax = self.m.r32(ebp.wrapping_add(8));
                let addo = self.m.r32(esp.wrapping_add(0x28));
                esi = esi.wrapping_add(self.m.r32(esp.wrapping_add(0x28)));
                fl_a = esi; fl_b = addo;
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                let addo = eax;
                ebx = ebx.wrapping_add(eax);
                fl_a = ebx; fl_b = addo;
                fl_a = edi; fl_b = self.m.r32(esp.wrapping_add(0x18));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4263C0; continue; }
                pc = 0x4263DD;
                continue;
            }
            0x4263DD => {
                fl_a = self.m.r32(esp.wrapping_add(0x74)); fl_b = 0;
                if fl_a != fl_b { pc = 0x4263EF; continue; }
                pc = 0x4263E4;
                continue;
            }
            0x4263E4 => {
                ecx = self.m.r32(esp.wrapping_add(0x68));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A068);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4263EF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4263EF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x426290, 0x4263EF);
                pc = 0x4263EF;
                continue;
            }
            0x4263EF => {
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = (eax & !0xFF) | ((1) & 0xFF);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x54;
                esp = esp.wrapping_add(0x54);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x426400 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_426400(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x426400, 0);
        let mut pc = 0x426400u32;
        loop {
            match pc {
            0x426400 => {
                fl_a = esp; fl_b = 0xC;
                esp = esp.wrapping_sub(0xC);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x18));
                fl_a = self.m.r32(esi.wrapping_add(4)); fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                if fl_a != fl_b { pc = 0x426421; continue; }
                pc = 0x426411;
                continue;
            }
            0x426411 => {
                ecx = self.m.r32(0x79D6D4);
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x58));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x42641E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x42641E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x426400, 0x42641E);
                self.m.w32(esi.wrapping_add(4), (eax));
                pc = 0x426421;
                continue;
            }
            0x426421 => {
                ecx = self.m.r32(esi.wrapping_add(4));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0xC));
                edx = esp.wrapping_add(0x10);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0xC);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x14);
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x426439);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x426439); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x426400, 0x426439);
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esp.wrapping_add(0xC)); fl_b = ecx;
                ecx = (ecx & !0xFF) | (((fl_a != fl_b) as u32) & 0xFF);
                fl_a = ecx; fl_b = 1;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x426451; continue; }
                pc = 0x426447;
                continue;
            }
            0x426447 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = (eax & !0xFF) | ((0) & 0xFF);
                fl_a = 0; fl_b = 0;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x426451 => {
                edx = self.m.r32(esp.wrapping_add(0x18));
                eax = self.m.r32(edi.wrapping_add(4));
                esi = self.m.r32(edx.wrapping_add(8));
                ecx = self.m.r32(edi);
                esi = esi.wrapping_mul(eax);
                let addo = self.m.r32(edx.wrapping_add(4));
                esi = esi.wrapping_add(self.m.r32(edx.wrapping_add(4)));
                fl_a = esi; fl_b = addo;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0xC));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(edi.wrapping_add(8));
                edi = self.m.r32(edi.wrapping_add(0xC));
                let addo = ecx;
                esi = esi.wrapping_add(ecx);
                fl_a = esi; fl_b = addo;
                fl_a = ebp; fl_b = ecx;
                ebp = ebp.wrapping_sub(ecx);
                fl_a = edi; fl_b = eax;
                edi = edi.wrapping_sub(eax);
                if fl_a == fl_b { pc = 0x426494; continue; }
                pc = 0x426477;
                continue;
            }
            0x426477 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = edi; fl_b = 1;
                edi = edi.wrapping_sub(1);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x426482);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x426482); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x426400, 0x426482);
                edx = self.m.r32(esp.wrapping_add(0x2C));
                let addo = self.m.r32(esp.wrapping_add(0x24));
                ebx = ebx.wrapping_add(self.m.r32(esp.wrapping_add(0x24)));
                fl_a = ebx; fl_b = addo;
                let addo = self.m.r32(edx.wrapping_add(8));
                esi = esi.wrapping_add(self.m.r32(edx.wrapping_add(8)));
                fl_a = esi; fl_b = addo;
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = edi & edi; fl_b = 0;
                if fl_a != 0 { pc = 0x426477; continue; }
                pc = 0x426494;
                continue;
            }
            0x426494 => {
                esi = self.m.r32(esp.wrapping_add(0x24));
                fl_a = self.m.r32(esi.wrapping_add(4)); fl_b = 0;
                edi = self.m.r32(esp.wrapping_add(0x10));
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a != fl_b { pc = 0x4264B4; continue; }
                pc = 0x4264A4;
                continue;
            }
            0x4264A4 => {
                ecx = self.m.r32(0x79D6D4);
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x58));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4264B1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4264B1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x426400, 0x4264B1);
                self.m.w32(esi.wrapping_add(4), (eax));
                pc = 0x4264B4;
                continue;
            }
            0x4264B4 => {
                ecx = self.m.r32(esi.wrapping_add(4));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x10));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x1C);
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4264C3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4264C3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x426400, 0x4264C3);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = (eax & !0xFF) | ((1) & 0xFF);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x426a10 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_426a10(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x426A10, 0);
        let mut pc = 0x426A10u32;
        loop {
            match pc {
            0x426A10 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60A393; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                self.m.w32(esp.wrapping_add(8), (esi));
                self.m.w32(esi, (0x643F68));
                self.m.w32(esp.wrapping_add(0x14), (1));
                fl_a = (((self.m.r8(esi.wrapping_add(0x14)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x426A64; continue; }
                pc = 0x426A43;
                continue;
            }
            0x426A43 => {
                ecx = self.m.r32(esi.wrapping_add(4));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x426A55; continue; }
                pc = 0x426A4A;
                continue;
            }
            0x426A4A => {
                eax = self.m.r32(0x7A0F1C);
                self.m.w32(esp.wrapping_add(4), (eax));
                pc = 0x426A60;
                continue;
            }
            0x426A55 => {
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x18));
                edx = esp.wrapping_add(4);
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x426A60);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x426A60); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x426A10, 0x426A60);
                pc = 0x426A60;
                continue;
            }
            0x426A60 => {
                self.m.w8(esi.wrapping_add(0x14), (0) as u8);
                pc = 0x426A64;
                continue;
            }
            0x426A64 => {
                self.m.w8(esp.wrapping_add(0x14), (0) as u8);
                eax = self.m.r32(esi.wrapping_add(0x10));
                fl_a = eax; fl_b = 0x10;
                eax = eax.wrapping_sub(0x10);
                ecx = eax.wrapping_add(0xC);
                edx = edx | 0xFFFFFFFF;
                fl_a = edx; fl_b = 0;
                { let t = self.m.r32(ecx); let n = t.wrapping_add(edx);
                self.m.w32(ecx, (n));
                edx = t;
                fl_a = n; fl_b = 0; }
                edx = edx.wrapping_sub(1);
                fl_a = edx; fl_b = 0;
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) > 0 { pc = 0x426A88; continue; }
                pc = 0x426A7E;
                continue;
            }
            0x426A7E => {
                ecx = self.m.r32(eax);
                edx = self.m.r32(ecx);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(4));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x426A88);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x426A88); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x426A10, 0x426A88);
                pc = 0x426A88;
                continue;
            }
            0x426A88 => {
                self.m.w32(esp.wrapping_add(0x14), (0xFFFFFFFF));
                ecx = self.m.r32(esi.wrapping_add(4));
                fl_a = ecx & ecx; fl_b = 0;
                self.m.w32(esi, (0x643F64));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a == 0 { pc = 0x426AA6; continue; }
                pc = 0x426A9E;
                continue;
            }
            0x426A9E => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x426AA6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x426AA6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x426A10, 0x426AA6);
                pc = 0x426AA6;
                continue;
            }
            0x426AA6 => {
                ecx = self.m.r32(esp.wrapping_add(8));
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x427180 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_427180(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x427180, 0);
        let mut pc = 0x427180u32;
        loop {
            match pc {
            0x427180 => {
                edx = self.m.r32(0x8ACE8C);
                ecx = edx;
                ecx = ecx & 0xF;
                fl_a = ecx; fl_b = 0;
                ecx = ecx.wrapping_add(ecx.wrapping_mul(2));
                ecx = ecx.wrapping_mul(4).wrapping_add(0x8ACE98);
                self.m.w32(eax, (ecx));
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                self.m.w32(0x8ACE8C, (edx));
                edx = ecx;
                ecx = self.m.r32(esp.wrapping_add(4));
                self.m.w32(edx, (ecx));
                edx = self.m.r32(eax);
                ecx = self.m.r32(esp.wrapping_add(8));
                self.m.w32(edx.wrapping_add(4), (ecx));
                edx = self.m.r32(eax);
                ecx = self.m.r32(esp.wrapping_add(0xC));
                self.m.w32(edx.wrapping_add(8), (ecx));
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4273e0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4273e0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4273E0, 0);
        let mut pc = 0x4273E0u32;
        loop {
            match pc {
            0x4273E0 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60A838; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esp; fl_b = 0x20;
                esp = esp.wrapping_sub(0x20);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x44));
                ebx = 0;
                fl_a = 0; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                self.m.w32(esp.wrapping_add(0x10), (0x64C4B4));
                self.m.w32(esp.wrapping_add(0x14), (ebx));
                self.m.w32(esp.wrapping_add(0x1C), (ebx));
                self.m.w32(esp.wrapping_add(0x18), (ebx));
                eax = self.m.r32(esp.wrapping_add(0x5C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x3C), (ebx));
                ecx = self.m.r32(esp.wrapping_add(0x68));
                edx = self.m.r32(esp.wrapping_add(0x64));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x1C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x427435);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_426290(&mut r) { self.gen_bt.push(0x427435); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4273E0, 0x427435);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x42745D; continue; }
                pc = 0x427439;
                continue;
            }
            0x427439 => {
                ecx = self.m.r32(esp.wrapping_add(0x14));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x427443);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x427443); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4273E0, 0x427443);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                eax = (eax & !0xFF) | ((0) & 0xFF);
                fl_a = 0; fl_b = 0;
                ecx = self.m.r32(esp.wrapping_add(0x30));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x2C;
                esp = esp.wrapping_add(0x2C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x2C);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x42745D => {
                fl_a = ebp; fl_b = ebx;
                if fl_a == fl_b { pc = 0x4274A3; continue; }
                pc = 0x427461;
                continue;
            }
            0x427461 => {
                fl_a = self.m.r32(esp.wrapping_add(0x50)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x4274A3; continue; }
                pc = 0x427467;
                continue;
            }
            0x427467 => {
                fl_a = edi; fl_b = ebx;
                if fl_a != fl_b { pc = 0x4274B2; continue; }
                pc = 0x42746B;
                continue;
            }
            0x42746B => {
                ecx = self.m.r32(esp.wrapping_add(0x18));
                esi = self.m.r32(esp.wrapping_add(0x1C));
                fl_a = ecx; fl_b = esi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x42748A; continue; }
                pc = 0x427477;
                continue;
            }
            0x427477 => {
                eax = ecx;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ebp as i32 as i64; if d == 0 { return Err(Gap::Insn(0x42747A)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                self.m.w32(esp.wrapping_add(0x50), (esi));
                self.m.w32(esp.wrapping_add(0x54), (ebp));
                self.m.w32(esp.wrapping_add(0x58), (ebx));
                pc = 0x4274B0;
                continue;
            }
            0x42748A => {
                eax = esi;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ebp as i32 as i64; if d == 0 { return Err(Gap::Insn(0x42748D)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                self.m.w32(esp.wrapping_add(0x54), (ebx));
                edi = eax;
                eax = ebp;
                self.m.w32(esp.wrapping_add(0x50), (eax));
                ebp = ecx;
                self.m.w32(esp.wrapping_add(0x58), (eax));
                pc = 0x4274B2;
                continue;
            }
            0x4274A3 => {
                fl_a = edi; fl_b = ebx;
                if fl_a != fl_b { pc = 0x4274B2; continue; }
                pc = 0x4274A7;
                continue;
            }
            0x4274A7 => {
                eax = self.m.r32(esp.wrapping_add(0x18));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = self.m.r32(esp.wrapping_add(0x54)) as i32 as i64; if d == 0 { return Err(Gap::Insn(0x4274AC)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                pc = 0x4274B0;
                continue;
            }
            0x4274B0 => {
                edi = eax;
                pc = 0x4274B2;
                continue;
            }
            0x4274B2 => {
                esi = self.m.r32(esp.wrapping_add(0x40));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4274BB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_41b530(&mut r) { self.gen_bt.push(0x4274BB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4273E0, 0x4274BB);
                ecx = self.m.r32(esp.wrapping_add(0x44));
                eax = self.m.r32(esp.wrapping_add(0x48));
                edx = self.m.r32(esp.wrapping_add(0x50));
                self.m.w32(esp.wrapping_add(0x20), (ecx));
                self.m.w32(esp.wrapping_add(0x24), (eax));
                let addo = ebp;
                ecx = ecx.wrapping_add(ebp);
                fl_a = ecx; fl_b = addo;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_a = edi & edi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x28), (ecx));
                self.m.w32(esp.wrapping_add(0x2C), (eax));
                if (fl_a as i32) <= 0 { pc = 0x427544; continue; }
                pc = 0x4274DF;
                continue;
            }
            0x4274DF => {
                pc = 0x4274E0;
                continue;
            }
            0x4274E0 => {
                ecx = self.m.r32(esp.wrapping_add(0x40));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0xC));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4274EB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4274EB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4273E0, 0x4274EB);
                ecx = self.m.r32(esp.wrapping_add(0x50));
                esi = eax;
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x18));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4274FE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4274FE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4273E0, 0x4274FE);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x42757A; continue; }
                pc = 0x427502;
                continue;
            }
            0x427502 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x14);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x28);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x427511);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_426400(&mut r) { self.gen_bt.push(0x427511); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4273E0, 0x427511);
                fl_a = ebx & ebx; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x42759E; continue; }
                pc = 0x427519;
                continue;
            }
            0x427519 => {
                eax = self.m.r32(esp.wrapping_add(0x40));
                fl_a = ebx; fl_b = self.m.r32(eax.wrapping_add(8));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x42759E; continue; }
                pc = 0x427522;
                continue;
            }
            0x427522 => {
                ecx = self.m.r32(eax.wrapping_add(4));
                edx = self.m.r32(esp.wrapping_add(0x58));
                eax = self.m.r32(esp.wrapping_add(0x54));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ecx.wrapping_add(ebx.wrapping_mul(4)), (esi));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x28);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A628);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x42753D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x42753D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4273E0, 0x42753D);
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                fl_a = ebx; fl_b = edi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4274E0; continue; }
                pc = 0x427544;
                continue;
            }
            0x427544 => {
                eax = self.m.r32(esp.wrapping_add(0x40));
                edx = self.m.r32(esp.wrapping_add(0x14));
                ecx = self.m.r32(esp.wrapping_add(0x50));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(eax.wrapping_add(0x20), (ebp));
                self.m.w32(eax.wrapping_add(0x24), (ecx));
                self.m.w8(eax.wrapping_add(0x1C), (1) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x427560);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x427560); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4273E0, 0x427560);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                eax = (eax & !0xFF) | ((1) & 0xFF);
                ecx = self.m.r32(esp.wrapping_add(0x30));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x2C;
                esp = esp.wrapping_add(0x2C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x2C);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x42757A => {
                edx = self.m.r32(esp.wrapping_add(0x14));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x427584);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x427584); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4273E0, 0x427584);
                ecx = self.m.r32(esp.wrapping_add(0x34));
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = (eax & !0xFF) | ((0) & 0xFF);
                fl_a = 0; fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x2C;
                esp = esp.wrapping_add(0x2C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x2C);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x42759E => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4275A3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0be1(&mut r) { self.gen_bt.push(0x4275A3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4273E0, 0x4275A3);
                return Err(Gap::Insn(0x4275A3));
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4275b0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4275b0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4275B0, 0);
        let mut pc = 0x4275B0u32;
        loop {
            match pc {
            0x4275B0 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((self.m.r8(eax.wrapping_add(0x1C)) as u32)) & 0xFF); fl_b = (((edx & 0xFF)) & 0xFF);
                if fl_a != fl_b { pc = 0x4275EE; continue; }
                pc = 0x4275B7;
                continue;
            }
            0x4275B7 => {
                ecx = self.m.r32(0x8ACE8C);
                eax = ecx;
                eax = eax & 0xF;
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_add(eax.wrapping_mul(2));
                eax = eax.wrapping_mul(4).wrapping_add(0x8ACE98);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                self.m.w32(esi, (eax));
                self.m.w32(0x8ACE8C, (ecx));
                ecx = eax;
                self.m.w32(ecx, (0x82A));
                eax = self.m.r32(esi);
                self.m.w32(eax.wrapping_add(4), (edx));
                ecx = self.m.r32(esi);
                self.m.w32(ecx.wrapping_add(8), (edx));
                eax = esi;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4275EE => {
                fl_a = ecx; fl_b = self.m.r32(eax.wrapping_add(8));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x42762A; continue; }
                pc = 0x4275F3;
                continue;
            }
            0x4275F3 => {
                ecx = self.m.r32(0x8ACE8C);
                eax = ecx;
                eax = eax & 0xF;
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_add(eax.wrapping_mul(2));
                eax = eax.wrapping_mul(4).wrapping_add(0x8ACE98);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                self.m.w32(esi, (eax));
                self.m.w32(0x8ACE8C, (ecx));
                ecx = eax;
                self.m.w32(ecx, (0x835));
                eax = self.m.r32(esi);
                self.m.w32(eax.wrapping_add(4), (edx));
                ecx = self.m.r32(esi);
                self.m.w32(ecx.wrapping_add(8), (edx));
                eax = esi;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x42762A => {
                fl_a = ecx; fl_b = edx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x42764C; continue; }
                pc = 0x42762E;
                continue;
            }
            0x42762E => {
                eax = self.m.r32(eax.wrapping_add(4));
                ecx = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(4)));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(4));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0xC));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0xC));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x427647);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x427647); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4275B0, 0x427647);
                eax = esi;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x42764C => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x427651);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0be1(&mut r) { self.gen_bt.push(0x427651); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4275B0, 0x427651);
                return Err(Gap::Insn(0x427651));
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x427660 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_427660(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x427660, 0);
        let mut pc = 0x427660u32;
        loop {
            match pc {
            0x427660 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = (ebx & !0xFF) | (((self.m.r8(esp.wrapping_add(0xC)) as u32)) & 0xFF);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0xC));
                eax = self.m.r32(ebp.wrapping_add(8));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x4276BC; continue; }
                pc = 0x427674;
                continue;
            }
            0x427674 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x427675;
                continue;
            }
            0x427675 => {
                fl_a = esi & esi; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x4276C2; continue; }
                pc = 0x427679;
                continue;
            }
            0x427679 => {
                fl_a = esi; fl_b = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4276C2; continue; }
                pc = 0x42767D;
                continue;
            }
            0x42767D => {
                eax = self.m.r32(ebp.wrapping_add(4));
                edi = self.m.r32(eax.wrapping_add(esi.wrapping_mul(4)));
                fl_a = self.m.r32(edi.wrapping_add(4)); fl_b = 0;
                self.m.w8(edi.wrapping_add(0xC), (1) as u8);
                if fl_a != fl_b { pc = 0x42769D; continue; }
                pc = 0x42768D;
                continue;
            }
            0x42768D => {
                ecx = self.m.r32(0x79D6D4);
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x58));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x42769A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x42769A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x427660, 0x42769A);
                self.m.w32(edi.wrapping_add(4), (eax));
                pc = 0x42769D;
                continue;
            }
            0x42769D => {
                ecx = self.m.r32(edi.wrapping_add(4));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x1C));
                edx = (ebx & 0xFF);
                { let v = 0x10; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x20);
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4276B1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4276B1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x427660, 0x4276B1);
                eax = self.m.r32(ebp.wrapping_add(8));
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = esi; fl_b = eax;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x427675; continue; }
                pc = 0x4276BB;
                continue;
            }
            0x4276BB => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x4276BC;
                continue;
            }
            0x4276BC => {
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
            0x4276C2 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4276C7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0be1(&mut r) { self.gen_bt.push(0x4276C7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x427660, 0x4276C7);
                return Err(Gap::Insn(0x4276C7));
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4276d0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4276d0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4276D0, 0);
        let mut pc = 0x4276D0u32;
        loop {
            match pc {
            0x4276D0 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = (((self.m.r8(edi.wrapping_add(0x1C)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x42774B; continue; }
                pc = 0x4276D7;
                continue;
            }
            0x4276D7 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(edi.wrapping_add(8)); fl_b = esi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x427745; continue; }
                pc = 0x4276E0;
                continue;
            }
            0x4276E0 => {
                fl_a = esi & esi; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x42774D; continue; }
                pc = 0x4276E4;
                continue;
            }
            0x4276E4 => {
                fl_a = esi; fl_b = self.m.r32(edi.wrapping_add(8));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x42774D; continue; }
                pc = 0x4276E9;
                continue;
            }
            0x4276E9 => {
                eax = self.m.r32(edi.wrapping_add(4));
                ebp = self.m.r32(eax.wrapping_add(esi.wrapping_mul(4)));
                fl_a = (((self.m.r8(ebp.wrapping_add(0x14)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x427717; continue; }
                pc = 0x4276F5;
                continue;
            }
            0x4276F5 => {
                ecx = self.m.r32(ebp.wrapping_add(4));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x427708; continue; }
                pc = 0x4276FC;
                continue;
            }
            0x4276FC => {
                ecx = self.m.r32(0x7A0F1C);
                self.m.w32(esp.wrapping_add(8), (ecx));
                pc = 0x427713;
                continue;
            }
            0x427708 => {
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x18));
                edx = esp.wrapping_add(8);
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x427713);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x427713); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4276D0, 0x427713);
                pc = 0x427713;
                continue;
            }
            0x427713 => {
                self.m.w8(ebp.wrapping_add(0x14), (0) as u8);
                pc = 0x427717;
                continue;
            }
            0x427717 => {
                fl_a = esi; fl_b = self.m.r32(edi.wrapping_add(8));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x42774D; continue; }
                pc = 0x42771C;
                continue;
            }
            0x42771C => {
                ecx = self.m.r32(edi.wrapping_add(4));
                ecx = self.m.r32(ecx.wrapping_add(esi.wrapping_mul(4)));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x42772E; continue; }
                pc = 0x427726;
                continue;
            }
            0x427726 => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x42772E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x42772E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4276D0, 0x42772E);
                pc = 0x42772E;
                continue;
            }
            0x42772E => {
                fl_a = esi; fl_b = self.m.r32(edi.wrapping_add(8));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x42774D; continue; }
                pc = 0x427733;
                continue;
            }
            0x427733 => {
                ecx = self.m.r32(edi.wrapping_add(4));
                self.m.w32(ecx.wrapping_add(esi.wrapping_mul(4)), (0));
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = esi; fl_b = self.m.r32(edi.wrapping_add(8));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4276E0; continue; }
                pc = 0x427745;
                continue;
            }
            0x427745 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w8(edi.wrapping_add(0x1C), (0) as u8);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x42774B;
                continue;
            }
            0x42774B => {
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x42774D => {
                pc = 0x5C0BE1;
                continue;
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
                self.m.ctx = (0x4276D0, 0x5C0BFA);
                return Err(Gap::Insn(0x5C0BFA));
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

}
