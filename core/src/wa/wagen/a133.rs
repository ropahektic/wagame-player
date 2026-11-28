//! Part of wagen.rs (generated: do not edit).

use crate::wa::call::Regs;
use crate::wa::{Gap, Wa};

impl Wa {
    /// WA 0x4ce1e0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4ce1e0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4CE1E0, 0);
        let mut pc = 0x4CE1E0u32;
        loop {
            match pc {
            0x4CE1E0 => {
                self.m.w32(esi.wrapping_add(0x148), (eax));
                self.m.w32(0x88E474, (0xFFFFFFFF));
                eax = self.m.r32(esi.wrapping_add(0x100));
                fl_a = eax & eax; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == 0 { pc = 0x4CE22D; continue; }
                pc = 0x4CE1FB;
                continue;
            }
            0x4CE1FB => {
                fl_a = eax; fl_b = 3;
                if fl_a == fl_b { pc = 0x4CE22D; continue; }
                pc = 0x4CE200;
                continue;
            }
            0x4CE200 => {
                ecx = self.m.r32(esi.wrapping_add(0x20));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A634);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CE20A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4CE20A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CE1E0, 0x4CE20A);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CE210);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c353f(&mut r) { self.gen_bt.push(0x4CE210); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CE1E0, 0x4CE210);
                { let v = 0x44B; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CE21C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c62a2(&mut r) { self.gen_bt.push(0x4CE21C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CE1E0, 0x4CE21C);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x4CE22D; continue; }
                pc = 0x4CE220;
                continue;
            }
            0x4CE220 => {
                edi = self.m.r32(esi.wrapping_add(0x148));
                ecx = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CE22D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_46b330(&mut r) { self.gen_bt.push(0x4CE22D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CE1E0, 0x4CE22D);
                pc = 0x4CE22D;
                continue;
            }
            0x4CE22D => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4ce420 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4ce420(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4CE420, 0);
        let mut pc = 0x4CE420u32;
        loop {
            match pc {
            0x4CE420 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60AE78; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CE43B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c73d1(&mut r) { self.gen_bt.push(0x4CE43B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CE420, 0x4CE43B);
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                ecx = (ecx & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x4CE450; continue; }
                pc = 0x4CE446;
                continue;
            }
            0x4CE446 => {
                { let v = 0x80004005; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CE450);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_401090(&mut r) { self.gen_bt.push(0x4CE450); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CE420, 0x4CE450);
                pc = 0x4CE450;
                continue;
            }
            0x4CE450 => {
                edx = self.m.r32(eax);
                ecx = eax;
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CE45A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4CE45A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CE420, 0x4CE45A);
                let addo = 0x10;
                eax = eax.wrapping_add(0x10);
                fl_a = eax; fl_b = addo;
                self.m.w32(esp.wrapping_add(4), (eax));
                edx = self.m.r32(esp.wrapping_add(0x1C));
                ecx = esp.wrapping_add(4);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x14), (0));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CE477);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4a39f0(&mut r) { self.gen_bt.push(0x4CE477); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CE420, 0x4CE477);
                esi = self.m.r32(esp.wrapping_add(4));
                ecx = self.m.r32(esp.wrapping_add(0x18));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CE485);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c63a4(&mut r) { self.gen_bt.push(0x4CE485); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CE420, 0x4CE485);
                eax = esi.wrapping_sub(0x10);
                self.m.w32(esp.wrapping_add(0x10), (0xFFFFFFFF));
                edx = eax.wrapping_add(0xC);
                ecx = ecx | 0xFFFFFFFF;
                fl_a = ecx; fl_b = 0;
                { let t = self.m.r32(edx); let n = t.wrapping_add(ecx);
                self.m.w32(edx, (n));
                ecx = t;
                fl_a = n; fl_b = 0; }
                ecx = ecx.wrapping_sub(1);
                fl_a = ecx; fl_b = 0;
                fl_a = ecx & ecx; fl_b = 0;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if (fl_a as i32) > 0 { pc = 0x4CE4AA; continue; }
                pc = 0x4CE4A0;
                continue;
            }
            0x4CE4A0 => {
                ecx = self.m.r32(eax);
                edx = self.m.r32(ecx);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(4));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CE4AA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4CE4AA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CE420, 0x4CE4AA);
                pc = 0x4CE4AA;
                continue;
            }
            0x4CE4AA => {
                ecx = self.m.r32(esp.wrapping_add(4));
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4ce690 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4ce690(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4CE690, 0);
        let mut pc = 0x4CE690u32;
        loop {
            match pc {
            0x4CE690 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60ADA8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                ecx = esi.wrapping_add(0x54);
                self.m.w32(esp.wrapping_add(4), (esi));
                self.m.w32(esi, (0x65F7F0));
                self.m.w32(ecx, (0x65F93C));
                self.m.w32(esp.wrapping_add(0x10), (0));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CE6C9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ced00(&mut r) { self.gen_bt.push(0x4CE6C9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CE690, 0x4CE6C9);
                ecx = esi;
                self.m.w32(esp.wrapping_add(0x10), (0xFFFFFFFF));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CE6D8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4cebc0(&mut r) { self.gen_bt.push(0x4CE6D8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CE690, 0x4CE6D8);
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

    /// WA 0x4cea80 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4cea80(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4CEA80, 0);
        let mut pc = 0x4CEA80u32;
        loop {
            match pc {
            0x4CEA80 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                fl_a = esp; fl_b = 0xC;
                esp = esp.wrapping_sub(0xC);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x58C), (eax));
                eax = self.m.r32(0x6B2DA8);
                ecx = self.m.r32(eax.wrapping_add(0x168));
                edx = self.m.r32(eax.wrapping_add(0x16C));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x14);
                self.m.w32(esp.wrapping_add(0x14), (ecx));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi.wrapping_add(0x54);
                self.m.w32(esp.wrapping_add(0x1C), (edx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CEABC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_40bbb0(&mut r) { self.gen_bt.push(0x4CEABC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CEA80, 0x4CEABC);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x4CEAFB; continue; }
                pc = 0x4CEAC0;
                continue;
            }
            0x4CEAC0 => {
                ecx = self.m.r32(0x88E474);
                fl_a = ecx; fl_b = self.m.r32(esi.wrapping_add(0x58C));
                if fl_a == fl_b { pc = 0x4CEAFB; continue; }
                pc = 0x4CEACE;
                continue;
            }
            0x4CEACE => {
                edx = self.m.r32(esi.wrapping_add(0x20));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A634);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CEAD8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4CEAD8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CEA80, 0x4CEAD8);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CEADE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c353f(&mut r) { self.gen_bt.push(0x4CEADE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CEA80, 0x4CEADE);
                { let v = 0x44B; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CEAEA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c62a2(&mut r) { self.gen_bt.push(0x4CEAEA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CEA80, 0x4CEAEA);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x4CEAFB; continue; }
                pc = 0x4CEAEE;
                continue;
            }
            0x4CEAEE => {
                edi = self.m.r32(esi.wrapping_add(0x58C));
                ecx = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CEAFB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_46b330(&mut r) { self.gen_bt.push(0x4CEAFB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CEA80, 0x4CEAFB);
                pc = 0x4CEAFB;
                continue;
            }
            0x4CEAFB => {
                edi = self.m.r32(esp);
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

    /// WA 0x4cebc0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4cebc0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4CEBC0, 0);
        let mut pc = 0x4CEBC0u32;
        loop {
            match pc {
            0x4CEBC0 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60AD88; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                self.m.w32(esp.wrapping_add(4), (esi));
                self.m.w32(esi, (0x644878));
                self.m.w32(esi.wrapping_add(0x54), (0x6449C4));
                self.m.w32(esp.wrapping_add(0x10), (0));
                eax = self.m.r32(esi.wrapping_add(0x140));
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
                if (fl_a as i32) > 0 { pc = 0x4CEC14; continue; }
                pc = 0x4CEC0A;
                continue;
            }
            0x4CEC0A => {
                ecx = self.m.r32(eax);
                edx = self.m.r32(ecx);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(4));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CEC14);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4CEC14); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CEBC0, 0x4CEC14);
                pc = 0x4CEC14;
                continue;
            }
            0x4CEC14 => {
                ecx = esi;
                self.m.w32(esp.wrapping_add(0x10), (0xFFFFFFFF));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CEC23);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_404c00(&mut r) { self.gen_bt.push(0x4CEC23); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CEBC0, 0x4CEC23);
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

    /// WA 0x4ced00 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4ced00(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4CED00, 0);
        let mut pc = 0x4CED00u32;
        loop {
            match pc {
            0x4CED00 => {
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                ebp = 0;
                fl_a = 0; fl_b = 0;
                esi = 0;
                fl_a = 0; fl_b = 0;
                ebx = edi.wrapping_add(0x514);
                pc = 0x4CED13;
                continue;
            }
            0x4CED13 => {
                fl_a = self.m.r32(ebx); fl_b = ebp;
                if fl_a == fl_b { pc = 0x4CED80; continue; }
                pc = 0x4CED17;
                continue;
            }
            0x4CED17 => {
                ecx = self.m.r32(edi.wrapping_add(0x70));
                fl_a = ecx; fl_b = ebp;
                if fl_a == fl_b { pc = 0x4CED2A; continue; }
                pc = 0x4CED1E;
                continue;
            }
            0x4CED1E => {
                eax = self.m.r32(edi.wrapping_add(0x74));
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                fl_c = (((eax as i32) >> (2 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (2 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = esi; fl_b = eax;
                if fl_a < fl_b { pc = 0x4CED2F; continue; }
                pc = 0x4CED2A;
                continue;
            }
            0x4CED2A => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CED2F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x4CED2F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CED00, 0x4CED2F);
                pc = 0x4CED2F;
                continue;
            }
            0x4CED2F => {
                eax = self.m.r32(edi.wrapping_add(0x70));
                eax = self.m.r32(eax.wrapping_add(esi.wrapping_mul(4)));
                fl_a = self.m.r32(eax.wrapping_add(4)); fl_b = ebp;
                if fl_a != fl_b { pc = 0x4CED46; continue; }
                pc = 0x4CED3A;
                continue;
            }
            0x4CED3A => {
                ecx = self.m.r32(0x7A0F1C);
                self.m.w32(esp.wrapping_add(0x10), (ecx));
                pc = 0x4CED56;
                continue;
            }
            0x4CED46 => {
                eax = self.m.r32(eax.wrapping_add(4));
                ecx = eax;
                eax = self.m.r32(eax);
                eax = self.m.r32(eax.wrapping_add(0x18));
                edx = esp.wrapping_add(0x10);
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CED56);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4CED56); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CED00, 0x4CED56);
                pc = 0x4CED56;
                continue;
            }
            0x4CED56 => {
                ecx = self.m.r32(edi.wrapping_add(0x70));
                fl_a = ecx; fl_b = ebp;
                if fl_a == fl_b { pc = 0x4CED69; continue; }
                pc = 0x4CED5D;
                continue;
            }
            0x4CED5D => {
                eax = self.m.r32(edi.wrapping_add(0x74));
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                fl_c = (((eax as i32) >> (2 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (2 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = esi; fl_b = eax;
                if fl_a < fl_b { pc = 0x4CED6E; continue; }
                pc = 0x4CED69;
                continue;
            }
            0x4CED69 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CED6E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x4CED6E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CED00, 0x4CED6E);
                pc = 0x4CED6E;
                continue;
            }
            0x4CED6E => {
                ecx = self.m.r32(edi.wrapping_add(0x70));
                ecx = self.m.r32(ecx.wrapping_add(esi.wrapping_mul(4)));
                fl_a = ecx; fl_b = ebp;
                if fl_a == fl_b { pc = 0x4CED80; continue; }
                pc = 0x4CED78;
                continue;
            }
            0x4CED78 => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CED80);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4CED80); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CED00, 0x4CED80);
                pc = 0x4CED80;
                continue;
            }
            0x4CED80 => {
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                let addo = 4;
                ebx = ebx.wrapping_add(4);
                fl_a = ebx; fl_b = addo;
                fl_a = esi; fl_b = 4;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4CED13; continue; }
                pc = 0x4CED8B;
                continue;
            }
            0x4CED8B => {
                esi = edi.wrapping_add(0x6C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CED93);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_409b80(&mut r) { self.gen_bt.push(0x4CED93); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CED00, 0x4CED93);
                eax = self.m.r32(edi.wrapping_add(0xF0));
                fl_a = eax; fl_b = ebp;
                self.m.w32(edi.wrapping_add(0x520), (ebp));
                self.m.w32(edi.wrapping_add(0x51C), (ebp));
                self.m.w32(edi.wrapping_add(0x518), (ebp));
                self.m.w32(edi.wrapping_add(0x514), (ebp));
                if fl_a == fl_b { pc = 0x4CEDE2; continue; }
                pc = 0x4CEDB5;
                continue;
            }
            0x4CEDB5 => {
                fl_a = self.m.r32(eax.wrapping_add(4)); fl_b = ebp;
                if fl_a == fl_b { pc = 0x4CEDCA; continue; }
                pc = 0x4CEDBA;
                continue;
            }
            0x4CEDBA => {
                eax = self.m.r32(eax.wrapping_add(4));
                esi = self.m.r32(eax);
                ecx = eax;
                eax = self.m.r32(esi.wrapping_add(0x18));
                edx = esp.wrapping_add(0x14);
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CEDCA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4CEDCA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CED00, 0x4CEDCA);
                pc = 0x4CEDCA;
                continue;
            }
            0x4CEDCA => {
                ecx = self.m.r32(edi.wrapping_add(0xF0));
                fl_a = ecx; fl_b = ebp;
                if fl_a == fl_b { pc = 0x4CEDDC; continue; }
                pc = 0x4CEDD4;
                continue;
            }
            0x4CEDD4 => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CEDDC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4CEDDC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CED00, 0x4CEDDC);
                pc = 0x4CEDDC;
                continue;
            }
            0x4CEDDC => {
                self.m.w32(edi.wrapping_add(0xF0), (ebp));
                pc = 0x4CEDE2;
                continue;
            }
            0x4CEDE2 => {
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
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4cee70 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4cee70(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4CEE70, 0);
        let mut pc = 0x4CEE70u32;
        loop {
            match pc {
            0x4CEE70 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                fl_a = esp; fl_b = 0x14;
                esp = esp.wrapping_sub(0x14);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(ebp.wrapping_add(8));
                edx = self.m.r32(ebx.wrapping_add(0x54));
                ecx = ebx.wrapping_add(0x54);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebx.wrapping_add(0xE4), (eax));
                eax = self.m.r32(edx.wrapping_add(4));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CEE90);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4CEE90); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CEE70, 0x4CEE90);
                ecx = esp.wrapping_add(0x10);
                edi = 0;
                fl_a = 0; fl_b = 0;
                esi = ebx.wrapping_add(0xC0);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x14), (edi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CEEA6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_402e90(&mut r) { self.gen_bt.push(0x4CEEA6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CEE70, 0x4CEEA6);
                edx = esp.wrapping_add(0x10);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x14), (edi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CEEB4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_402e90(&mut r) { self.gen_bt.push(0x4CEEB4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CEE70, 0x4CEEB4);
                eax = esp.wrapping_add(0x10);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x14), (edi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CEEC2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_402e90(&mut r) { self.gen_bt.push(0x4CEEC2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CEE70, 0x4CEEC2);
                ecx = esp.wrapping_add(0x10);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x14), (edi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CEED0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_402e90(&mut r) { self.gen_bt.push(0x4CEED0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CEE70, 0x4CEED0);
                edx = self.m.r32(ebp.wrapping_add(0x10));
                eax = self.m.r32(ebp.wrapping_add(0x14));
                ecx = self.m.r32(ebp.wrapping_add(0x18));
                edi = self.m.r32(ebp.wrapping_add(0xC));
                self.m.w32(ebx.wrapping_add(0x548), (edi));
                self.m.w32(ebx.wrapping_add(0x54C), (edx));
                self.m.w32(ebx.wrapping_add(0x550), (eax));
                self.m.w32(ebx.wrapping_add(0x554), (ecx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CEEF9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c83f1(&mut r) { self.gen_bt.push(0x4CEEF9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CEE70, 0x4CEEF9);
                eax = self.m.r32(eax.wrapping_add(8));
                { let v = 0x2000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = (edi & 0xFFFF);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A594);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CEF12);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4CEF12); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CEE70, 0x4CEF12);
                edi = eax;
                fl_a = edi & edi; fl_b = 0;
                self.m.w32(ebx.wrapping_add(0x558), (0));
                if fl_a == 0 { pc = 0x4CF3CE; continue; }
                pc = 0x4CEF26;
                continue;
            }
            0x4CEF26 => {
                eax = self.m.r32(esi.wrapping_add(4));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x4CEF37; continue; }
                pc = 0x4CEF2D;
                continue;
            }
            0x4CEF2D => {
                ecx = self.m.r32(esi.wrapping_add(8));
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                fl_c = (((ecx as i32) >> (2 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (2 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x4CEF3C; continue; }
                pc = 0x4CEF37;
                continue;
            }
            0x4CEF37 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CEF3C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x4CEF3C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CEE70, 0x4CEF3C);
                pc = 0x4CEF3C;
                continue;
            }
            0x4CEF3C => {
                edx = self.m.r32(esi.wrapping_add(4));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x14), (edx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CEF49);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4cf820(&mut r) { self.gen_bt.push(0x4CEF49); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CEE70, 0x4CEF49);
                ecx = self.m.r32(esp.wrapping_add(0x10));
                self.m.w32(ecx, (eax));
                fl_a = self.m.r32(ebx.wrapping_add(0xE4)); fl_b = 0;
                if fl_a == fl_b { pc = 0x4CEF9B; continue; }
                pc = 0x4CEF58;
                continue;
            }
            0x4CEF58 => {
                eax = self.m.r32(esi.wrapping_add(4));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x4CEF69; continue; }
                pc = 0x4CEF5F;
                continue;
            }
            0x4CEF5F => {
                edx = self.m.r32(esi.wrapping_add(8));
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                fl_c = (((edx as i32) >> (2 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (2 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                if fl_a != 0 { pc = 0x4CEF6E; continue; }
                pc = 0x4CEF69;
                continue;
            }
            0x4CEF69 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CEF6E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x4CEF6E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CEE70, 0x4CEF6E);
                pc = 0x4CEF6E;
                continue;
            }
            0x4CEF6E => {
                eax = self.m.r32(esi.wrapping_add(4));
                edi = self.m.r32(eax);
                fl_a = self.m.r32(edi.wrapping_add(4)); fl_b = 0;
                if fl_a != fl_b { pc = 0x4CEF89; continue; }
                pc = 0x4CEF79;
                continue;
            }
            0x4CEF79 => {
                ecx = self.m.r32(0x79D6D4);
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x58));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CEF86);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4CEF86); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CEE70, 0x4CEF86);
                self.m.w32(edi.wrapping_add(4), (eax));
                pc = 0x4CEF89;
                continue;
            }
            0x4CEF89 => {
                ecx = self.m.r32(edi.wrapping_add(4));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x1C));
                { let v = 0x10; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x1C);
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CEF9B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4CEF9B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CEE70, 0x4CEF9B);
                pc = 0x4CEF9B;
                continue;
            }
            0x4CEF9B => {
                edi = self.m.r32(ebp.wrapping_add(0x10));
                fl_a = edi; fl_b = self.m.r32(ebp.wrapping_add(0xC));
                self.m.w32(ebx.wrapping_add(0x568), (1));
                if fl_a == fl_b { pc = 0x4CF00E; continue; }
                pc = 0x4CEFAD;
                continue;
            }
            0x4CEFAD => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CEFB2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c83f1(&mut r) { self.gen_bt.push(0x4CEFB2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CEE70, 0x4CEFB2);
                eax = self.m.r32(eax.wrapping_add(8));
                { let v = 0x2000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = (edi & 0xFFFF);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A594);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CEFCB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4CEFCB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CEE70, 0x4CEFCB);
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x10), (eax));
                if fl_a == 0 { pc = 0x4CF3CE; continue; }
                pc = 0x4CEFD7;
                continue;
            }
            0x4CEFD7 => {
                ecx = self.m.r32(esi.wrapping_add(4));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x4CEFEB; continue; }
                pc = 0x4CEFDE;
                continue;
            }
            0x4CEFDE => {
                eax = self.m.r32(esi.wrapping_add(8));
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                fl_c = (((eax as i32) >> (2 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (2 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = 1;
                if fl_a > fl_b { pc = 0x4CEFF0; continue; }
                pc = 0x4CEFEB;
                continue;
            }
            0x4CEFEB => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CEFF0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x4CEFF0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CEE70, 0x4CEFF0);
                pc = 0x4CEFF0;
                continue;
            }
            0x4CEFF0 => {
                edx = self.m.r32(esp.wrapping_add(0x10));
                edi = self.m.r32(esi.wrapping_add(4));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 4;
                edi = edi.wrapping_add(4);
                fl_a = edi; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CF000);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4cf820(&mut r) { self.gen_bt.push(0x4CF000); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CEE70, 0x4CF000);
                self.m.w32(edi, (eax));
                self.m.w32(ebx.wrapping_add(0x56C), (1));
                pc = 0x4CF051;
                continue;
            }
            0x4CF00E => {
                eax = self.m.r32(esi.wrapping_add(4));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x4CF01F; continue; }
                pc = 0x4CF015;
                continue;
            }
            0x4CF015 => {
                ecx = self.m.r32(esi.wrapping_add(8));
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                fl_c = (((ecx as i32) >> (2 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (2 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x4CF024; continue; }
                pc = 0x4CF01F;
                continue;
            }
            0x4CF01F => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CF024);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x4CF024); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CEE70, 0x4CF024);
                pc = 0x4CF024;
                continue;
            }
            0x4CF024 => {
                edi = self.m.r32(esi.wrapping_add(4));
                ecx = edi;
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x4CF03A; continue; }
                pc = 0x4CF02D;
                continue;
            }
            0x4CF02D => {
                eax = self.m.r32(esi.wrapping_add(8));
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                fl_c = (((eax as i32) >> (2 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (2 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = 1;
                if fl_a > fl_b { pc = 0x4CF03F; continue; }
                pc = 0x4CF03A;
                continue;
            }
            0x4CF03A => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CF03F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x4CF03F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CEE70, 0x4CF03F);
                pc = 0x4CF03F;
                continue;
            }
            0x4CF03F => {
                edx = self.m.r32(esi.wrapping_add(4));
                eax = self.m.r32(edi);
                self.m.w32(edx.wrapping_add(4), (eax));
                self.m.w32(ebx.wrapping_add(0x56C), (0));
                pc = 0x4CF051;
                continue;
            }
            0x4CF051 => {
                fl_a = self.m.r32(ebx.wrapping_add(0xE4)); fl_b = 0;
                if fl_a == fl_b { pc = 0x4CF0A1; continue; }
                pc = 0x4CF05A;
                continue;
            }
            0x4CF05A => {
                ecx = self.m.r32(esi.wrapping_add(4));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x4CF06E; continue; }
                pc = 0x4CF061;
                continue;
            }
            0x4CF061 => {
                eax = self.m.r32(esi.wrapping_add(8));
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                fl_c = (((eax as i32) >> (2 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (2 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = 1;
                if fl_a > fl_b { pc = 0x4CF073; continue; }
                pc = 0x4CF06E;
                continue;
            }
            0x4CF06E => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CF073);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x4CF073); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CEE70, 0x4CF073);
                pc = 0x4CF073;
                continue;
            }
            0x4CF073 => {
                ecx = self.m.r32(esi.wrapping_add(4));
                edi = self.m.r32(ecx.wrapping_add(4));
                fl_a = self.m.r32(edi.wrapping_add(4)); fl_b = 0;
                if fl_a != fl_b { pc = 0x4CF08F; continue; }
                pc = 0x4CF07F;
                continue;
            }
            0x4CF07F => {
                ecx = self.m.r32(0x79D6D4);
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x58));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CF08C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4CF08C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CEE70, 0x4CF08C);
                self.m.w32(edi.wrapping_add(4), (eax));
                pc = 0x4CF08F;
                continue;
            }
            0x4CF08F => {
                ecx = self.m.r32(edi.wrapping_add(4));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x1C));
                { let v = 0x10; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x20);
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CF0A1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4CF0A1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CEE70, 0x4CF0A1);
                pc = 0x4CF0A1;
                continue;
            }
            0x4CF0A1 => {
                edi = self.m.r32(ebp.wrapping_add(0x14));
                fl_a = edi; fl_b = self.m.r32(ebp.wrapping_add(0xC));
                if fl_a != fl_b { pc = 0x4CF0F1; continue; }
                pc = 0x4CF0A9;
                continue;
            }
            0x4CF0A9 => {
                eax = self.m.r32(esi.wrapping_add(4));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x4CF0BA; continue; }
                pc = 0x4CF0B0;
                continue;
            }
            0x4CF0B0 => {
                ecx = self.m.r32(esi.wrapping_add(8));
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                fl_c = (((ecx as i32) >> (2 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (2 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x4CF0BF; continue; }
                pc = 0x4CF0BA;
                continue;
            }
            0x4CF0BA => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CF0BF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x4CF0BF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CEE70, 0x4CF0BF);
                pc = 0x4CF0BF;
                continue;
            }
            0x4CF0BF => {
                edi = self.m.r32(esi.wrapping_add(4));
                ecx = edi;
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x4CF0D5; continue; }
                pc = 0x4CF0C8;
                continue;
            }
            0x4CF0C8 => {
                eax = self.m.r32(esi.wrapping_add(8));
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                fl_c = (((eax as i32) >> (2 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (2 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = 2;
                if fl_a > fl_b { pc = 0x4CF0DA; continue; }
                pc = 0x4CF0D5;
                continue;
            }
            0x4CF0D5 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CF0DA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x4CF0DA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CEE70, 0x4CF0DA);
                pc = 0x4CF0DA;
                continue;
            }
            0x4CF0DA => {
                edx = self.m.r32(esi.wrapping_add(4));
                eax = self.m.r32(edi);
                self.m.w32(edx.wrapping_add(8), (eax));
                self.m.w32(ebx.wrapping_add(0x570), (0));
                pc = 0x4CF18E;
                continue;
            }
            0x4CF0F1 => {
                fl_a = edi; fl_b = self.m.r32(ebp.wrapping_add(0x10));
                if fl_a != fl_b { pc = 0x4CF142; continue; }
                pc = 0x4CF0F6;
                continue;
            }
            0x4CF0F6 => {
                ecx = self.m.r32(esi.wrapping_add(4));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x4CF10A; continue; }
                pc = 0x4CF0FD;
                continue;
            }
            0x4CF0FD => {
                eax = self.m.r32(esi.wrapping_add(8));
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                fl_c = (((eax as i32) >> (2 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (2 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = 1;
                if fl_a > fl_b { pc = 0x4CF10F; continue; }
                pc = 0x4CF10A;
                continue;
            }
            0x4CF10A => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CF10F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x4CF10F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CEE70, 0x4CF10F);
                pc = 0x4CF10F;
                continue;
            }
            0x4CF10F => {
                edi = self.m.r32(esi.wrapping_add(4));
                ecx = self.m.r32(esi.wrapping_add(4));
                let addo = 4;
                edi = edi.wrapping_add(4);
                fl_a = edi; fl_b = addo;
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x4CF129; continue; }
                pc = 0x4CF11C;
                continue;
            }
            0x4CF11C => {
                eax = self.m.r32(esi.wrapping_add(8));
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                fl_c = (((eax as i32) >> (2 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (2 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = 2;
                if fl_a > fl_b { pc = 0x4CF12E; continue; }
                pc = 0x4CF129;
                continue;
            }
            0x4CF129 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CF12E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x4CF12E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CEE70, 0x4CF12E);
                pc = 0x4CF12E;
                continue;
            }
            0x4CF12E => {
                ecx = self.m.r32(esi.wrapping_add(4));
                edx = self.m.r32(edi);
                self.m.w32(ecx.wrapping_add(8), (edx));
                self.m.w32(ebx.wrapping_add(0x570), (0));
                pc = 0x4CF18E;
                continue;
            }
            0x4CF142 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CF147);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c83f1(&mut r) { self.gen_bt.push(0x4CF147); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CEE70, 0x4CF147);
                eax = self.m.r32(eax.wrapping_add(8));
                { let v = 0x2000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = (edi & 0xFFFF);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A594);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CF160);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4CF160); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CEE70, 0x4CF160);
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x10), (eax));
                if fl_a == 0 { pc = 0x4CF3CE; continue; }
                pc = 0x4CF16C;
                continue;
            }
            0x4CF16C => {
                edi = 2;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CF176);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_507c20(&mut r) { self.gen_bt.push(0x4CF176); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CEE70, 0x4CF176);
                edx = self.m.r32(esp.wrapping_add(0x10));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CF182);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4cf820(&mut r) { self.gen_bt.push(0x4CF182); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CEE70, 0x4CF182);
                self.m.w32(edi, (eax));
                self.m.w32(ebx.wrapping_add(0x570), (1));
                pc = 0x4CF18E;
                continue;
            }
            0x4CF18E => {
                fl_a = self.m.r32(ebx.wrapping_add(0xE4)); fl_b = 0;
                if fl_a == fl_b { pc = 0x4CF1DE; continue; }
                pc = 0x4CF197;
                continue;
            }
            0x4CF197 => {
                ecx = self.m.r32(esi.wrapping_add(4));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x4CF1AB; continue; }
                pc = 0x4CF19E;
                continue;
            }
            0x4CF19E => {
                eax = self.m.r32(esi.wrapping_add(8));
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                fl_c = (((eax as i32) >> (2 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (2 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = 2;
                if fl_a > fl_b { pc = 0x4CF1B0; continue; }
                pc = 0x4CF1AB;
                continue;
            }
            0x4CF1AB => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CF1B0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x4CF1B0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CEE70, 0x4CF1B0);
                pc = 0x4CF1B0;
                continue;
            }
            0x4CF1B0 => {
                eax = self.m.r32(esi.wrapping_add(4));
                edi = self.m.r32(eax.wrapping_add(8));
                fl_a = self.m.r32(edi.wrapping_add(4)); fl_b = 0;
                if fl_a != fl_b { pc = 0x4CF1CC; continue; }
                pc = 0x4CF1BC;
                continue;
            }
            0x4CF1BC => {
                ecx = self.m.r32(0x79D6D4);
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x58));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CF1C9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4CF1C9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CEE70, 0x4CF1C9);
                self.m.w32(edi.wrapping_add(4), (eax));
                pc = 0x4CF1CC;
                continue;
            }
            0x4CF1CC => {
                ecx = self.m.r32(edi.wrapping_add(4));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x1C));
                { let v = 0x10; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x24);
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CF1DE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4CF1DE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CEE70, 0x4CF1DE);
                pc = 0x4CF1DE;
                continue;
            }
            0x4CF1DE => {
                edi = self.m.r32(ebp.wrapping_add(0x18));
                fl_a = edi; fl_b = self.m.r32(ebp.wrapping_add(0xC));
                if fl_a != fl_b { pc = 0x4CF22E; continue; }
                pc = 0x4CF1E6;
                continue;
            }
            0x4CF1E6 => {
                eax = self.m.r32(esi.wrapping_add(4));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x4CF1F7; continue; }
                pc = 0x4CF1ED;
                continue;
            }
            0x4CF1ED => {
                ecx = self.m.r32(esi.wrapping_add(8));
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                fl_c = (((ecx as i32) >> (2 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (2 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x4CF1FC; continue; }
                pc = 0x4CF1F7;
                continue;
            }
            0x4CF1F7 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CF1FC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x4CF1FC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CEE70, 0x4CF1FC);
                pc = 0x4CF1FC;
                continue;
            }
            0x4CF1FC => {
                edi = self.m.r32(esi.wrapping_add(4));
                ecx = edi;
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x4CF212; continue; }
                pc = 0x4CF205;
                continue;
            }
            0x4CF205 => {
                eax = self.m.r32(esi.wrapping_add(8));
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                fl_c = (((eax as i32) >> (2 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (2 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = 3;
                if fl_a > fl_b { pc = 0x4CF217; continue; }
                pc = 0x4CF212;
                continue;
            }
            0x4CF212 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CF217);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x4CF217); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CEE70, 0x4CF217);
                pc = 0x4CF217;
                continue;
            }
            0x4CF217 => {
                edx = self.m.r32(esi.wrapping_add(4));
                eax = self.m.r32(edi);
                self.m.w32(edx.wrapping_add(0xC), (eax));
                self.m.w32(ebx.wrapping_add(0x574), (0));
                pc = 0x4CF2FC;
                continue;
            }
            0x4CF22E => {
                fl_a = edi; fl_b = self.m.r32(ebp.wrapping_add(0x10));
                if fl_a != fl_b { pc = 0x4CF27F; continue; }
                pc = 0x4CF233;
                continue;
            }
            0x4CF233 => {
                ecx = self.m.r32(esi.wrapping_add(4));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x4CF247; continue; }
                pc = 0x4CF23A;
                continue;
            }
            0x4CF23A => {
                eax = self.m.r32(esi.wrapping_add(8));
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                fl_c = (((eax as i32) >> (2 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (2 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = 1;
                if fl_a > fl_b { pc = 0x4CF24C; continue; }
                pc = 0x4CF247;
                continue;
            }
            0x4CF247 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CF24C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x4CF24C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CEE70, 0x4CF24C);
                pc = 0x4CF24C;
                continue;
            }
            0x4CF24C => {
                edi = self.m.r32(esi.wrapping_add(4));
                ecx = self.m.r32(esi.wrapping_add(4));
                let addo = 4;
                edi = edi.wrapping_add(4);
                fl_a = edi; fl_b = addo;
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x4CF266; continue; }
                pc = 0x4CF259;
                continue;
            }
            0x4CF259 => {
                eax = self.m.r32(esi.wrapping_add(8));
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                fl_c = (((eax as i32) >> (2 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (2 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = 3;
                if fl_a > fl_b { pc = 0x4CF26B; continue; }
                pc = 0x4CF266;
                continue;
            }
            0x4CF266 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CF26B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x4CF26B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CEE70, 0x4CF26B);
                pc = 0x4CF26B;
                continue;
            }
            0x4CF26B => {
                ecx = self.m.r32(esi.wrapping_add(4));
                edx = self.m.r32(edi);
                self.m.w32(ecx.wrapping_add(0xC), (edx));
                self.m.w32(ebx.wrapping_add(0x574), (0));
                pc = 0x4CF2FC;
                continue;
            }
            0x4CF27F => {
                fl_a = edi; fl_b = self.m.r32(ebp.wrapping_add(0x14));
                if fl_a != fl_b { pc = 0x4CF2B0; continue; }
                pc = 0x4CF284;
                continue;
            }
            0x4CF284 => {
                edi = 2;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CF28E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_507c20(&mut r) { self.gen_bt.push(0x4CF28E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CEE70, 0x4CF28E);
                edi = 3;
                self.m.w32(esp.wrapping_add(0x10), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CF29C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_507c20(&mut r) { self.gen_bt.push(0x4CF29C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CEE70, 0x4CF29C);
                ecx = self.m.r32(esp.wrapping_add(0x10));
                edx = self.m.r32(ecx);
                self.m.w32(eax, (edx));
                self.m.w32(ebx.wrapping_add(0x574), (0));
                pc = 0x4CF2FC;
                continue;
            }
            0x4CF2B0 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CF2B5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c83f1(&mut r) { self.gen_bt.push(0x4CF2B5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CEE70, 0x4CF2B5);
                eax = self.m.r32(eax.wrapping_add(8));
                { let v = 0x2000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = (edi & 0xFFFF);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A594);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CF2CE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4CF2CE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CEE70, 0x4CF2CE);
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x10), (eax));
                if fl_a == 0 { pc = 0x4CF3CE; continue; }
                pc = 0x4CF2DA;
                continue;
            }
            0x4CF2DA => {
                edi = 3;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CF2E4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_507c20(&mut r) { self.gen_bt.push(0x4CF2E4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CEE70, 0x4CF2E4);
                edx = self.m.r32(esp.wrapping_add(0x10));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CF2F0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4cf820(&mut r) { self.gen_bt.push(0x4CF2F0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CEE70, 0x4CF2F0);
                self.m.w32(edi, (eax));
                self.m.w32(ebx.wrapping_add(0x574), (1));
                pc = 0x4CF2FC;
                continue;
            }
            0x4CF2FC => {
                fl_a = self.m.r32(ebx.wrapping_add(0xE4)); fl_b = 0;
                if fl_a == fl_b { pc = 0x4CF34C; continue; }
                pc = 0x4CF305;
                continue;
            }
            0x4CF305 => {
                ecx = self.m.r32(esi.wrapping_add(4));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x4CF319; continue; }
                pc = 0x4CF30C;
                continue;
            }
            0x4CF30C => {
                eax = self.m.r32(esi.wrapping_add(8));
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                fl_c = (((eax as i32) >> (2 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (2 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = 3;
                if fl_a > fl_b { pc = 0x4CF31E; continue; }
                pc = 0x4CF319;
                continue;
            }
            0x4CF319 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CF31E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x4CF31E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CEE70, 0x4CF31E);
                pc = 0x4CF31E;
                continue;
            }
            0x4CF31E => {
                eax = self.m.r32(esi.wrapping_add(4));
                esi = self.m.r32(eax.wrapping_add(0xC));
                fl_a = self.m.r32(esi.wrapping_add(4)); fl_b = 0;
                if fl_a != fl_b { pc = 0x4CF33A; continue; }
                pc = 0x4CF32A;
                continue;
            }
            0x4CF32A => {
                ecx = self.m.r32(0x79D6D4);
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x58));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CF337);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4CF337); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CEE70, 0x4CF337);
                self.m.w32(esi.wrapping_add(4), (eax));
                pc = 0x4CF33A;
                continue;
            }
            0x4CF33A => {
                ecx = self.m.r32(esi.wrapping_add(4));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x1C));
                { let v = 0x10; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x18);
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CF34C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4CF34C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CEE70, 0x4CF34C);
                pc = 0x4CF34C;
                continue;
            }
            0x4CF34C => {
                esi = ebx.wrapping_add(0x54);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CF358);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4015a0(&mut r) { self.gen_bt.push(0x4CF358); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CEE70, 0x4CF358);
                edi = eax;
                fl_a = self.m.r32(edi.wrapping_add(4)); fl_b = 0;
                if fl_a != fl_b { pc = 0x4CF370; continue; }
                pc = 0x4CF360;
                continue;
            }
            0x4CF360 => {
                ecx = self.m.r32(0x79D6D4);
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x58));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CF36D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4CF36D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CEE70, 0x4CF36D);
                self.m.w32(edi.wrapping_add(4), (eax));
                pc = 0x4CF370;
                continue;
            }
            0x4CF370 => {
                ecx = self.m.r32(edi.wrapping_add(4));
                edx = self.m.r32(ecx.wrapping_add(4));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                self.m.w32(esp.wrapping_add(0x14), (edx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CF383);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4015a0(&mut r) { self.gen_bt.push(0x4CF383); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CEE70, 0x4CF383);
                edi = eax;
                fl_a = self.m.r32(edi.wrapping_add(4)); fl_b = 0;
                if fl_a != fl_b { pc = 0x4CF39B; continue; }
                pc = 0x4CF38B;
                continue;
            }
            0x4CF38B => {
                ecx = self.m.r32(0x79D6D4);
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x58));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CF398);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4CF398); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CEE70, 0x4CF398);
                self.m.w32(edi.wrapping_add(4), (eax));
                pc = 0x4CF39B;
                continue;
            }
            0x4CF39B => {
                eax = self.m.r32(edi.wrapping_add(4));
                ecx = self.m.r32(eax.wrapping_add(8));
                edx = self.m.r32(esp.wrapping_add(0x10));
                { let v = 0xE; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CF3B6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c64e1(&mut r) { self.gen_bt.push(0x4CF3B6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CEE70, 0x4CF3B6);
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x20));
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CF3BF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4CF3BF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CEE70, 0x4CF3BF);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CF3C8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4015a0(&mut r) { self.gen_bt.push(0x4CF3C8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CEE70, 0x4CF3C8);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CF3CE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4cf680(&mut r) { self.gen_bt.push(0x4CF3CE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CEE70, 0x4CF3CE);
                pc = 0x4CF3CE;
                continue;
            }
            0x4CF3CE => {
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
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4cf3e0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4cf3e0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4CF3E0, 0);
        let mut pc = 0x4CF3E0u32;
        loop {
            match pc {
            0x4CF3E0 => {
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                eax = self.m.r32(esp.wrapping_add(0xC));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x2010; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x400000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A594);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CF400);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4CF400); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CF3E0, 0x4CF400);
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0xC), (eax));
                if fl_a == 0 { pc = 0x4CF66B; continue; }
                pc = 0x4CF40C;
                continue;
            }
            0x4CF40C => {
                fl_a = self.m.r32(esi.wrapping_add(edi.wrapping_mul(4)).wrapping_add(0x568)); fl_b = 0;
                if fl_a == fl_b { pc = 0x4CF491; continue; }
                pc = 0x4CF416;
                continue;
            }
            0x4CF416 => {
                ecx = self.m.r32(esi.wrapping_add(0xC4));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x4CF42F; continue; }
                pc = 0x4CF420;
                continue;
            }
            0x4CF420 => {
                eax = self.m.r32(esi.wrapping_add(0xC8));
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                fl_c = (((eax as i32) >> (2 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (2 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = edi; fl_b = eax;
                if fl_a < fl_b { pc = 0x4CF434; continue; }
                pc = 0x4CF42F;
                continue;
            }
            0x4CF42F => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CF434);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x4CF434); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CF3E0, 0x4CF434);
                pc = 0x4CF434;
                continue;
            }
            0x4CF434 => {
                ecx = self.m.r32(esi.wrapping_add(0xC4));
                eax = self.m.r32(ecx.wrapping_add(edi.wrapping_mul(4)));
                fl_a = self.m.r32(eax.wrapping_add(4)); fl_b = 0;
                if fl_a == fl_b { pc = 0x4CF453; continue; }
                pc = 0x4CF443;
                continue;
            }
            0x4CF443 => {
                eax = self.m.r32(eax.wrapping_add(4));
                ebx = self.m.r32(eax);
                ecx = eax;
                eax = self.m.r32(ebx.wrapping_add(0x18));
                edx = esp.wrapping_add(8);
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CF453);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4CF453); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CF3E0, 0x4CF453);
                pc = 0x4CF453;
                continue;
            }
            0x4CF453 => {
                ecx = self.m.r32(esi.wrapping_add(0xC4));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x4CF46C; continue; }
                pc = 0x4CF45D;
                continue;
            }
            0x4CF45D => {
                eax = self.m.r32(esi.wrapping_add(0xC8));
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                fl_c = (((eax as i32) >> (2 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (2 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = edi; fl_b = eax;
                if fl_a < fl_b { pc = 0x4CF471; continue; }
                pc = 0x4CF46C;
                continue;
            }
            0x4CF46C => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CF471);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x4CF471); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CF3E0, 0x4CF471);
                pc = 0x4CF471;
                continue;
            }
            0x4CF471 => {
                ecx = self.m.r32(esi.wrapping_add(0xC4));
                ecx = self.m.r32(ecx.wrapping_add(edi.wrapping_mul(4)));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x4CF486; continue; }
                pc = 0x4CF47E;
                continue;
            }
            0x4CF47E => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CF486);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4CF486); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CF3E0, 0x4CF486);
                pc = 0x4CF486;
                continue;
            }
            0x4CF486 => {
                self.m.w32(esi.wrapping_add(edi.wrapping_mul(4)).wrapping_add(0x568), (0));
                pc = 0x4CF491;
                continue;
            }
            0x4CF491 => {
                ecx = self.m.r32(esi.wrapping_add(0xC4));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x4CF4AA; continue; }
                pc = 0x4CF49B;
                continue;
            }
            0x4CF49B => {
                eax = self.m.r32(esi.wrapping_add(0xC8));
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                fl_c = (((eax as i32) >> (2 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (2 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = edi; fl_b = eax;
                if fl_a < fl_b { pc = 0x4CF4AF; continue; }
                pc = 0x4CF4AA;
                continue;
            }
            0x4CF4AA => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CF4AF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x4CF4AF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CF3E0, 0x4CF4AF);
                pc = 0x4CF4AF;
                continue;
            }
            0x4CF4AF => {
                ecx = self.m.r32(esp.wrapping_add(0xC));
                ebp = self.m.r32(esi.wrapping_add(0xC4));
                ebx = edi.wrapping_mul(4);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                let addo = ebx;
                ebp = ebp.wrapping_add(ebx);
                fl_a = ebp; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CF4CC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4cf820(&mut r) { self.gen_bt.push(0x4CF4CC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CF3E0, 0x4CF4CC);
                self.m.w32(ebp, (eax));
                ecx = self.m.r32(esi.wrapping_add(0xC4));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x4CF4E8; continue; }
                pc = 0x4CF4D9;
                continue;
            }
            0x4CF4D9 => {
                eax = self.m.r32(esi.wrapping_add(0xC8));
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                fl_c = (((eax as i32) >> (2 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (2 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = edi; fl_b = eax;
                if fl_a < fl_b { pc = 0x4CF4ED; continue; }
                pc = 0x4CF4E8;
                continue;
            }
            0x4CF4E8 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CF4ED);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x4CF4ED); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CF3E0, 0x4CF4ED);
                pc = 0x4CF4ED;
                continue;
            }
            0x4CF4ED => {
                edx = self.m.r32(esi.wrapping_add(0xC4));
                fl_a = self.m.r32(ebx.wrapping_add(edx.wrapping_mul(1))); fl_b = 0;
                if fl_a == fl_b { pc = 0x4CF66B; continue; }
                pc = 0x4CF4FD;
                continue;
            }
            0x4CF4FD => {
                eax = self.m.r32(esp.wrapping_add(0x14));
                ecx = edi;
                fl_c = ((ecx as u64) >> (32 - 8)) as u32 & 1;
                ecx = ecx.wrapping_shl(8 & 31);
                fl_a = ecx; fl_b = 0;
                ebp = 1;
                edx = ecx.wrapping_add(esi.wrapping_mul(1)).wrapping_add(0x148);
                self.m.w32(esi.wrapping_add(edi.wrapping_mul(4)).wrapping_add(0x568), (ebp));
                self.m.w32(esi.wrapping_add(0x558), (ebp));
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                pc = 0x4CF521;
                continue;
            }
            0x4CF521 => {
                ecx = (ecx & !0xFF) | (((self.m.r8(eax) as u32)) & 0xFF);
                self.m.w8(edx.wrapping_add(eax.wrapping_mul(1)), ((ecx & 0xFF)) as u8);
                let addo = ebp;
                eax = eax.wrapping_add(ebp);
                fl_a = eax; fl_b = addo;
                fl_a = (((ecx & 0xFF) & (ecx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x4CF521; continue; }
                pc = 0x4CF52C;
                continue;
            }
            0x4CF52C => {
                fl_a = self.m.r32(esi.wrapping_add(0xE4)); fl_b = 0;
                if fl_a == fl_b { pc = 0x4CF584; continue; }
                pc = 0x4CF535;
                continue;
            }
            0x4CF535 => {
                ecx = self.m.r32(esi.wrapping_add(0xC4));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x4CF54E; continue; }
                pc = 0x4CF53F;
                continue;
            }
            0x4CF53F => {
                eax = self.m.r32(esi.wrapping_add(0xC8));
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                fl_c = (((eax as i32) >> (2 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (2 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = edi; fl_b = eax;
                if fl_a < fl_b { pc = 0x4CF553; continue; }
                pc = 0x4CF54E;
                continue;
            }
            0x4CF54E => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CF553);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x4CF553); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CF3E0, 0x4CF553);
                pc = 0x4CF553;
                continue;
            }
            0x4CF553 => {
                edx = self.m.r32(esi.wrapping_add(0xC4));
                ebp = self.m.r32(ebx.wrapping_add(edx.wrapping_mul(1)));
                fl_a = self.m.r32(ebp.wrapping_add(4)); fl_b = 0;
                if fl_a != fl_b { pc = 0x4CF572; continue; }
                pc = 0x4CF562;
                continue;
            }
            0x4CF562 => {
                ecx = self.m.r32(0x79D6D4);
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x58));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CF56F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4CF56F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CF3E0, 0x4CF56F);
                self.m.w32(ebp.wrapping_add(4), (eax));
                pc = 0x4CF572;
                continue;
            }
            0x4CF572 => {
                ecx = self.m.r32(ebp.wrapping_add(4));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x1C));
                { let v = 0x10; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x1C);
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CF584);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4CF584); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CF3E0, 0x4CF584);
                pc = 0x4CF584;
                continue;
            }
            0x4CF584 => {
                ecx = self.m.r32(esi.wrapping_add(0xC4));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x4CF59D; continue; }
                pc = 0x4CF58E;
                continue;
            }
            0x4CF58E => {
                eax = self.m.r32(esi.wrapping_add(0xC8));
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                fl_c = (((eax as i32) >> (2 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (2 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = edi; fl_b = eax;
                if fl_a < fl_b { pc = 0x4CF5A2; continue; }
                pc = 0x4CF59D;
                continue;
            }
            0x4CF59D => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CF5A2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x4CF5A2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CF3E0, 0x4CF5A2);
                pc = 0x4CF5A2;
                continue;
            }
            0x4CF5A2 => {
                ecx = self.m.r32(esi.wrapping_add(0xC4));
                ebp = self.m.r32(ebx.wrapping_add(ecx.wrapping_mul(1)));
                fl_a = self.m.r32(ebp.wrapping_add(4)); fl_b = 0;
                if fl_a != fl_b { pc = 0x4CF5C1; continue; }
                pc = 0x4CF5B1;
                continue;
            }
            0x4CF5B1 => {
                ecx = self.m.r32(0x79D6D4);
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x58));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CF5BE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4CF5BE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CF3E0, 0x4CF5BE);
                self.m.w32(ebp.wrapping_add(4), (eax));
                pc = 0x4CF5C1;
                continue;
            }
            0x4CF5C1 => {
                ecx = self.m.r32(ebp.wrapping_add(4));
                ebx = self.m.r32(ecx.wrapping_add(8));
                ecx = self.m.r32(esi.wrapping_add(0xC4));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x4CF5E0; continue; }
                pc = 0x4CF5D1;
                continue;
            }
            0x4CF5D1 => {
                eax = self.m.r32(esi.wrapping_add(0xC8));
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                fl_c = (((eax as i32) >> (2 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (2 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = edi; fl_b = eax;
                if fl_a < fl_b { pc = 0x4CF5E5; continue; }
                pc = 0x4CF5E0;
                continue;
            }
            0x4CF5E0 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CF5E5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x4CF5E5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CF3E0, 0x4CF5E5);
                pc = 0x4CF5E5;
                continue;
            }
            0x4CF5E5 => {
                edx = self.m.r32(esi.wrapping_add(0xC4));
                eax = self.m.r32(esp.wrapping_add(8));
                ebp = self.m.r32(eax.wrapping_add(edx.wrapping_mul(1)));
                fl_a = self.m.r32(ebp.wrapping_add(4)); fl_b = 0;
                if fl_a != fl_b { pc = 0x4CF608; continue; }
                pc = 0x4CF5F8;
                continue;
            }
            0x4CF5F8 => {
                ecx = self.m.r32(0x79D6D4);
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x58));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CF605);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4CF605); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CF3E0, 0x4CF605);
                self.m.w32(ebp.wrapping_add(4), (eax));
                pc = 0x4CF608;
                continue;
            }
            0x4CF608 => {
                ecx = self.m.r32(ebp.wrapping_add(4));
                edx = self.m.r32(ecx.wrapping_add(4));
                { let v = 0xE; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CF61F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c64e1(&mut r) { self.gen_bt.push(0x4CF61F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CF3E0, 0x4CF61F);
                eax = self.m.r32(esi.wrapping_add(0x54));
                edx = self.m.r32(eax.wrapping_add(0x20));
                ebp = esi.wrapping_add(0x54);
                ecx = ebp;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CF62C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4CF62C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CF3E0, 0x4CF62C);
                ecx = self.m.r32(esi.wrapping_add(0xC4));
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx; fl_b = ebx;
                if fl_a == fl_b { pc = 0x4CF647; continue; }
                pc = 0x4CF638;
                continue;
            }
            0x4CF638 => {
                eax = self.m.r32(esi.wrapping_add(0xC8));
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                fl_c = (((eax as i32) >> (2 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (2 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = edi; fl_b = eax;
                if fl_a < fl_b { pc = 0x4CF64C; continue; }
                pc = 0x4CF647;
                continue;
            }
            0x4CF647 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CF64C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x4CF64C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CF3E0, 0x4CF64C);
                pc = 0x4CF64C;
                continue;
            }
            0x4CF64C => {
                eax = self.m.r32(esi.wrapping_add(0xC4));
                ecx = self.m.r32(esp.wrapping_add(8));
                eax = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(1)));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CF65F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4cf680(&mut r) { self.gen_bt.push(0x4CF65F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CF3E0, 0x4CF65F);
                self.m.w32(ebp.wrapping_add(0x88), (ebx));
                self.m.w32(ebp.wrapping_add(0x8C), (ebx));
                pc = 0x4CF66B;
                continue;
            }
            0x4CF66B => {
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

    /// WA 0x4cf680 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4cf680(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4CF680, 0);
        let mut pc = 0x4CF680u32;
        loop {
            match pc {
            0x4CF680 => {
                fl_a = esp; fl_b = 0x104;
                esp = esp.wrapping_sub(0x104);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x10C));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                eax = self.m.r32(ebx.wrapping_add(0x144));
                fl_a = eax & eax; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == 0 { pc = 0x4CF6CF; continue; }
                pc = 0x4CF69C;
                continue;
            }
            0x4CF69C => {
                fl_a = self.m.r32(eax.wrapping_add(4)); fl_b = 0;
                if fl_a != fl_b { pc = 0x4CF6AD; continue; }
                pc = 0x4CF6A2;
                continue;
            }
            0x4CF6A2 => {
                eax = self.m.r32(0x7A0F1C);
                self.m.w32(esp.wrapping_add(0xC), (eax));
                pc = 0x4CF6BD;
                continue;
            }
            0x4CF6AD => {
                eax = self.m.r32(eax.wrapping_add(4));
                edi = self.m.r32(eax);
                ecx = eax;
                eax = self.m.r32(edi.wrapping_add(0x18));
                edx = esp.wrapping_add(0xC);
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CF6BD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4CF6BD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CF680, 0x4CF6BD);
                pc = 0x4CF6BD;
                continue;
            }
            0x4CF6BD => {
                ecx = self.m.r32(ebx.wrapping_add(0x144));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x4CF6CF; continue; }
                pc = 0x4CF6C7;
                continue;
            }
            0x4CF6C7 => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CF6CF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4CF6CF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CF680, 0x4CF6CF);
                pc = 0x4CF6CF;
                continue;
            }
            0x4CF6CF => {
                fl_a = self.m.r32(esi.wrapping_add(4)); fl_b = 0;
                if fl_a != fl_b { pc = 0x4CF6E5; continue; }
                pc = 0x4CF6D5;
                continue;
            }
            0x4CF6D5 => {
                ecx = self.m.r32(0x79D6D4);
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x58));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CF6E2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4CF6E2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CF680, 0x4CF6E2);
                self.m.w32(esi.wrapping_add(4), (eax));
                pc = 0x4CF6E5;
                continue;
            }
            0x4CF6E5 => {
                eax = self.m.r32(esi.wrapping_add(4));
                fl_a = eax & eax; fl_b = 0;
                edi = self.m.r32(eax.wrapping_add(8));
                if fl_a != 0 { pc = 0x4CF6FF; continue; }
                pc = 0x4CF6EF;
                continue;
            }
            0x4CF6EF => {
                ecx = self.m.r32(0x79D6D4);
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x58));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CF6FC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4CF6FC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CF680, 0x4CF6FC);
                self.m.w32(esi.wrapping_add(4), (eax));
                pc = 0x4CF6FF;
                continue;
            }
            0x4CF6FF => {
                ecx = self.m.r32(esi.wrapping_add(4));
                edx = self.m.r32(ecx.wrapping_add(4));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x18);
                { let v = 0x65F5D8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CF716);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d125a(&mut r) { self.gen_bt.push(0x4CF716); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CF680, 0x4CF716);
                { let v = 0xC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CF71D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ab8(&mut r) { self.gen_bt.push(0x4CF71D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CF680, 0x4CF71D);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x4CF735; continue; }
                pc = 0x4CF724;
                continue;
            }
            0x4CF724 => {
                self.m.w32(eax, (0x643F64));
                self.m.w32(eax.wrapping_add(4), (0));
                esi = eax;
                pc = 0x4CF737;
                continue;
            }
            0x4CF735 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x4CF737;
                continue;
            }
            0x4CF737 => {
                self.m.w32(ebx.wrapping_add(0x144), (esi));
                fl_a = self.m.r32(esi.wrapping_add(4)); fl_b = 0;
                if fl_a != fl_b { pc = 0x4CF753; continue; }
                pc = 0x4CF743;
                continue;
            }
            0x4CF743 => {
                ecx = self.m.r32(0x79D6D4);
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x58));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CF750);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4CF750); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CF680, 0x4CF750);
                self.m.w32(esi.wrapping_add(4), (eax));
                pc = 0x4CF753;
                continue;
            }
            0x4CF753 => {
                edx = self.m.r32(esi.wrapping_add(4));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x11; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x18);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = esp.wrapping_add(0x1C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CF769);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a1ad0(&mut r) { self.gen_bt.push(0x4CF769); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CF680, 0x4CF769);
                eax = self.m.r32(esp.wrapping_add(0xC));
                fl_a = eax; fl_b = self.m.r32(0x7C033C);
                if fl_a != fl_b { pc = 0x4CF7AF; continue; }
                pc = 0x4CF775;
                continue;
            }
            0x4CF775 => {
                esi = self.m.r32(ebx.wrapping_add(0x144));
                fl_a = self.m.r32(esi.wrapping_add(4)); fl_b = 0;
                if fl_a != fl_b { pc = 0x4CF791; continue; }
                pc = 0x4CF781;
                continue;
            }
            0x4CF781 => {
                ecx = self.m.r32(0x79D6D4);
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x58));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CF78E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4CF78E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CF680, 0x4CF78E);
                self.m.w32(esi.wrapping_add(4), (eax));
                pc = 0x4CF791;
                continue;
            }
            0x4CF791 => {
                ecx = self.m.r32(esi.wrapping_add(4));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x1C));
                { let v = 0x10; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x14);
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CF7A3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4CF7A3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CF680, 0x4CF7A3);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x104;
                esp = esp.wrapping_add(0x104);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4CF7AF => {
                ecx = self.m.r32(ebx.wrapping_add(0x144));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x4CF7C1; continue; }
                pc = 0x4CF7B9;
                continue;
            }
            0x4CF7B9 => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CF7C1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4CF7C1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CF680, 0x4CF7C1);
                pc = 0x4CF7C1;
                continue;
            }
            0x4CF7C1 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ebx.wrapping_add(0x144), (0));
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x104;
                esp = esp.wrapping_add(0x104);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4cf820 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4cf820(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4CF820, 0);
        let mut pc = 0x4CF820u32;
        loop {
            match pc {
            0x4CF820 => {
                ecx = self.m.r32(esp.wrapping_add(4));
                fl_a = esp; fl_b = 0x28;
                esp = esp.wrapping_sub(0x28);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x20);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x18; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A070);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CF839);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4CF839); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CF820, 0x4CF839);
                { let v = 0xC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CF840);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ab8(&mut r) { self.gen_bt.push(0x4CF840); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CF820, 0x4CF840);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x4CF858; continue; }
                pc = 0x4CF847;
                continue;
            }
            0x4CF847 => {
                self.m.w32(eax, (0x643F64));
                self.m.w32(eax.wrapping_add(4), (0));
                ebp = eax;
                pc = 0x4CF85A;
                continue;
            }
            0x4CF858 => {
                ebp = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x4CF85A;
                continue;
            }
            0x4CF85A => {
                fl_a = self.m.r32(ebp.wrapping_add(4)); fl_b = 0;
                esi = self.m.r32(esp.wrapping_add(0x28));
                edi = self.m.r32(esp.wrapping_add(0x24));
                if fl_a != fl_b { pc = 0x4CF878; continue; }
                pc = 0x4CF868;
                continue;
            }
            0x4CF868 => {
                ecx = self.m.r32(0x79D6D4);
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x58));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CF875);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4CF875); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CF820, 0x4CF875);
                self.m.w32(ebp.wrapping_add(4), (eax));
                pc = 0x4CF878;
                continue;
            }
            0x4CF878 => {
                ecx = self.m.r32(ebp.wrapping_add(4));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x14));
                { let v = 0x11; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x1C);
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CF88A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4CF88A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CF820, 0x4CF88A);
                ecx = self.m.r32(esp.wrapping_add(0x10));
                fl_a = ecx; fl_b = self.m.r32(0x7C033C);
                if fl_a != fl_b { pc = 0x4CF8F2; continue; }
                pc = 0x4CF896;
                continue;
            }
            0x4CF896 => {
                ecx = self.m.r32(esp.wrapping_add(0x24));
                let addo = 3;
                ecx = ecx.wrapping_add(3);
                fl_a = ecx; fl_b = addo;
                ecx = ecx & 0xFFFFFFFC;
                fl_a = ecx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x2C), (ecx));
                fl_a = self.m.r32(ebp.wrapping_add(4)); fl_b = 0;
                if fl_a != fl_b { pc = 0x4CF8BA; continue; }
                pc = 0x4CF8AA;
                continue;
            }
            0x4CF8AA => {
                ecx = self.m.r32(0x79D6D4);
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x58));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CF8B7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4CF8B7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CF820, 0x4CF8B7);
                self.m.w32(ebp.wrapping_add(4), (eax));
                pc = 0x4CF8BA;
                continue;
            }
            0x4CF8BA => {
                ecx = self.m.r32(ebp.wrapping_add(4));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0xC));
                edx = esp.wrapping_add(0x14);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x1C);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x24);
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CF8D2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4CF8D2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CF820, 0x4CF8D2);
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esp.wrapping_add(0x1C)); fl_b = ecx;
                ecx = (ecx & !0xFF) | (((fl_a != fl_b) as u32) & 0xFF);
                fl_a = ecx; fl_b = 1;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4CF909; continue; }
                pc = 0x4CF8E0;
                continue;
            }
            0x4CF8E0 => {
                ecx = self.m.r32(ebp.wrapping_add(4));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x4CF8F2; continue; }
                pc = 0x4CF8E7;
                continue;
            }
            0x4CF8E7 => {
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x18));
                edx = esp.wrapping_add(0x3C);
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CF8F2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4CF8F2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CF820, 0x4CF8F2);
                pc = 0x4CF8F2;
                continue;
            }
            0x4CF8F2 => {
                edx = self.m.r32(ebp);
                eax = self.m.r32(edx);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CF8FD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4CF8FD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CF820, 0x4CF8FD);
                eax = 0;
                fl_a = 0; fl_b = 0;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x28;
                esp = esp.wrapping_add(0x28);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4CF909 => {
                ecx = self.m.r32(esp.wrapping_add(0x28));
                fl_a = ecx & ecx; fl_b = 0;
                eax = self.m.r32(esp.wrapping_add(0x2C));
                esi = self.m.r32(esp.wrapping_add(0x18));
                ebx = self.m.r32(esp.wrapping_add(0x34));
                edx = eax;
                if (fl_a as i32) >= 0 { pc = 0x4CF929; continue; }
                pc = 0x4CF91F;
                continue;
            }
            0x4CF91F => {
                fl_a = 0; fl_b = ecx;
                ecx = 0u32.wrapping_sub(ecx);
                edi = ebx;
                self.m.w32(esp.wrapping_add(0x28), (ecx));
                pc = 0x4CF937;
                continue;
            }
            0x4CF929 => {
                edi = ecx.wrapping_sub(1);
                edi = edi.wrapping_mul(eax);
                let addo = ebx;
                edi = edi.wrapping_add(ebx);
                fl_a = edi; fl_b = addo;
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                self.m.w32(esp.wrapping_add(0x2C), (eax));
                pc = 0x4CF937;
                continue;
            }
            0x4CF937 => {
                eax = self.m.r32(esp.wrapping_add(0x14));
                fl_a = edx; fl_b = eax;
                self.m.w32(esp.wrapping_add(0x10), (edx));
                if fl_a < fl_b { pc = 0x4CF947; continue; }
                pc = 0x4CF943;
                continue;
            }
            0x4CF943 => {
                self.m.w32(esp.wrapping_add(0x10), (eax));
                pc = 0x4CF947;
                continue;
            }
            0x4CF947 => {
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a != 0 { pc = 0x4CF970; continue; }
                pc = 0x4CF94B;
                continue;
            }
            0x4CF94B => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x4CF996; continue; }
                pc = 0x4CF951;
                continue;
            }
            0x4CF951 => {
                ecx = self.m.r32(esp.wrapping_add(0x10));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CF95E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x4CF95E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CF820, 0x4CF95E);
                let addo = self.m.r32(esp.wrapping_add(0x20));
                esi = esi.wrapping_add(self.m.r32(esp.wrapping_add(0x20)));
                fl_a = esi; fl_b = addo;
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = edi; fl_b = self.m.r32(esp.wrapping_add(0x28));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4CF951; continue; }
                pc = 0x4CF96E;
                continue;
            }
            0x4CF96E => {
                pc = 0x4CF996;
                continue;
            }
            0x4CF970 => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x4CF996; continue; }
                pc = 0x4CF976;
                continue;
            }
            0x4CF976 => {
                edx = self.m.r32(esp.wrapping_add(0x10));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CF982);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x4CF982); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CF820, 0x4CF982);
                let addo = self.m.r32(esp.wrapping_add(0x38));
                edi = edi.wrapping_add(self.m.r32(esp.wrapping_add(0x38)));
                fl_a = edi; fl_b = addo;
                let addo = self.m.r32(esp.wrapping_add(0x20));
                esi = esi.wrapping_add(self.m.r32(esp.wrapping_add(0x20)));
                fl_a = esi; fl_b = addo;
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = ebx; fl_b = self.m.r32(esp.wrapping_add(0x28));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4CF976; continue; }
                pc = 0x4CF996;
                continue;
            }
            0x4CF996 => {
                fl_a = self.m.r32(ebp.wrapping_add(4)); fl_b = 0;
                esi = self.m.r32(esp.wrapping_add(0x18));
                if fl_a != fl_b { pc = 0x4CF9B0; continue; }
                pc = 0x4CF9A0;
                continue;
            }
            0x4CF9A0 => {
                ecx = self.m.r32(0x79D6D4);
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x58));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CF9AD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4CF9AD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CF820, 0x4CF9AD);
                self.m.w32(ebp.wrapping_add(4), (eax));
                pc = 0x4CF9B0;
                continue;
            }
            0x4CF9B0 => {
                ecx = self.m.r32(ebp.wrapping_add(4));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x10));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x14);
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CF9BF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4CF9BF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CF820, 0x4CF9BF);
                ecx = self.m.r32(esp.wrapping_add(0x3C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A068);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CF9CA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4CF9CA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CF820, 0x4CF9CA);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x28;
                esp = esp.wrapping_add(0x28);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4cfaa0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4cfaa0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4CFAA0, 0);
        let mut pc = 0x4CFAA0u32;
        loop {
            match pc {
            0x4CFAA0 => {
                fl_a = esp; fl_b = 0x104;
                esp = esp.wrapping_sub(0x104);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x10C));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                eax = self.m.r32(ebx.wrapping_add(0x298));
                fl_a = eax & eax; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == 0 { pc = 0x4CFAEF; continue; }
                pc = 0x4CFABC;
                continue;
            }
            0x4CFABC => {
                fl_a = self.m.r32(eax.wrapping_add(4)); fl_b = 0;
                if fl_a != fl_b { pc = 0x4CFACD; continue; }
                pc = 0x4CFAC2;
                continue;
            }
            0x4CFAC2 => {
                eax = self.m.r32(0x7A0F1C);
                self.m.w32(esp.wrapping_add(0xC), (eax));
                pc = 0x4CFADD;
                continue;
            }
            0x4CFACD => {
                eax = self.m.r32(eax.wrapping_add(4));
                edi = self.m.r32(eax);
                ecx = eax;
                eax = self.m.r32(edi.wrapping_add(0x18));
                edx = esp.wrapping_add(0xC);
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CFADD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4CFADD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CFAA0, 0x4CFADD);
                pc = 0x4CFADD;
                continue;
            }
            0x4CFADD => {
                ecx = self.m.r32(ebx.wrapping_add(0x298));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x4CFAEF; continue; }
                pc = 0x4CFAE7;
                continue;
            }
            0x4CFAE7 => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CFAEF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4CFAEF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CFAA0, 0x4CFAEF);
                pc = 0x4CFAEF;
                continue;
            }
            0x4CFAEF => {
                fl_a = self.m.r32(esi.wrapping_add(4)); fl_b = 0;
                if fl_a != fl_b { pc = 0x4CFB05; continue; }
                pc = 0x4CFAF5;
                continue;
            }
            0x4CFAF5 => {
                ecx = self.m.r32(0x79D6D4);
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x58));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CFB02);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4CFB02); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CFAA0, 0x4CFB02);
                self.m.w32(esi.wrapping_add(4), (eax));
                pc = 0x4CFB05;
                continue;
            }
            0x4CFB05 => {
                eax = self.m.r32(esi.wrapping_add(4));
                fl_a = eax & eax; fl_b = 0;
                edi = self.m.r32(eax.wrapping_add(8));
                if fl_a != 0 { pc = 0x4CFB1F; continue; }
                pc = 0x4CFB0F;
                continue;
            }
            0x4CFB0F => {
                ecx = self.m.r32(0x79D6D4);
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x58));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CFB1C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4CFB1C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CFAA0, 0x4CFB1C);
                self.m.w32(esi.wrapping_add(4), (eax));
                pc = 0x4CFB1F;
                continue;
            }
            0x4CFB1F => {
                ecx = self.m.r32(esi.wrapping_add(4));
                edx = self.m.r32(ecx.wrapping_add(4));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x18);
                { let v = 0x65F5D8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CFB36);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d125a(&mut r) { self.gen_bt.push(0x4CFB36); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CFAA0, 0x4CFB36);
                { let v = 0xC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CFB3D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ab8(&mut r) { self.gen_bt.push(0x4CFB3D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CFAA0, 0x4CFB3D);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x4CFB55; continue; }
                pc = 0x4CFB44;
                continue;
            }
            0x4CFB44 => {
                self.m.w32(eax, (0x643F64));
                self.m.w32(eax.wrapping_add(4), (0));
                esi = eax;
                pc = 0x4CFB57;
                continue;
            }
            0x4CFB55 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x4CFB57;
                continue;
            }
            0x4CFB57 => {
                self.m.w32(ebx.wrapping_add(0x298), (esi));
                fl_a = self.m.r32(esi.wrapping_add(4)); fl_b = 0;
                if fl_a != fl_b { pc = 0x4CFB73; continue; }
                pc = 0x4CFB63;
                continue;
            }
            0x4CFB63 => {
                ecx = self.m.r32(0x79D6D4);
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x58));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CFB70);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4CFB70); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CFAA0, 0x4CFB70);
                self.m.w32(esi.wrapping_add(4), (eax));
                pc = 0x4CFB73;
                continue;
            }
            0x4CFB73 => {
                edx = self.m.r32(esi.wrapping_add(4));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x11; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x18);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = esp.wrapping_add(0x1C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CFB89);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a1ad0(&mut r) { self.gen_bt.push(0x4CFB89); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CFAA0, 0x4CFB89);
                eax = self.m.r32(esp.wrapping_add(0xC));
                fl_a = eax; fl_b = self.m.r32(0x7C033C);
                if fl_a != fl_b { pc = 0x4CFBCF; continue; }
                pc = 0x4CFB95;
                continue;
            }
            0x4CFB95 => {
                esi = self.m.r32(ebx.wrapping_add(0x298));
                fl_a = self.m.r32(esi.wrapping_add(4)); fl_b = 0;
                if fl_a != fl_b { pc = 0x4CFBB1; continue; }
                pc = 0x4CFBA1;
                continue;
            }
            0x4CFBA1 => {
                ecx = self.m.r32(0x79D6D4);
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x58));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CFBAE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4CFBAE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CFAA0, 0x4CFBAE);
                self.m.w32(esi.wrapping_add(4), (eax));
                pc = 0x4CFBB1;
                continue;
            }
            0x4CFBB1 => {
                ecx = self.m.r32(esi.wrapping_add(4));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x1C));
                { let v = 0x10; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x14);
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CFBC3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4CFBC3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CFAA0, 0x4CFBC3);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x104;
                esp = esp.wrapping_add(0x104);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4CFBCF => {
                ecx = self.m.r32(ebx.wrapping_add(0x298));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x4CFBE1; continue; }
                pc = 0x4CFBD9;
                continue;
            }
            0x4CFBD9 => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CFBE1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4CFBE1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CFAA0, 0x4CFBE1);
                pc = 0x4CFBE1;
                continue;
            }
            0x4CFBE1 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ebx.wrapping_add(0x298), (0));
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x104;
                esp = esp.wrapping_add(0x104);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4cfc40 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4cfc40(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4CFC40, 0);
        let mut pc = 0x4CFC40u32;
        loop {
            match pc {
            0x4CFC40 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x298));
                fl_a = eax & eax; fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == 0 { pc = 0x4CFC7E; continue; }
                pc = 0x4CFC4C;
                continue;
            }
            0x4CFC4C => {
                fl_a = self.m.r32(eax.wrapping_add(4)); fl_b = 0;
                if fl_a == fl_b { pc = 0x4CFC62; continue; }
                pc = 0x4CFC52;
                continue;
            }
            0x4CFC52 => {
                eax = self.m.r32(eax.wrapping_add(4));
                ebx = self.m.r32(eax);
                ecx = eax;
                eax = self.m.r32(ebx.wrapping_add(0x18));
                edx = esp.wrapping_add(4);
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CFC62);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4CFC62); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CFC40, 0x4CFC62);
                pc = 0x4CFC62;
                continue;
            }
            0x4CFC62 => {
                ecx = self.m.r32(esi.wrapping_add(0x298));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x4CFC74; continue; }
                pc = 0x4CFC6C;
                continue;
            }
            0x4CFC6C => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CFC74);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4CFC74); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CFC40, 0x4CFC74);
                pc = 0x4CFC74;
                continue;
            }
            0x4CFC74 => {
                self.m.w32(esi.wrapping_add(0x298), (0));
                pc = 0x4CFC7E;
                continue;
            }
            0x4CFC7E => {
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                edx = self.m.r32(esp.wrapping_add(0x14));
                eax = self.m.r32(esp.wrapping_add(0x10));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x10));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x24));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CFC9D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_402330(&mut r) { self.gen_bt.push(0x4CFC9D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CFC40, 0x4CFC9D);
                eax = self.m.r32(esi.wrapping_add(0xC4));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x4CFCDF; continue; }
                pc = 0x4CFCA7;
                continue;
            }
            0x4CFCA7 => {
                edx = self.m.r32(esi.wrapping_add(0xC8));
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                fl_c = (((edx as i32) >> (2 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (2 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                if fl_a == 0 { pc = 0x4CFCDF; continue; }
                pc = 0x4CFCB4;
                continue;
            }
            0x4CFCB4 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x4CFCC5; continue; }
                pc = 0x4CFCB8;
                continue;
            }
            0x4CFCB8 => {
                ecx = self.m.r32(esi.wrapping_add(0xC8));
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                fl_c = (((ecx as i32) >> (2 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (2 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x4CFCCA; continue; }
                pc = 0x4CFCC5;
                continue;
            }
            0x4CFCC5 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CFCCA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x4CFCCA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CFC40, 0x4CFCCA);
                pc = 0x4CFCCA;
                continue;
            }
            0x4CFCCA => {
                edx = self.m.r32(esi.wrapping_add(0xC4));
                eax = self.m.r32(edx);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CFCD8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4cfaa0(&mut r) { self.gen_bt.push(0x4CFCD8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CFC40, 0x4CFCD8);
                eax = edi;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x18);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4CFCDF => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CFCE7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4cfaa0(&mut r) { self.gen_bt.push(0x4CFCE7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CFC40, 0x4CFCE7);
                eax = edi;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x18);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4cfcf0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4cfcf0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4CFCF0, 0);
        let mut pc = 0x4CFCF0u32;
        loop {
            match pc {
            0x4CFCF0 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x10));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                eax = self.m.r32(esi.wrapping_add(0x298));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x4CFD36; continue; }
                pc = 0x4CFD04;
                continue;
            }
            0x4CFD04 => {
                fl_a = self.m.r32(eax.wrapping_add(4)); fl_b = 0;
                if fl_a == fl_b { pc = 0x4CFD1A; continue; }
                pc = 0x4CFD0A;
                continue;
            }
            0x4CFD0A => {
                eax = self.m.r32(eax.wrapping_add(4));
                ebx = self.m.r32(eax);
                ecx = eax;
                eax = self.m.r32(ebx.wrapping_add(0x18));
                edx = esp.wrapping_add(0x14);
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CFD1A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4CFD1A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CFCF0, 0x4CFD1A);
                pc = 0x4CFD1A;
                continue;
            }
            0x4CFD1A => {
                ecx = self.m.r32(esi.wrapping_add(0x298));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x4CFD2C; continue; }
                pc = 0x4CFD24;
                continue;
            }
            0x4CFD24 => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CFD2C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4CFD2C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CFCF0, 0x4CFD2C);
                pc = 0x4CFD2C;
                continue;
            }
            0x4CFD2C => {
                self.m.w32(esi.wrapping_add(0x298), (0));
                pc = 0x4CFD36;
                continue;
            }
            0x4CFD36 => {
                ecx = self.m.r32(esp.wrapping_add(0x24));
                edx = self.m.r32(esp.wrapping_add(0x20));
                eax = self.m.r32(esp.wrapping_add(0x18));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x28));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CFD50);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4025f0(&mut r) { self.gen_bt.push(0x4CFD50); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CFCF0, 0x4CFD50);
                fl_a = edi & edi; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x294), (edi));
                if (fl_a as i32) < 0 { pc = 0x4CFE3C; continue; }
                pc = 0x4CFD5E;
                continue;
            }
            0x4CFD5E => {
                eax = self.m.r32(esi.wrapping_add(0xC4));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x4CFD95; continue; }
                pc = 0x4CFD68;
                continue;
            }
            0x4CFD68 => {
                ecx = self.m.r32(esi.wrapping_add(0xC8));
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                fl_c = (((ecx as i32) >> (2 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (2 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x4CFD95; continue; }
                pc = 0x4CFD75;
                continue;
            }
            0x4CFD75 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x4CFD86; continue; }
                pc = 0x4CFD79;
                continue;
            }
            0x4CFD79 => {
                edx = self.m.r32(esi.wrapping_add(0xC8));
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                fl_c = (((edx as i32) >> (2 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (2 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                if fl_a != 0 { pc = 0x4CFD8B; continue; }
                pc = 0x4CFD86;
                continue;
            }
            0x4CFD86 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CFD8B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x4CFD8B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CFCF0, 0x4CFD8B);
                pc = 0x4CFD8B;
                continue;
            }
            0x4CFD8B => {
                eax = self.m.r32(esi.wrapping_add(0xC4));
                edi = self.m.r32(eax);
                pc = 0x4CFD97;
                continue;
            }
            0x4CFD95 => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x4CFD97;
                continue;
            }
            0x4CFD97 => {
                fl_a = self.m.r32(edi.wrapping_add(4)); fl_b = 0;
                ebx = (self.m.r8(esi.wrapping_add(0x294)) as u32);
                if fl_a != fl_b { pc = 0x4CFDB4; continue; }
                pc = 0x4CFDA4;
                continue;
            }
            0x4CFDA4 => {
                ecx = self.m.r32(0x79D6D4);
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x58));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CFDB1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4CFDB1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CFCF0, 0x4CFDB1);
                self.m.w32(edi.wrapping_add(4), (eax));
                pc = 0x4CFDB4;
                continue;
            }
            0x4CFDB4 => {
                ecx = self.m.r32(edi.wrapping_add(4));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x1C));
                { let v = 0x10; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x1C);
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CFDC5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4CFDC5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CFCF0, 0x4CFDC5);
                eax = self.m.r32(esi.wrapping_add(0xC4));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x4CFE02; continue; }
                pc = 0x4CFDCF;
                continue;
            }
            0x4CFDCF => {
                ecx = self.m.r32(esi.wrapping_add(0xC8));
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                fl_c = (((ecx as i32) >> (2 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (2 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x4CFE02; continue; }
                pc = 0x4CFDDC;
                continue;
            }
            0x4CFDDC => {
                ecx = eax;
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x4CFDF2; continue; }
                pc = 0x4CFDE2;
                continue;
            }
            0x4CFDE2 => {
                eax = self.m.r32(esi.wrapping_add(0xC8));
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                fl_c = (((eax as i32) >> (2 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (2 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = 1;
                if fl_a > fl_b { pc = 0x4CFDF7; continue; }
                pc = 0x4CFDF2;
                continue;
            }
            0x4CFDF2 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CFDF7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x4CFDF7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CFCF0, 0x4CFDF7);
                pc = 0x4CFDF7;
                continue;
            }
            0x4CFDF7 => {
                edx = self.m.r32(esi.wrapping_add(0xC4));
                edi = self.m.r32(edx.wrapping_add(4));
                pc = 0x4CFE04;
                continue;
            }
            0x4CFE02 => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x4CFE04;
                continue;
            }
            0x4CFE04 => {
                fl_a = self.m.r32(edi.wrapping_add(4)); fl_b = 0;
                ebx = (self.m.r8(esi.wrapping_add(0x294)) as u32);
                if fl_a != fl_b { pc = 0x4CFE21; continue; }
                pc = 0x4CFE11;
                continue;
            }
            0x4CFE11 => {
                ecx = self.m.r32(0x79D6D4);
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x58));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CFE1E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4CFE1E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CFCF0, 0x4CFE1E);
                self.m.w32(edi.wrapping_add(4), (eax));
                pc = 0x4CFE21;
                continue;
            }
            0x4CFE21 => {
                ecx = self.m.r32(edi.wrapping_add(4));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x1C));
                { let v = 0x10; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x2C);
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CFE32);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4CFE32); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CFCF0, 0x4CFE32);
                self.m.w32(esi.wrapping_add(0xE4), (1));
                pc = 0x4CFE3C;
                continue;
            }
            0x4CFE3C => {
                eax = self.m.r32(esi.wrapping_add(0xC4));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x4CFE80; continue; }
                pc = 0x4CFE46;
                continue;
            }
            0x4CFE46 => {
                ecx = self.m.r32(esi.wrapping_add(0xC8));
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                fl_c = (((ecx as i32) >> (2 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (2 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x4CFE80; continue; }
                pc = 0x4CFE53;
                continue;
            }
            0x4CFE53 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x4CFE64; continue; }
                pc = 0x4CFE57;
                continue;
            }
            0x4CFE57 => {
                edx = self.m.r32(esi.wrapping_add(0xC8));
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                fl_c = (((edx as i32) >> (2 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (2 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                if fl_a != 0 { pc = 0x4CFE69; continue; }
                pc = 0x4CFE64;
                continue;
            }
            0x4CFE64 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CFE69);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x4CFE69); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CFCF0, 0x4CFE69);
                pc = 0x4CFE69;
                continue;
            }
            0x4CFE69 => {
                eax = self.m.r32(esi.wrapping_add(0xC4));
                eax = self.m.r32(eax);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CFE77);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4cfaa0(&mut r) { self.gen_bt.push(0x4CFE77); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CFCF0, 0x4CFE77);
                eax = ebp;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x18);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4CFE80 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4CFE88);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4cfaa0(&mut r) { self.gen_bt.push(0x4CFE88); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4CFCF0, 0x4CFE88);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x18);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

}
